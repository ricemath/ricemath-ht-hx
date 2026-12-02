//! Replay generated inputs through the C exports and the Rust core, without oracle values.
#[cfg(test)]
mod tests {
    use core::fmt::Debug;
    use ricemath_ht_hx::{Arrangement, Error, Float};
    use ricemath_ht_hx_capi::*;
    use std::collections::BTreeMap;
    use std::time::Instant;

    trait Output: Copy {
        type Bits: Debug + PartialEq;
        fn marker() -> Self;
        fn bits(self) -> Self::Bits;
    }
    macro_rules! scalar_output {
        ($t:ty, $bits:ty, $marker:expr) => {
            impl Output for $t {
                type Bits = $bits;
                fn marker() -> Self {
                    Self::from_bits($marker)
                }
                fn bits(self) -> Self::Bits {
                    self.to_bits()
                }
            }
        };
    }
    scalar_output!(f64, u64, 0x7ff8_dead_beef_0001);
    scalar_output!(f32, u32, 0x7fc0_0001);
    impl<T: Output> Output for RmHxRating<T> {
        type Bits = [T::Bits; 3];
        fn marker() -> Self {
            Self {
                duty: T::marker(),
                t_hot_out: T::marker(),
                t_cold_out: T::marker(),
            }
        }
        fn bits(self) -> Self::Bits {
            [
                self.duty.bits(),
                self.t_hot_out.bits(),
                self.t_cold_out.bits(),
            ]
        }
    }
    fn detail(dirty: bool) -> RmHxErrorDetail {
        let n = u32::from(dirty);
        RmHxErrorDetail {
            code: i32::from(dirty),
            set: n,
            expected: u64::from(n),
            found: u64::from(n),
            index: u64::from(n),
            expected_value: f64::from(n),
            found_value: f64::from(n),
            field: [core::ffi::c_char::from(dirty); 32],
            reason: [core::ffi::c_char::from(dirty); 128],
        }
    }
    fn compare<O: Output>(
        expected: Result<O, Error>,
        names: &[&str],
        error: &str,
        mut call: impl FnMut(&mut O, *mut RmHxErrorDetail) -> i32,
    ) -> (i32, Vec<&'static str>) {
        let mut failures = Vec::new();
        let mut out = O::marker();
        let mut details = detail(true);
        let code = call(&mut out, &raw mut details);
        let (want_code, want_out, want_detail) = match expected {
            Ok(value) => (0, value, detail(false)),
            Err(e) => (
                error_code(&e, names),
                O::marker(),
                fault_of(&e, names).detail(),
            ),
        };
        if code != want_code {
            failures.push("code");
        }
        if out.bits() != want_out.bits() {
            failures.push("output bits");
        }
        if details != want_detail {
            failures.push("detail");
        }
        let fixture_code = match error {
            "-" => 0,
            "NoValue" => RM_HX_NO_VALUE,
            name => {
                let name = name.strip_prefix("InvalidInput:").unwrap();
                let position = names.iter().position(|input| *input == name);
                position.map_or(RM_HX_INVALID_INPUT, |p| {
                    1 + 256 * (i32::try_from(p).unwrap() + 1)
                })
            }
        };
        if rm_hx_error_kind(code) != rm_hx_error_kind(fixture_code) {
            failures.push("fixture error kind");
        }
        if code != fixture_code {
            failures.push("fixture argument code");
        }
        if want_code != 0 {
            let mut fresh = O::marker();
            let again = call(&mut fresh, core::ptr::null_mut());
            if again != want_code {
                failures.push("null-detail code");
            }
            if fresh.bits() != O::marker().bits() {
                failures.push("null-detail output bits");
            }
        }
        (code, failures)
    }
    // Decode the fixture independently of the C decoder; rate variants also name a field.
    fn arrangement_of(variant: &str) -> (Arrangement, i32, u32) {
        let mut parts = variant.split('/');
        let tag = parts.next().unwrap();
        if let Some(field) = parts.next() {
            assert!(matches!(field, "duty" | "t_hot_out" | "t_cold_out"));
        }
        if let Some(n) = tag.strip_prefix("shell_tube_") {
            let shell_passes = n.parse().unwrap();
            return (
                Arrangement::ShellTube { shell_passes },
                RM_HX_ARRANGEMENT_SHELL_TUBE,
                shell_passes,
            );
        }
        match tag {
            "counterflow" => (Arrangement::Counterflow, RM_HX_ARRANGEMENT_COUNTERFLOW, 0),
            "parallel_flow" => (
                Arrangement::ParallelFlow,
                RM_HX_ARRANGEMENT_PARALLEL_FLOW,
                0,
            ),
            "crossflow_unmixed" => (
                Arrangement::CrossflowUnmixed,
                RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED,
                0,
            ),
            "crossflow_cmax_mixed" => (
                Arrangement::CrossflowCmaxMixed,
                RM_HX_ARRANGEMENT_CROSSFLOW_CMAX_MIXED,
                0,
            ),
            "crossflow_cmin_mixed" => (
                Arrangement::CrossflowCminMixed,
                RM_HX_ARRANGEMENT_CROSSFLOW_CMIN_MIXED,
                0,
            ),
            "crossflow_both_mixed" => (
                Arrangement::CrossflowBothMixed,
                RM_HX_ARRANGEMENT_CROSSFLOW_BOTH_MIXED,
                0,
            ),
            _ => panic!("unknown arrangement {variant}"),
        }
    }

