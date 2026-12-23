//! Checks of `correction_factor_u` and `crossflow_both_mixed_peak_u`: value bits, gradient
//! against a central difference of the plain call (a test-only cross-check), exact inputs.
use ricemath_ht_hx::Arrangement;
use ricemath_ht_hx::correction::correction_factor;
use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak;
use ricemath_ht_hx::uncertain::Measured;
use ricemath_ht_hx::uncertain_calls::{
    correction_factor_propagate, correction_factor_u, crossflow_both_mixed_peak_propagate,
    crossflow_both_mixed_peak_u,
};

const ARR: [Arrangement; 6] = [
    Arrangement::Counterflow,
    Arrangement::ParallelFlow,
    Arrangement::ShellTube { shell_passes: 2 },
    Arrangement::CrossflowUnmixed,
    Arrangement::CrossflowCmaxMixed,
    Arrangement::CrossflowCminMixed,
];

#[test]
fn correction_factor_value_bits_and_exact() {
    for a in ARR {
        for (p, r) in [(0.3_f64, 0.5_f64), (0.2, 1.5), (0.25, 1.0)] {
            let plain = correction_factor(a, p, r).unwrap();
            let u = correction_factor_u(
                a,
                Measured::new(p, 0.005).unwrap(),
                Measured::new(r, 0.01).unwrap(),
            )
            .unwrap();
            assert_eq!(u.value.to_bits(), plain.to_bits());
            let e = correction_factor_u(a, Measured::exact(p), Measured::exact(r)).unwrap();
            assert_eq!(e.std_dev, 0.0);
        }
    }
}

#[test]
fn correction_factor_gradient_matches_difference() {
    for a in ARR {
        for (p, r) in [(0.3_f64, 0.5_f64), (0.2, 1.5)] {
            let g = correction_factor_propagate(a, [p, r], [0.0, 0.0], None)
                .unwrap()
                .gradient;
            let h = 1e-6;
            let f = |p: f64, r: f64| correction_factor(a, p, r).unwrap();
            let dp = (f(p + h, r) - f(p - h, r)) / (2.0 * h);
            let dr = (f(p, r + h) - f(p, r - h)) / (2.0 * h);
            assert!(
                (g[0] - dp).abs() < 1e-6 * (1.0 + dp.abs()),
                "dp {} {}",
                g[0],
                dp
            );
            assert!(
                (g[1] - dr).abs() < 1e-6 * (1.0 + dr.abs()),
                "dr {} {}",
                g[1],
                dr
            );
        }
    }
}

#[test]
fn peak_value_bits_and_gradient() {
    for cr in [0.2_f64, 0.5, 0.9] {
        let [n, e] = crossflow_both_mixed_peak(cr).unwrap();
        let u = crossflow_both_mixed_peak_u(Measured::new(cr, 0.01).unwrap()).unwrap();
        assert_eq!(u.ntu.unwrap().value.to_bits(), n.to_bits());
        assert_eq!(u.effectiveness.unwrap().value.to_bits(), e.to_bits());
        let p = crossflow_both_mixed_peak_propagate([cr], [0.0], None).unwrap();
        let h = 1e-6;
        let hi = crossflow_both_mixed_peak(cr + h).unwrap();
        let lo = crossflow_both_mixed_peak(cr - h).unwrap();
        let (dn, de) = ((hi[0] - lo[0]) / (2.0 * h), (hi[1] - lo[1]) / (2.0 * h));
        let gn = p.ntu.unwrap().gradient[0];
        let ge = p.effectiveness.unwrap().gradient[0];
        assert!((gn - dn).abs() < 1e-4 * (1.0 + dn.abs()), "{} {}", gn, dn);
        assert!((ge - de).abs() < 1e-4 * (1.0 + de.abs()), "{} {}", ge, de);
    }
}
