//! Oracle replay and properties of the both-mixed peak and rising-branch inverse.
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_effectiveness as forward, crossflow_both_mixed_ntu as inverse,
    crossflow_both_mixed_peak as peak,
};
use ricemath_ht_hx::{Error, Float};

#[test]
fn peak_and_rising_branch() {
    for cr in [0.1_f64, 0.25, 0.5, 0.75, 0.9, 1.0] {
        let [n, e] = peak(cr).unwrap();
        for factor in [0.9, 1.1] {
            assert!(e >= forward(n * factor, cr).unwrap());
        }
        for factor in [1e-8, 0.01, 0.1, 0.5, 0.9, 0.99] {
            let ntu = n * factor;
            let v = forward(ntu, cr).unwrap();
            assert!(
                (inverse(v, cr).unwrap() - ntu).abs() <= 1e-9 * ntu,
                "cr={cr} ntu={ntu} v={v} got={:?}",
                inverse(v, cr)
            );
        }
        assert!(matches!(inverse(e, cr), Err(Error::NoValue { .. })));
    }
}

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let a = T::from_f64(r[2].parse().unwrap());
        let result = if r[0].ends_with("peak") {
            peak(a).map(|p| if r[1] == "ntu" { p[0] } else { p[1] })
        } else {
            inverse(a, T::from_f64(r[3].parse().unwrap()))
        };
        if r[7] == "-" {
            let y = result.unwrap().to_f64();
            let o: f64 = r[8].parse().unwrap();
            let scale: f64 = r[10].parse().unwrap();
            let k: f64 = r[11].parse().unwrap();
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!((y - o).abs() <= bound, "{line}: {y} bound {bound}");
            if r[12] != "-" {
                let x: f64 = r[12].parse().unwrap();
                assert!((y - x).abs() <= bound + (x - o).abs(), "{line}");
            }
        } else {
            match result {
                Err(Error::NoValue { .. }) => assert_eq!(r[7], "NoValue", "{line}"),
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(r[7], format!("InvalidInput:{name}"), "{line}");
                }
                other => panic!("{line}: {other:?}"),
            }
        }
        count += 1;
    }
    assert!(count > 90);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/both_mixed_inverse.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/both_mixed_inverse_f32.tsv"));
}

#[test]
fn f32_properties_and_subnormal_ratios() {
    for cr in [0.1_f32, 0.5, 1.0] {
        let [n, e] = peak(cr).unwrap();
        for factor in [0.9, 1.1] {
            assert!(e >= forward(n * factor, cr).unwrap());
        }
        let target = n * 0.5;
        let v = forward(target, cr).unwrap();
        assert!((inverse(v, cr).unwrap() - target).abs() < 256.0 * f32::EPSILON * target);
        assert!(matches!(inverse(e, cr), Err(Error::NoValue { .. })));
    }
    for cr in [f64::from_bits(1), f64::MIN_POSITIVE, 1e-100] {
        let [n, e] = peak(cr).unwrap();
        assert!(n.is_finite() && n > 2.0 && e <= 1.0);
    }
}
