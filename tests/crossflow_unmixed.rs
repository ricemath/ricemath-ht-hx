//! Replay and independent property checks for crossflow with both fluids unmixed.
mod common;

use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness;
use ricemath_ht_hx::flow::{
    counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness,
};
use ricemath_ht_hx::{Error, Float};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("crossflow_unmixed_effectiveness", |_, a| {
        crossflow_unmixed_effectiveness(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (152, 8));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("crossflow_unmixed_effectiveness", |_, a| {
        crossflow_unmixed_effectiveness(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (152, 8));
}

fn properties<T: Float>() {
    for ntu in [0.0, 1e-7, 0.1, 1.0, 4.0, 30.0, 1e6] {
        let ntu = T::from_f64(ntu);
        assert_eq!(
            crossflow_unmixed_effectiveness(ntu, T::ZERO),
            phase_change_effectiveness(ntu)
        );
    }
    for cr in [0.2, 0.6, 1.0] {
        let cr = T::from_f64(cr);
        for ntu in [0.1, 1.0, 4.0, 30.0] {
            let ntu = T::from_f64(ntu);
            let e = crossflow_unmixed_effectiveness(ntu, cr).unwrap();
            assert!(e <= counterflow_effectiveness(ntu, cr).unwrap());
            assert!(e >= parallel_flow_effectiveness(ntu, cr).unwrap());
        }
        let ntu = T::from_f64(1e-7);
        let e = crossflow_unmixed_effectiveness(ntu, cr).unwrap();
        assert!((e - ntu).abs() <= T::from_f64(1e-6) * ntu);
    }
    let e = crossflow_unmixed_effectiveness(T::from_f64(1e6), T::ONE).unwrap();
    assert!(e < T::ONE && e > T::from_f64(0.999));
    assert!(matches!(
        crossflow_unmixed_effectiveness(T::from_f64(2e6), T::ONE),
        Err(Error::InvalidInput { name: "ntu", .. })
    ));
}

#[test]
fn route_p_f64() {
    properties::<f64>();
}

#[test]
fn route_p_f32() {
    properties::<f32>();
}

#[test]
fn input_checks_precede_zero_limits_and_follow_argument_order() {
    for (ntu, cr, name) in [
        (2e6, f64::NAN, "ntu"),
        (0.0, f64::NAN, "cr"),
        (0.0, -0.1, "cr"),
        (f64::INFINITY, 0.0, "ntu"),
    ] {
        assert!(matches!(
            crossflow_unmixed_effectiveness(ntu, cr),
            Err(Error::InvalidInput { name: got, .. }) if got == name
        ));
    }
    assert_eq!(crossflow_unmixed_effectiveness(0.0_f64, 1.0), Ok(0.0));
    assert_eq!(crossflow_unmixed_effectiveness(0.0_f32, 1.0), Ok(0.0));
}

#[test]
fn tmp_print_bits() {
    for (a, b, c, e) in [(1.0_f64, 0.5_f64, 1.0_f32, 0.5_f32), (2.0, 0.75, 2.0, 0.75)] {
        let d = crossflow_unmixed_effectiveness(a, b).unwrap();
        let s = crossflow_unmixed_effectiveness(c, e).unwrap();
        println!("EFF {a} {b} {:016x} {:08x}", d.to_bits(), s.to_bits());
    }
    for (a, b, c, e) in [(0.2_f64, 0.5_f64, 0.2_f32, 0.5_f32), (0.4, 0.75, 0.4, 0.75)] {
        let d = ricemath_ht_hx::crossflow_unmixed_ntu(a, b).unwrap();
        let s = ricemath_ht_hx::crossflow_unmixed_ntu(c, e).unwrap();
        println!("NTU {a} {b} {:016x} {:08x}", d.to_bits(), s.to_bits());
    }
}
