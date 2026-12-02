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
    macro_rules! replays {
    ($( $kind:ident, $core:path, $c64:ident, $c32:ident, ($($arg:ident),+); )+) => {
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