    macro_rules! invoke {
    (value, $core:path, $c:ident, $variant:expr, $error:expr, $($arg:ident),+) => {
        compare($core($($arg),+), &[$(stringify!($arg)),+], $error, |out, details| {
            // SAFETY: out and details are valid, aligned, disjoint, or details is null.
            unsafe { $c($($arg),+, out, details) }
        })
    };
    (shell, $core:path, $c:ident, $variant:expr, $error:expr, $($arg:ident),+) => {{
        let passes: u32 = $variant.parse().unwrap();
        compare($core($($arg,)+ passes), &[$(stringify!($arg),)+ "shell_passes"], $error, |out, details| {
            // SAFETY: out and details are valid, aligned, disjoint, or details is null.
            unsafe { $c($($arg,)+ passes, out, details) }
        })
    }};
    (arranged, $core:path, $c:ident, $variant:expr, $error:expr, $($arg:ident),+) => {{
        let (arrangement, code, passes) = arrangement_of($variant);
        compare($core(arrangement, $($arg),+).map(Into::into),
            &["arrangement", "shell_passes", $(stringify!($arg)),+], $error, |out, details| {
                // SAFETY: out and details are valid, aligned, disjoint, or details is null.
                unsafe { $c(code, passes, $($arg),+, out, details) }
            })
    }};
}

