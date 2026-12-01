//! Replay and property tests for the both-unmixed crossflow effectiveness-to-NTU inverse.
mod common;

use ricemath_ht_hx::crossflow_inverse::crossflow_unmixed_ntu;
use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness;
use ricemath_ht_hx::{Error, Float};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("crossflow_unmixed_ntu", |_, a| {
        crossflow_unmixed_ntu(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (61, 14));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("crossflow_unmixed_ntu", |_, a| {
        crossflow_unmixed_ntu(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (59, 14));
}

#[test]
fn forward_inverse_round_trips() {
    for cr in [0.0_f64, 0.3, 1.0] {
        for ntu in [1e-6, 0.5, 4.0, 20.0] {
            let e = crossflow_unmixed_effectiveness(ntu, cr).unwrap();
            let result = crossflow_unmixed_ntu(e, cr).unwrap();
            assert!(
                (result - ntu).abs() <= 1e-8 * ntu,
                "ntu={ntu} cr={cr}: {result}"
            );
        }
    }
}

fn limits_and_order<T: Float>() {
    let cr = T::HALF;
    assert_eq!(crossflow_unmixed_ntu(T::ZERO, cr), Ok(T::ZERO));
    assert!(matches!(
        crossflow_unmixed_ntu(T::ONE, cr),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        crossflow_unmixed_ntu(T::ONE, T::ZERO),
        Err(Error::NoValue { .. })
    ));
    let mut previous = T::ZERO;
    for e in [0.1, 0.4, 0.7, 0.9] {
        let e = T::from_f64(e);
        let ntu = crossflow_unmixed_ntu(e, cr).unwrap();
        assert!(ntu > previous);
        let result = crossflow_unmixed_effectiveness(ntu, cr).unwrap();
        assert!((result - e).abs() <= T::from_f64(16.0) * T::EPSILON * e);
        previous = ntu;
    }
    let largest = crossflow_unmixed_effectiveness(T::from_f64(1e6), T::ONE).unwrap();
    assert!(matches!(
        crossflow_unmixed_ntu(largest, T::ONE),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn zero_unattainable_and_increasing() {
    limits_and_order::<f64>();
    limits_and_order::<f32>();
}

#[test]
fn input_checks_precede_special_cases() {
    assert!(matches!(
        crossflow_unmixed_ntu(f64::NAN, f64::NAN),
        Err(Error::InvalidInput {
            name: "effectiveness",
            ..
        })
    ));
    for e in [0.0_f64, 1.0] {
        assert!(matches!(
            crossflow_unmixed_ntu(e, f64::NAN),
            Err(Error::InvalidInput { name: "cr", .. })
        ));
    }
}
