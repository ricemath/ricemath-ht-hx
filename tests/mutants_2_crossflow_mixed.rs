//! Boundary and stationarity tests aimed at mutants of `src/crossflow_mixed.rs`.
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_effectiveness as fwd, crossflow_both_mixed_peak as peak,
};

fn closed(ntu: f64, cr: f64) -> f64 {
    let c = cr / (-libm::expm1(-(cr * ntu)));
    let h = 1.0 / (-libm::expm1(-ntu)) - 1.0 / ntu;
    1.0 / (h + c)
}

#[test]
fn both_mixed_switch_at_one_eighth() {
    for cr in [0.1, 0.25, 0.5, 0.9, 1.0] {
        let e = fwd(0.125_f64, cr).unwrap();
        let e_below = fwd(0.125_f64 - f64::EPSILON / 8.0, cr).unwrap();
        assert!((e - closed(0.125, cr)).abs() < 1e-15, "cr={cr}");
        assert!((e - e_below).abs() < 1e-15);
        // Exact bits are not compared: the crate uses the system `exp_m1`, which
        // differs from `libm::expm1` in the last bit on some systems (Windows).
        // The tolerance above is the cross-platform check.
    }
}

#[test]
fn peak_is_stationary() {
    for cr in [0.002_f64, 0.01, 0.05, 0.1, 0.3, 0.5, 0.8, 1.0] {
        let [n, e] = peak(cr).unwrap();
        assert_eq!(e, fwd(n, cr).unwrap());
        let d = 1e-4;
        let up = fwd(n * (1.0 + d), cr).unwrap();
        let dn = fwd(n * (1.0 - d), cr).unwrap();
        assert!(up <= e && dn <= e, "cr={cr}");
        // flat top: the loss is second order, so both sides are close.
        assert!((e - up).abs() < 1e-7 && (e - dn).abs() < 1e-7, "cr={cr}");
        let skew = ((e - up) - (e - dn)).abs();
        assert!(skew < 1e-8, "cr={cr} skew={skew}");
    }
}