    fn check_call<O: Output>(
        expected: Result<O, Error>,
        names: &[&str],
        position: Option<usize>,
        mut call: impl FnMut(*mut O, *mut RmHxErrorDetail) -> i32,
    ) -> usize {
        assert_eq!(expected.is_err(), position.is_some(), "{names:?}");
        let (want, field) = match expected {
            Ok(_) => (0, ""),
            Err(e) => {
                let Error::InvalidInput { name, .. } = e else {
                    panic!("{e:?}")
                };
                let code = 1 + 256 * (i32::try_from(position.unwrap()).unwrap() + 1);
                assert_eq!(error_code(&e, names), code);
                (code, name)
            }
        };
        let mut out = O::marker();
        let mut d = detail(true);
        assert_eq!(call(&raw mut out, &raw mut d), want, "{names:?}");
        let want_detail = expected.map_or_else(|e| fault_of(&e, names).detail(), |_| detail(false));
        assert_eq!(d, want_detail, "{names:?}");
        assert_eq!(d.code, want);
        assert_text(&d.field, field);
        if want == 0 {
            assert_eq!(out.bits(), expected.unwrap().bits());
            return 1;
        }
        assert_eq!(rm_hx_error_kind(want), 1);
        assert_eq!(out.bits(), O::marker().bits());
        assert_eq!(call(&raw mut out, core::ptr::null_mut()), want);
        assert_eq!(out.bits(), O::marker().bits());
        2
    }
    fn assert_text(text: &[core::ffi::c_char], want: &str) {
        let bytes: Vec<_> = text.iter().map(|c| c.to_ne_bytes()[0]).collect();
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        assert_eq!(&bytes[..end], want.as_bytes());
        assert!(bytes[end..].iter().all(|b| *b == 0));
    }
    fn check_null<O>(names: &[&str], call: impl FnOnce(*mut O, *mut RmHxErrorDetail) -> i32) {
        let mut d = detail(true);
        let code = 4 + 256 * (i32::try_from(names.len()).unwrap() + 1);
        assert_eq!(call(core::ptr::null_mut(), &raw mut d), code);
        let mut want = detail(false);
        want.code = code;
        for (slot, byte) in want.field.iter_mut().zip(b"out") {
            *slot = core::ffi::c_char::from_ne_bytes([*byte]);
        }
        for (slot, byte) in want.reason.iter_mut().zip(b"the pointer is null") {
            *slot = core::ffi::c_char::from_ne_bytes([*byte]);
        }
        assert_eq!(d, want);
        assert_eq!(rm_hx_error_kind(code), 4);
    }
    macro_rules! input_invoke {
        (value, $core:path, $c:ident, $a:ident, $passes:ident, $out:ident, $d:ident, $($arg:ident),+) => {{
            // SAFETY: outputs are null or valid, aligned and disjoint, supplied by the check helpers.
            unsafe { $c($($arg),+, $out, $d) }
        }};
        (shell, $core:path, $c:ident, $a:ident, $passes:ident, $out:ident, $d:ident, $($arg:ident),+) => {{
            // SAFETY: outputs are null or valid, aligned and disjoint, supplied by the check helpers.
            unsafe { $c($($arg,)+ $passes, $out, $d) }
        }};
        (arranged, $core:path, $c:ident, $a:ident, $passes:ident, $out:ident, $d:ident, $($arg:ident),+) => {{
            // SAFETY: outputs are null or valid, aligned and disjoint, supplied by the check helpers.
            unsafe { $c($a, $passes, $($arg,)+ $out, $d) }
        }};
        (core value, $core:path, $a:ident, $passes:ident, $($arg:ident),+) => { $core($($arg),+) };
        (core shell, $core:path, $a:ident, $passes:ident, $($arg:ident),+) => { $core($($arg,)+ $passes) };
        (core arranged, $core:path, $a:ident, $passes:ident, $($arg:ident),+) => {
            arrangement($a, $passes).and_then(|a| $core(a, $($arg),+)).map(Into::into)
        };
    }
    macro_rules! input_precision {
        ($t:ty, $checks:ident, $( $kind:ident, $core:path, $c:ident, ($($arg:ident),+); )+) => {{
            $( {
                let function = stringify!($c).trim_end_matches("_f32");
                let arranged = stringify!($kind) == "arranged";
                let shell = stringify!($kind) == "shell";
                let floats = [$(stringify!($arg)),+];
                let mut names = Vec::new();
                if arranged { names.extend(["arrangement", "shell_passes"]); }
                names.extend(floats);
                if shell { names.push("shell_passes"); }
                let eps: $t = match function {
                    "rm_hx_counterflow_ntu" => ricemath_ht_hx::counterflow_effectiveness(2.0, 0.5),
                    "rm_hx_parallel_flow_ntu" => ricemath_ht_hx::parallel_flow_effectiveness(2.0, 0.5),
                    "rm_hx_phase_change_ntu" => ricemath_ht_hx::phase_change_effectiveness(2.0),
                    "rm_hx_shell_tube_ntu" => ricemath_ht_hx::shell_tube_effectiveness(2.0, 0.5, 2),
                    "rm_hx_crossflow_unmixed_ntu" => ricemath_ht_hx::crossflow_unmixed_effectiveness(2.0, 0.5),
                    "rm_hx_crossflow_cmax_mixed_ntu" => ricemath_ht_hx::crossflow_cmax_mixed_effectiveness(2.0, 0.5),
                    "rm_hx_crossflow_cmin_mixed_ntu" => ricemath_ht_hx::crossflow_cmin_mixed_effectiveness(2.0, 0.5),
                    _ => Ok(0.5),
                }.unwrap();
                let base: Vec<$t> = floats.iter().map(|name| match *name {
                    "ntu" | "c_hot" => 2.0, "cr" => 0.5, "effectiveness" => eps,
                    "dt_a" => 60.0, "dt_b" => 20.0, "t_hot_in" => 100.0,
                    "t_hot_out" => 80.0, "t_cold_in" => 20.0, "t_cold_out" => 40.0,
                    "p" => 0.3, "r" => 1.5, "c_cold" => 3.0, "ua" => 4.0,
                    _ => panic!("unknown input"),
                }).collect();
                let run = |args: &[$t], a, passes, position| {
                    let _ = (a, passes);
                    let mut iter = args.iter().copied();
                    $( let $arg = iter.next().unwrap(); )+
                    check_call(input_invoke!(core $kind, $core, a, passes, $($arg),+), &names, position,
                        |out, d| input_invoke!($kind, $core, $c, a, passes, out, d, $($arg),+))
                };
                $checks += run(&base, 0, 2, None);
                for (i, name) in floats.iter().enumerate() {
                    let mut bad = vec![<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY];
                    match *name {
                        "ntu" | "ua" => bad.push(-1.0),
                        "cr" => bad.extend([-0.5, 1.5]),
                        "effectiveness" => bad.extend([-0.1, 1.1]),
                        "c_hot" => bad.push(0.0), "c_cold" => bad.push(-1.0),
                        "t_cold_in" if function == "rm_hx_rate" => bad.push(101.0),
                        _ => (),
                    }
                    for value in bad {
                        let mut args = base.clone();
                        args[i] = value;
                        $checks += run(&args, 0, 2, Some(i + if arranged { 2 } else { 0 }));
                    }
                }
                if shell || arranged {
                    let position = names.iter().position(|n| *n == "shell_passes");
                    $checks += run(&base, 2, 0, position);
                }
                if arranged {
                    for a in [-1, 7] { $checks += run(&base, a, 2, Some(0)); }
                    for a in [0, 1, 3, 4, 5, 6] { $checks += run(&base, a, 0, None); }
                }
                let mut iter = base.iter().copied();
                $( let $arg = iter.next().unwrap(); )+
                let (a, passes) = (0, 2);
                let _ = (a, passes);
                check_null(&names, |out, d| input_invoke!($kind, $core, $c, a, passes, out, d, $($arg),+));
                $checks += 1;
            } )+
        }};
    }

