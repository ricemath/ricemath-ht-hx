//! Oracle replay and properties of the both-mixed peak and rising-branch inverse.
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_effectiveness as forward, crossflow_both_mixed_ntu as inverse,
    crossflow_both_mixed_peak as peak,
};
use ricemath_ht_hx::{Error, Float};

#[test]
fn peak_and_rising_branch() {
    for cr in [1e-6, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        let [n, e] = peak(cr).unwrap();
        for factor in [0.9, 1.1] {
            assert!(e >= forward(n * factor, cr).unwrap());
        }
        for factor in [1e-8, 0.01, 0.1, 0.5, 0.9, 0.99] {
            let ntu = n * factor;
            let v = forward(ntu, cr).unwrap();
            assert!((inverse(v, cr).unwrap() - ntu).abs() <= 1e-9 * ntu, "cr={cr} ntu={ntu} v={v} got={:?}", inverse(v, cr));
        }
        assert!(matches!(inverse(e, cr), Err(Error::NoValue { .. })));
    }
}
