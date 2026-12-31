//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function.
//! The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_ht_hx::batch::*;
use ricemath_ht_hx::correction::*;
use ricemath_ht_hx::crossflow_both_mixed_f::*;
use ricemath_ht_hx::crossflow_mixed::*;
use ricemath_ht_hx::crossflow_unmixed::*;
use ricemath_ht_hx::flow::*;
use ricemath_ht_hx::lmtd::*;
use ricemath_ht_hx::rating::*;
use ricemath_ht_hx::shell_tube::*;
use ricemath_ht_hx::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn single_formulas() {
    sweeps! {
        counterflow_effectiveness(a = 1.0, b = 0.5) => counterflow_effectiveness(a, b);
        parallel_flow_effectiveness(a = 1.0, b = 0.5) => parallel_flow_effectiveness(a, b);
        crossflow_both_mixed_effectiveness(a = 1.0, b = 0.5) => crossflow_both_mixed_effectiveness(a, b);
        crossflow_cmax_mixed_effectiveness(a = 1.0, b = 0.5) => crossflow_cmax_mixed_effectiveness(a, b);
        crossflow_cmin_mixed_effectiveness(a = 1.0, b = 0.5) => crossflow_cmin_mixed_effectiveness(a, b);
        crossflow_unmixed_effectiveness(a = 1.0, b = 0.5) => crossflow_unmixed_effectiveness(a, b);
        crossflow_unmixed_effectiveness_approx(a = 1.0, b = 0.5) => crossflow_unmixed_effectiveness_approx(a, b);
        counterflow_ntu(a = 0.4, b = 0.5) => counterflow_ntu(a, b);
        parallel_flow_ntu(a = 0.4, b = 0.5) => parallel_flow_ntu(a, b);
        crossflow_both_mixed_ntu(a = 0.4, b = 0.5) => crossflow_both_mixed_ntu(a, b);
        crossflow_cmax_mixed_ntu(a = 0.4, b = 0.5) => crossflow_cmax_mixed_ntu(a, b);
        crossflow_cmin_mixed_ntu(a = 0.4, b = 0.5) => crossflow_cmin_mixed_ntu(a, b);
        crossflow_unmixed_ntu(a = 0.4, b = 0.5) => crossflow_unmixed_ntu(a, b);
        crossflow_both_mixed_correction_factor(a = 0.3, b = 0.5) => crossflow_both_mixed_correction_factor(a, b);
        shell_f_correction_factor(a = 0.3, b = 0.5) => shell_f_correction_factor(a, b);
        shell_j_correction_factor(a = 0.3, b = 0.5) => shell_j_correction_factor(a, b);
        shell_j2_correction_factor(a = 0.3, b = 0.5) => shell_j2_correction_factor(a, b);
        shell_x_correction_factor(a = 0.3, b = 0.5) => shell_x_correction_factor(a, b);
        shell_f_ntu1(a = 0.3, b = 0.5) => shell_f_ntu1(a, b);
        shell_j_ntu1(a = 0.3, b = 0.5) => shell_j_ntu1(a, b);
        shell_j2_ntu1(a = 0.3, b = 0.5) => shell_j2_ntu1(a, b);
        shell_x_ntu1(a = 0.3, b = 0.5) => shell_x_ntu1(a, b);
        shell_f_p(a = 1.0, b = 0.5) => shell_f_p(a, b);
        shell_j_p(a = 1.0, b = 0.5) => shell_j_p(a, b);
        shell_j2_p(a = 1.0, b = 0.5) => shell_j2_p(a, b);
        shell_x_p(a = 1.0, b = 0.5) => shell_x_p(a, b);
        phase_change_effectiveness(a = 1.0) => phase_change_effectiveness(a);
        phase_change_ntu(a = 0.5) => phase_change_ntu(a);
        log_mean_temperature_difference(a = 30.0, b = 20.0) => log_mean_temperature_difference(a, b);
        crossflow_both_mixed_peak(a = 0.5) => crossflow_both_mixed_peak(a);
        counterflow_lmtd(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => counterflow_lmtd(a, b, c, d);
        parallel_flow_lmtd(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => parallel_flow_lmtd(a, b, c, d);
        p_and_r(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => p_and_r(a, b, c, d);
        counterflow_temperatures_at(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0, f = 0.5) => counterflow_temperatures_at(a, b, c, d, e, f);
        parallel_flow_temperatures_at(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0, f = 0.5) => parallel_flow_temperatures_at(a, b, c, d, e, f);
    }
}

#[test]
fn arrangement_formulas() {
    sweeps! {
        effectiveness_0(a = 1.0, b = 0.5) => effectiveness(Arrangement::Counterflow, a, b);
        ntu_0(a = 0.3, b = 0.5) => ntu(Arrangement::Counterflow, a, b);
        correction_factor_0(a = 0.3, b = 0.5) => correction_factor(Arrangement::Counterflow, a, b);
        mean_temperature_difference_0(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => mean_temperature_difference(Arrangement::Counterflow, a, b, c, d);
        rate_0(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0) => rate(Arrangement::Counterflow, a, b, c, d, e);
        size_ua_0(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 300.0) => size_ua(Arrangement::Counterflow, a, b, c, d, e);
        ua_from_temperatures_0(a = 400.0, b = 350.0, c = 300.0, d = 330.0, e = 300.0) => ua_from_temperatures(Arrangement::Counterflow, a, b, c, d, e);
        effectiveness_1(a = 1.0, b = 0.5) => effectiveness(Arrangement::ParallelFlow, a, b);
        ntu_1(a = 0.3, b = 0.5) => ntu(Arrangement::ParallelFlow, a, b);
        correction_factor_1(a = 0.3, b = 0.5) => correction_factor(Arrangement::ParallelFlow, a, b);
        mean_temperature_difference_1(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => mean_temperature_difference(Arrangement::ParallelFlow, a, b, c, d);
        rate_1(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0) => rate(Arrangement::ParallelFlow, a, b, c, d, e);
        size_ua_1(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 300.0) => size_ua(Arrangement::ParallelFlow, a, b, c, d, e);
        ua_from_temperatures_1(a = 400.0, b = 350.0, c = 300.0, d = 330.0, e = 300.0) => ua_from_temperatures(Arrangement::ParallelFlow, a, b, c, d, e);
        effectiveness_2(a = 1.0, b = 0.5) => effectiveness(Arrangement::ShellTube { shell_passes: 2 }, a, b);
        ntu_2(a = 0.3, b = 0.5) => ntu(Arrangement::ShellTube { shell_passes: 2 }, a, b);
        correction_factor_2(a = 0.3, b = 0.5) => correction_factor(Arrangement::ShellTube { shell_passes: 2 }, a, b);
        mean_temperature_difference_2(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => mean_temperature_difference(Arrangement::ShellTube { shell_passes: 2 }, a, b, c, d);
        rate_2(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0) => rate(Arrangement::ShellTube { shell_passes: 2 }, a, b, c, d, e);
        size_ua_2(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 300.0) => size_ua(Arrangement::ShellTube { shell_passes: 2 }, a, b, c, d, e);
        ua_from_temperatures_2(a = 400.0, b = 350.0, c = 300.0, d = 330.0, e = 300.0) => ua_from_temperatures(Arrangement::ShellTube { shell_passes: 2 }, a, b, c, d, e);
        effectiveness_3(a = 1.0, b = 0.5) => effectiveness(Arrangement::CrossflowUnmixed, a, b);
        ntu_3(a = 0.3, b = 0.5) => ntu(Arrangement::CrossflowUnmixed, a, b);
        correction_factor_3(a = 0.3, b = 0.5) => correction_factor(Arrangement::CrossflowUnmixed, a, b);
        mean_temperature_difference_3(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => mean_temperature_difference(Arrangement::CrossflowUnmixed, a, b, c, d);
        rate_3(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0) => rate(Arrangement::CrossflowUnmixed, a, b, c, d, e);
        size_ua_3(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 300.0) => size_ua(Arrangement::CrossflowUnmixed, a, b, c, d, e);
        ua_from_temperatures_3(a = 400.0, b = 350.0, c = 300.0, d = 330.0, e = 300.0) => ua_from_temperatures(Arrangement::CrossflowUnmixed, a, b, c, d, e);
        effectiveness_4(a = 1.0, b = 0.5) => effectiveness(Arrangement::CrossflowCmaxMixed, a, b);
        ntu_4(a = 0.3, b = 0.5) => ntu(Arrangement::CrossflowCmaxMixed, a, b);
        correction_factor_4(a = 0.3, b = 0.5) => correction_factor(Arrangement::CrossflowCmaxMixed, a, b);
        mean_temperature_difference_4(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => mean_temperature_difference(Arrangement::CrossflowCmaxMixed, a, b, c, d);
        rate_4(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0) => rate(Arrangement::CrossflowCmaxMixed, a, b, c, d, e);
        size_ua_4(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 300.0) => size_ua(Arrangement::CrossflowCmaxMixed, a, b, c, d, e);
        ua_from_temperatures_4(a = 400.0, b = 350.0, c = 300.0, d = 330.0, e = 300.0) => ua_from_temperatures(Arrangement::CrossflowCmaxMixed, a, b, c, d, e);
        effectiveness_5(a = 1.0, b = 0.5) => effectiveness(Arrangement::CrossflowCminMixed, a, b);
        ntu_5(a = 0.3, b = 0.5) => ntu(Arrangement::CrossflowCminMixed, a, b);
        correction_factor_5(a = 0.3, b = 0.5) => correction_factor(Arrangement::CrossflowCminMixed, a, b);
        mean_temperature_difference_5(a = 400.0, b = 350.0, c = 300.0, d = 330.0) => mean_temperature_difference(Arrangement::CrossflowCminMixed, a, b, c, d);
        rate_5(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0) => rate(Arrangement::CrossflowCminMixed, a, b, c, d, e);
        size_ua_5(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 300.0) => size_ua(Arrangement::CrossflowCminMixed, a, b, c, d, e);
        ua_from_temperatures_5(a = 400.0, b = 350.0, c = 300.0, d = 330.0, e = 300.0) => ua_from_temperatures(Arrangement::CrossflowCminMixed, a, b, c, d, e);
        effectiveness_6(a = 1.0, b = 0.5) => effectiveness(Arrangement::CrossflowBothMixed, a, b);
        rate_6(a = 400.0, b = 300.0, c = 10.0, d = 20.0, e = 5.0) => rate(Arrangement::CrossflowBothMixed, a, b, c, d, e);
    }
}

#[test]
fn pass_count_formulas() {
    sweeps! {
        shell_tube_effectiveness(a = 1.0, b = 0.5) => shell_tube_effectiveness(a, b, 2);
        shell_tube_ntu(a = 0.4, b = 0.5) => shell_tube_ntu(a, b, 2);
        shell_tube_correction_factor(a = 0.3, b = 0.5) => shell_tube_correction_factor(a, b, 2);
        shell_tube_max_p(a = 0.5) => shell_tube_max_p(a, 2);
        series_counterflow_effectiveness(a = 0.4, b = 0.5) => series_counterflow_effectiveness(a, b, 3);
        series_counterflow_unit_effectiveness(a = 0.4, b = 0.5) => series_counterflow_unit_effectiveness(a, b, 3);
        series_parallel_effectiveness(a = 0.4, b = 0.5) => series_parallel_effectiveness(a, b, 3);
        series_parallel_unit_effectiveness(a = 0.4, b = 0.5) => series_parallel_unit_effectiveness(a, b, 3);
    }
}

/// Whole-number arguments: the extremes of `u32` for the pass and unit counts.
#[test]
fn whole_number_edges() {
    for n in [0u32, 1, u32::MAX, u32::MAX - 1] {
        for (name, call) in [
            (
                "shell_tube_effectiveness",
                shell_tube_effectiveness::<f64>(1.0, 0.5, n),
            ),
            ("shell_tube_ntu", shell_tube_ntu::<f64>(0.4, 0.5, n)),
            (
                "shell_tube_correction_factor",
                shell_tube_correction_factor::<f64>(0.3, 0.5, n),
            ),
            ("shell_tube_max_p", shell_tube_max_p::<f64>(0.5, n)),
            (
                "series_counterflow_effectiveness",
                series_counterflow_effectiveness::<f64>(0.4, 0.5, n),
            ),
            (
                "series_counterflow_unit_effectiveness",
                series_counterflow_unit_effectiveness::<f64>(0.4, 0.5, n),
            ),
            (
                "series_parallel_effectiveness",
                series_parallel_effectiveness::<f64>(0.4, 0.5, n),
            ),
            (
                "series_parallel_unit_effectiveness",
                series_parallel_unit_effectiveness::<f64>(0.4, 0.5, n),
            ),
        ] {
            run(name, &[f64::from(n)], || call);
        }
    }
}

/// Four input lists of the batch call.
type Case<'a> = (&'a [f64], &'a [f64], &'a [f64], &'a [f64]);

/// Empty lists and lists of a wrong length: the batch call gives an error, not a panic.
#[test]
fn batch_wrong_lengths() {
    let one = [350.0_f64];
    let two = [350.0_f64, 340.0];
    let mut empty: [Result<[f64; 2], Error>; 0] = [];
    let mut out1 = [Ok([0.0; 2])];
    let mut out2 = [Ok([0.0; 2]), Ok([0.0; 2])];
    let cases: [Case<'_>; 4] = [
        (&[], &[], &[], &[]),
        (&one, &two, &one, &one),
        (&two, &two, &two, &one),
        (&one, &one, &one, &[]),
    ];
    let a = catch_unwind(AssertUnwindSafe(|| {
        p_and_r_batch::<f64>(&[], &[], &[], &[], &mut empty)
    }));
    assert!(a.is_ok(), "panic in p_and_r_batch with empty lists");
    for (t, o, ti, to) in cases {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let _ = p_and_r_batch(t, o, ti, to, &mut out1);
            let _ = p_and_r_batch(t, o, ti, to, &mut out2);
        }));
        assert!(r.is_ok(), "panic in p_and_r_batch with wrong lengths");
    }
}

// not here: error_kind: C-only helper, no number argument
// not here: error_kind_name: C-only helper, no number argument
// not here: version: C-only helper, no argument
// not here: batch_kernel: helper that selects a kernel, no number argument to sweep