    macro_rules! replays {
    ($( $kind:ident, $core:path, $c64:ident, $c32:ident, ($($arg:ident),+); )+) => {
        #[test]
        fn input_checks() {
            let started = Instant::now();
            let mut checks = 0;
            input_precision!(f64, checks, $( $kind, $core, $c64, ($($arg),+); )+);
            input_precision!(f32, checks, $( $kind, $core, $c32, ($($arg),+); )+);
            println!("input_checks: {checks} calls, {:.3} s", started.elapsed().as_secs_f64());
        }
        replays!(@precision replay_f64, f64, "values.tsv", 3107, 318,
            $( $kind, $core, $c64, $c64, ($($arg),+); )+);
        replays!(@precision replay_f32, f32, "values_f32.tsv", 3017, 328,
            $( $kind, $core, $c64, $c32, ($($arg),+); )+);
    };
    (@precision $test:ident, $t:ty, $file:literal, $rows:literal, $errors:literal,
        $( $kind:ident, $core:path, $key:ident, $c:ident, ($($arg:ident),+); )+) => {
        #[test]
        fn $test() {
            let started = Instant::now();
            let mut lines = include_str!(concat!("../../tests/fixtures/", $file))
                .lines().filter(|line| !line.starts_with('#'));
            let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
            let col = |name| columns.iter().position(|column| *column == name).unwrap();
            let mut counts = BTreeMap::from([$( (stringify!($key).trim_start_matches("rm_hx_"), 0_usize), )+]);
            let mut failures = Vec::new();
            let (mut rows, mut errors) = (0, 0);
            for line in lines {
                let fields: Vec<_> = line.split('\t').collect();
                assert_eq!(fields.len(), columns.len());
                let function = fields[col("function")];
                let variant = fields[col("variant")];
                let error = fields[col("error")];
                let args: Vec<$t> = ["a1", "a2", "a3", "a4", "a5"].iter()
                    .map(|name| fields[col(name)]).filter(|text| *text != "-")
                    .map(|text| <$t>::from_f64(text.parse::<f64>().unwrap())).collect();
                let mut result = None;
                $(
                    if function == stringify!($key).trim_start_matches("rm_hx_") {
                        let mut inputs = args.iter().copied();
                        $( let $arg = inputs.next().unwrap(); )+
                        assert!(inputs.next().is_none());
                        result = Some(invoke!($kind, $core, $c, variant, error, $($arg),+));
                    }
                )+
                let (code, differences) = result.unwrap_or_else(|| panic!("unknown function {function}"));
                *counts.get_mut(function).unwrap() += 1;
                rows += 1;
                errors += usize::from(code != 0);
                if !differences.is_empty() {
                    failures.push(format!("{} {function} variant={variant} args={args:?}: {}", $file, differences.join(", ")));
                }
            }
            println!("{}: {rows} rows, {errors} errors, {:.3} s", $file, started.elapsed().as_secs_f64());
            assert!(failures.is_empty(), "{} failed rows:\n{}", failures.len(),
                failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
            assert_eq!((rows, errors), ($rows, $errors));
            assert_eq!(counts.len(), 22);
            assert!(counts.values().all(|count| *count > 0));
        }
    };
}

    replays! {
        value, ricemath_ht_hx::flow::counterflow_effectiveness, rm_hx_counterflow_effectiveness, rm_hx_counterflow_effectiveness_f32, (ntu, cr);
        value, ricemath_ht_hx::flow::parallel_flow_effectiveness, rm_hx_parallel_flow_effectiveness, rm_hx_parallel_flow_effectiveness_f32, (ntu, cr);
        value, ricemath_ht_hx::flow::phase_change_effectiveness, rm_hx_phase_change_effectiveness, rm_hx_phase_change_effectiveness_f32, (ntu);
        value, ricemath_ht_hx::flow_inverse::counterflow_ntu, rm_hx_counterflow_ntu, rm_hx_counterflow_ntu_f32, (effectiveness, cr);
        value, ricemath_ht_hx::flow_inverse::parallel_flow_ntu, rm_hx_parallel_flow_ntu, rm_hx_parallel_flow_ntu_f32, (effectiveness, cr);
        value, ricemath_ht_hx::flow_inverse::phase_change_ntu, rm_hx_phase_change_ntu, rm_hx_phase_change_ntu_f32, (effectiveness);
        value, ricemath_ht_hx::lmtd::log_mean_temperature_difference, rm_hx_log_mean_temperature_difference, rm_hx_log_mean_temperature_difference_f32, (dt_a, dt_b);
        value, ricemath_ht_hx::lmtd::counterflow_lmtd, rm_hx_counterflow_lmtd, rm_hx_counterflow_lmtd_f32, (t_hot_in, t_hot_out, t_cold_in, t_cold_out);
        value, ricemath_ht_hx::lmtd::parallel_flow_lmtd, rm_hx_parallel_flow_lmtd, rm_hx_parallel_flow_lmtd_f32, (t_hot_in, t_hot_out, t_cold_in, t_cold_out);
        value, ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness, rm_hx_crossflow_unmixed_effectiveness, rm_hx_crossflow_unmixed_effectiveness_f32, (ntu, cr);
        value, ricemath_ht_hx::crossflow_mixed::crossflow_cmax_mixed_effectiveness, rm_hx_crossflow_cmax_mixed_effectiveness, rm_hx_crossflow_cmax_mixed_effectiveness_f32, (ntu, cr);
        value, ricemath_ht_hx::crossflow_mixed::crossflow_cmin_mixed_effectiveness, rm_hx_crossflow_cmin_mixed_effectiveness, rm_hx_crossflow_cmin_mixed_effectiveness_f32, (ntu, cr);
        value, ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_effectiveness, rm_hx_crossflow_both_mixed_effectiveness, rm_hx_crossflow_both_mixed_effectiveness_f32, (ntu, cr);
        value, ricemath_ht_hx::crossflow_mixed::crossflow_cmax_mixed_ntu, rm_hx_crossflow_cmax_mixed_ntu, rm_hx_crossflow_cmax_mixed_ntu_f32, (effectiveness, cr);
        value, ricemath_ht_hx::crossflow_mixed::crossflow_cmin_mixed_ntu, rm_hx_crossflow_cmin_mixed_ntu, rm_hx_crossflow_cmin_mixed_ntu_f32, (effectiveness, cr);
        value, ricemath_ht_hx::crossflow_inverse::crossflow_unmixed_ntu, rm_hx_crossflow_unmixed_ntu, rm_hx_crossflow_unmixed_ntu_f32, (effectiveness, cr);
        shell, ricemath_ht_hx::shell_tube::shell_tube_effectiveness, rm_hx_shell_tube_effectiveness, rm_hx_shell_tube_effectiveness_f32, (ntu, cr);
        shell, ricemath_ht_hx::shell_tube::shell_tube_ntu, rm_hx_shell_tube_ntu, rm_hx_shell_tube_ntu_f32, (effectiveness, cr);
        shell, ricemath_ht_hx::correction::shell_tube_correction_factor, rm_hx_shell_tube_correction_factor, rm_hx_shell_tube_correction_factor_f32, (p, r);
        shell, ricemath_ht_hx::correction::shell_tube_max_p, rm_hx_shell_tube_max_p, rm_hx_shell_tube_max_p_f32, (r);
        arranged, ricemath_ht_hx::rating::effectiveness, rm_hx_effectiveness, rm_hx_effectiveness_f32, (ntu, cr);
        arranged, ricemath_ht_hx::rating::rate, rm_hx_rate, rm_hx_rate_f32, (t_hot_in, t_cold_in, c_hot, c_cold, ua);
    }
}
