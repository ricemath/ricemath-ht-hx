//! Tests aimed at mutants of `crossflow_mixed`, `crossflow_unmixed`, `lmtd` and `shell_tube`
//! (row HX-MUTANTS-7). The equivalent mutants are listed in
//! `docs/mutants/7-crossflow-mixed-crossflow-unmixed.md`.
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_peak as peak, crossflow_cmin_mixed_effectiveness as cmin,
};
use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness as unmixed;
use ricemath_ht_hx::lmtd::{log_mean_temperature_difference, p_and_r};
use ricemath_ht_hx::shell_tube::{shell_tube_effectiveness, shell_tube_ntu};

/// Effectiveness falls as `cr` rises, so at `cr = EPSILON` it is at most the `cr = 0` value,
/// and for some NTU it is strictly lower: the `Cr = 0` form is not used at `cr = EPSILON`.
fn strictly_below_somewhere(f: impl Fn(f64, f64) -> f64) {
    let mut strict = 0;
    for k in 1..=400 {
        let ntu = f64::from(k) / 64.0;
        let at_eps = f(ntu, f64::EPSILON);
        let at_zero = f(ntu, 0.0);
        assert!(at_eps <= at_zero, "ntu {ntu}: {at_eps} > {at_zero}");
        if at_eps < at_zero {
            strict += 1;
        }
    }
    assert!(
        strict > 0,
        "cr = EPSILON gives the cr = 0 value at every NTU"
    );
}

#[test]
fn cmin_mixed_at_cr_epsilon_uses_the_general_form() {
    strictly_below_somewhere(|n, c| cmin(n, c).unwrap());
}

/// The series at `cr = EPSILON` is within its rounding of the `cr = 0` value, but it is a
/// separate computation: at some NTU its bits differ from the `Cr = 0` form.
#[test]
fn unmixed_at_cr_epsilon_uses_the_series() {
    let mut differ = 0;
    for k in 1..=400 {
        let ntu = f64::from(k) / 64.0;
        let at_eps = unmixed(ntu, f64::EPSILON).unwrap();
        let at_zero = unmixed(ntu, 0.0).unwrap();
        assert!(
            (at_eps - at_zero).abs() <= 32.0 * f64::EPSILON * at_zero,
            "ntu {ntu}"
        );
        if at_eps.to_bits() != at_zero.to_bits() {
            differ += 1;
        }
    }
    assert!(
        differ > 0,
        "cr = EPSILON gives the cr = 0 bits at every NTU"
    );
}

/// The peak NTU is a smooth function of `cr`. Near the `cr` where `cr * NTU = 1/8` the
/// derivative changes from the Bernoulli series to the closed form; the two forms are the same
/// function, so the second difference of the peak NTU over equal steps of `cr` stays small.
#[test]
fn peak_ntu_is_smooth_where_the_series_meets_the_closed_form() {
    let t = |cr: f64| cr * peak(cr).unwrap()[0];
    // Bisection for the cr with t(cr) = 1/8; t rises with cr in this range.
    let (mut lo, mut hi) = (1e-3_f64, 0.1_f64);
    assert!(t(lo) < 0.125 && t(hi) > 0.125);
    for _ in 0..60 {
        let mid = f64::midpoint(lo, hi);
        if t(mid) < 0.125 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let c = lo;
    let d = c * 1e-7;
    let n = |k: f64| peak(c + k * d).unwrap()[0];
    let (a, b, e, f) = (n(-2.0), n(-1.0), n(1.0), n(2.0));
    // Both side pairs lie fully on one form each.
    assert!((c - 2.0 * d) * a < 0.125 && (c - d) * b < 0.125);
    assert!((c + d) * e > 0.125 && (c + 2.0 * d) * f > 0.125);
    let left = b - a;
    let right = f - e;
    let mid = e - b;
    assert!(left < 0.0 && right < 0.0, "peak NTU falls as cr rises");
    let jump = (mid - 2.0 * left).abs().max((mid - 2.0 * right).abs());
    assert!(
        jump <= 1e-10 && (right - left).abs() <= 1e-10,
        "left {left:e} mid {mid:e} right {right:e}"
    );
}

/// Ends whose ratio overflows: `ln(1e300 / 1e-300) = 600 ln 10`, which is between 1381 and
/// 1382, so the log mean is between `1e300 / 1382` and `1e300 / 1381`.
#[test]
fn log_mean_with_an_overflowing_ratio() {
    let v = log_mean_temperature_difference(1e300_f64, 1e-300).unwrap();
    assert!(v > 1e300 / 1382.0 && v < 1e300 / 1381.0, "{v:e}");
    let w = log_mean_temperature_difference(1e-300_f64, 1e300).unwrap();
    assert_eq!(v.to_bits(), w.to_bits());
}

/// P underflows to exactly zero while R is a finite zero: P = 0 is in [0, 1] and is accepted.
#[test]
fn p_and_r_accepts_p_exactly_zero() {
    let tiny = f64::from_bits(1);
    let [p, r] = p_and_r(0.0_f64, tiny, 1e300, 1e300).unwrap();
    assert_eq!(p.to_bits(), 0);
    assert_eq!(r.to_bits(), 0);
}

/// Two shells at `cr = 1`: the supremum is `2 sqrt2 / (2 sqrt2 + 1)`, above 0.738, so 0.7 has
/// a finite NTU and the forward relation gives 0.7 back.
#[test]
fn two_shells_at_cr_one_below_the_supremum() {
    let ntu = shell_tube_ntu(0.7_f64, 1.0, 2).unwrap();
    assert!(ntu.is_finite() && ntu > 0.0);
    let e = shell_tube_effectiveness(ntu, 1.0, 2).unwrap();
    assert!((e - 0.7).abs() <= 1e-12, "{e}");
    assert!(shell_tube_ntu(0.74_f64, 1.0, 2).is_err());
}
