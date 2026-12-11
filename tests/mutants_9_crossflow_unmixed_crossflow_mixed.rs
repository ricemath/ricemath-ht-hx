//! Tests aimed at mutants of `lmtd` (row HX-MUTANTS-9). The equivalent mutants and the open ones
//! are listed in `docs/mutants/9-crossflow-unmixed-crossflow-mixed.md`; the test of `narrow_f64`
//! is in the `#[cfg(test)]` module of `src/float.rs`.
use ricemath_ht_hx::lmtd::log_mean_temperature_difference as lmtd;

/// When `hi / lo` overflows, the log mean uses `ln(hi) - ln(lo)`. The logs are known from the
/// decimal exponents: `ln(1e300) = 300 ln 10` and `ln(1e-300) = -300 ln 10`, so the difference
/// is `600 ln 10` and the result is `1e300 / (600 ln 10)`.
#[test]
fn log_mean_with_an_overflowing_ratio_subtracts_the_logs() {
    let ln10 = core::f64::consts::LN_10;
    assert!((1e300_f64 / 1e-300).is_infinite());
    let want = 1e300 / (600.0 * ln10);
    for (a, b) in [(1e300_f64, 1e-300_f64), (1e-300, 1e300)] {
        let got = lmtd(a, b).unwrap();
        assert!(((got - want) / want).abs() < 1e-14, "{got:e} vs {want:e}");
    }
}
