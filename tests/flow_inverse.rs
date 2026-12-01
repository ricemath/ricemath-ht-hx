//! Replay and property tests for the closed-form effectiveness-to-NTU inverses.
mod common;

use ricemath_ht_hx::flow::{
    counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness,
};
use ricemath_ht_hx::flow_inverse::{counterflow_ntu, parallel_flow_ntu, phase_change_ntu};
use ricemath_ht_hx::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let r = common::replay::<T, _>("counterflow_ntu", |_, a| counterflow_ntu(a[0], a[1]));
    let counterflow = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("parallel_flow_ntu", |_, a| parallel_flow_ntu(a[0], a[1]));
    let parallel = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("phase_change_ntu", |_, a| phase_change_ntu(a[0]));
    [counterflow, parallel, (r.rows, r.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(131, 17), (128, 26), (17, 5)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(123, 17), (115, 29), (15, 5)]);
}

#[test]
fn forward_inverse_round_trips() {
    for cr in [0.0_f64, 0.3, 0.9, 1.0 - 1e-7, 1.0] {
        for ntu in [1e-6, 0.4, 2.0, 7.0] {
            let counter = counterflow_effectiveness(ntu, cr).unwrap();
            let parallel = parallel_flow_effectiveness(ntu, cr).unwrap();
            for result in [
                counterflow_ntu(counter, cr).unwrap(),
                parallel_flow_ntu(parallel, cr).unwrap(),
                phase_change_ntu(phase_change_effectiveness(ntu).unwrap()).unwrap(),
            ] {
                assert!(
                    (result - ntu).abs() <= 1e-9 * ntu,
                    "ntu={ntu} cr={cr}: {result}"
                );
            }
        }
    }
}

#[test]
fn limits_and_continuity() {
    assert_eq!(counterflow_ntu(0.5_f64, 1.0), Ok(1.0));
    assert_eq!(counterflow_ntu(0.0_f64, 0.7), Ok(0.0));
    assert!(matches!(
        counterflow_ntu(1.0_f64, 0.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        parallel_flow_ntu(0.5_f64, 1.0),
        Err(Error::NoValue { .. })
    ));
    let at_one = counterflow_ntu(0.6_f64, 1.0).unwrap();
    let near = counterflow_ntu(0.6_f64, 1.0 - 1e-12).unwrap();
    assert!((near - at_one).abs() < 1e-9 * at_one);
}

#[test]
fn input_checks_precede_calculation() {
    for inverse in [counterflow_ntu::<f64>, parallel_flow_ntu::<f64>] {
        assert!(matches!(
            inverse(f64::NAN, f64::NAN),
            Err(Error::InvalidInput {
                name: "effectiveness",
                ..
            })
        ));
        for effectiveness in [0.0, 1.0] {
            assert!(matches!(
                inverse(effectiveness, f64::NAN),
                Err(Error::InvalidInput { name: "cr", .. })
            ));
        }
    }
}

#[test]
fn zero_and_phase_change_limits() {
    for cr in [0.0_f32, 0.7, 1.0] {
        assert_eq!(counterflow_ntu(0.0, cr), Ok(0.0));
        assert_eq!(parallel_flow_ntu(0.0, cr), Ok(0.0));
    }
    assert_eq!(phase_change_ntu(0.0_f32), Ok(0.0));
    assert!(matches!(
        phase_change_ntu(1.0_f32),
        Err(Error::NoValue { .. })
    ));
    for effectiveness in [1e-8_f64, 0.3, 0.9] {
        let phase = phase_change_ntu(effectiveness).unwrap();
        assert_eq!(parallel_flow_ntu(effectiveness, 0.0), Ok(phase));
        let counter = counterflow_ntu(effectiveness, 0.0).unwrap();
        assert!((counter - phase).abs() <= 4.0 * f64::EPSILON * phase);
    }
}
