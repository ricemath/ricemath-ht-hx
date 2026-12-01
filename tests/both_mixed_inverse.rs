//! Independent fixture replay and rising-branch properties for both float types.
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_effectiveness as forward, crossflow_both_mixed_ntu as inverse,
    crossflow_both_mixed_peak as peak,
};
use ricemath_ht_hx::{Error, Float};
fn check<T: Float>(text: &str) {
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let a = T::from_f64(r[2].parse().unwrap());
        let result = if r[0].ends_with("peak") {
            peak(a).map(|p| p[0])
        } else {
            inverse(a, T::from_f64(r[3].parse().unwrap()))
        };
        match result {
            Ok(y) => {
                assert_eq!(r[7], "-");
                let o: f64 = r[8].parse().unwrap();
                let scale: f64 = r[10].parse().unwrap();
                let k: f64 = r[11].parse().unwrap();
                let bound = k * T::EPSILON.to_f64() * scale;
                let x: f64 = r[12].parse().unwrap();
                assert!((y.to_f64() - o).abs() <= bound, "{line}: {y:?}");
                assert!((y.to_f64() - x).abs() <= bound + (x - o).abs(), "{line}");
            }
            Err(Error::NoValue { .. }) => assert_eq!(r[7], "NoValue"),
            Err(Error::InvalidInput { name, .. }) => {
                assert_eq!(r[7], format!("InvalidInput:{name}"))
            }
            other => panic!("{line}: {other:?}"),
        }
    }
    for cr in [0.1, 0.25, 0.5, 0.75, 0.9, 1.0].map(T::from_f64) {
        let [n, e] = peak(cr).unwrap();
        for factor in [0.9, 1.1].map(T::from_f64) {
            assert!(e >= forward(n * factor, cr).unwrap());
        }
        for factor in [1e-8, 0.01, 0.1, 0.5, 0.9, 0.99].map(T::from_f64) {
            let target = n * factor;
            let got = inverse(forward(target, cr).unwrap(), cr).unwrap();
            assert!((got - target).abs() <= T::from_f64(100000.0) * T::EPSILON * target);
        }
        assert!(matches!(inverse(e, cr), Err(Error::NoValue { .. })));
        assert_eq!(inverse(T::ZERO, cr), Ok(T::ZERO));
    }
    for bad in [-1.0, 2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(T::from_f64) {
        assert!(matches!(
            peak(bad),
            Err(Error::InvalidInput { name: "cr", .. })
        ));
        assert!(matches!(
            inverse(bad, T::HALF),
            Err(Error::InvalidInput {
                name: "effectiveness",
                ..
            })
        ));
        assert!(matches!(
            inverse(T::HALF, bad),
            Err(Error::InvalidInput { name: "cr", .. })
        ));
    }
}
#[test]
fn replay_and_properties() {
    check::<f64>(include_str!("data/both_mixed_inverse.tsv"));
    check::<f32>(include_str!("data/both_mixed_inverse_f32.tsv"));
    for cr in [f64::from_bits(1), f64::MIN_POSITIVE, 1e-100] {
        let [n, e] = peak(cr).unwrap();
        assert!(n.is_finite() && n > 2.0 && e <= 1.0);
    }
}
