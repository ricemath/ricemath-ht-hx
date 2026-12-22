//! Replay of the both-mixed F factor against the mpmath reference, and properties.
use ricemath_ht_hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor as f_both;
use ricemath_ht_hx::{Error, Float};

fn check<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let p = T::from_f64(c[2].parse().unwrap());
        let r = T::from_f64(c[3].parse().unwrap());
        let got = f_both(p, r);
        let error = got.as_ref().err().map(|e| match e {
            Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
            Error::NoValue { .. } => "NoValue".into(),
            _ => panic!("{line}: {e:?}"),
        });
        assert_eq!(error.as_deref().unwrap_or("-"), c[4], "{line}");
        if let Ok(y) = got {
            let o: f64 = c[5].parse().unwrap();
            assert!(
                (y.to_f64() - o).abs() <= 4096.0 * T::EPSILON.to_f64() * o,
                "{line}: {y:?}"
            );
            assert!(y.to_f64() <= 1.0 + 4.0 * T::EPSILON.to_f64());
        }
        rows += 1;
    }
    assert!(rows >= 20);
}

#[test]
fn replay_against_reference() {
    check::<f64>(include_str!("data/both_mixed_f.tsv"));
    check::<f32>(include_str!("data/both_mixed_f_f32.tsv"));
}

#[test]
fn capacity_ratio_zero_gives_single_stream_result() {
    for p in [0.1_f64, 0.5, 0.9] {
        let f = f_both(p, 0.0).unwrap();
        assert!((f - 1.0).abs() < 1e-12, "{f}");
    }
}

#[test]
fn p_zero_is_one_and_bad_inputs_fail() {
    assert_eq!(f_both(0.0_f64, 0.7), Ok(1.0));
    for bad in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            f_both(bad, 0.5),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            f_both(0.5, bad),
            Err(Error::InvalidInput { name: "r", .. })
        ));
    }
    assert!(matches!(f_both(0.9_f64, 2.0), Err(Error::NoValue { .. })));
}
