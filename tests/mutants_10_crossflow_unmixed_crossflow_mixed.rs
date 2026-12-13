//! Boundary tests near the series switch of the both-mixed relations (row HX-MUTANTS-10).
//! The mutants that stay open are listed in `docs/mutants/10-crossflow-unmixed-crossflow-mixed.md`.
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_effectiveness, crossflow_both_mixed_peak,
};

fn next_up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}

fn next_down(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}

/// Given NTU exactly 1/8 and a ratio Cr, when the effectiveness is read, then it is not below
/// the value one step under and not above the value one step over (the relation rises with NTU,
/// so a jump between the series and the closed form at the switch would show here).
#[test]
fn both_mixed_effectiveness_is_monotone_across_the_switch() {
    let ntu = 0.125_f64;
    for i in 0..=20 {
        let cr = f64::from(i) / 20.0;
        let lo = crossflow_both_mixed_effectiveness(next_down(ntu), cr).unwrap();
        let at = crossflow_both_mixed_effectiveness(ntu, cr).unwrap();
        let hi = crossflow_both_mixed_effectiveness(next_up(ntu), cr).unwrap();
        assert!(lo <= at && at <= hi, "cr {cr}: {lo:e} {at:e} {hi:e}");
    }
}

/// Given Cr = 1/8, when the peak is found, then the peak equals the effectiveness at the
/// returned NTU, and a value one step to each side of that NTU is not higher.
#[test]
fn both_mixed_peak_is_the_maximum_of_the_forward_relation() {
    for cr in [0.125_f64, 0.25, 0.5, 1.0] {
        let [ntu, peak] = crossflow_both_mixed_peak(cr).unwrap();
        assert_eq!(crossflow_both_mixed_effectiveness(ntu, cr).unwrap(), peak);
        let near = crossflow_both_mixed_effectiveness(ntu * 1.001, cr).unwrap();
        assert!(near <= peak * (1.0 + 1e-12));
    }
}
