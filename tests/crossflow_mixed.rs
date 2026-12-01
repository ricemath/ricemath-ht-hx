//! Replay and independent property tests for mixed-stream crossflow relations.
mod common;

use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_effectiveness, crossflow_cmax_mixed_effectiveness,
    crossflow_cmax_mixed_ntu, crossflow_cmin_mixed_effectiveness, crossflow_cmin_mixed_ntu,
};
use ricemath_ht_hx::flow::phase_change_effectiveness;
use ricemath_ht_hx::{Error, Float};

fn replay_all<T: Float>(expected: [(usize, usize); 5]) {
    let r = common::replay::<T, _>("crossflow_cmax_mixed_effectiveness", |_, a| {
        crossflow_cmax_mixed_effectiveness(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), expected[0]);
    let r = common::replay::<T, _>("crossflow_cmin_mixed_effectiveness", |_, a| {
        crossflow_cmin_mixed_effectiveness(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), expected[1]);
    let r = common::replay::<T, _>("crossflow_both_mixed_effectiveness", |_, a| {
        crossflow_both_mixed_effectiveness(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), expected[2]);
    let r = common::replay::<T, _>("crossflow_cmax_mixed_ntu", |_, a| {
        crossflow_cmax_mixed_ntu(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), expected[3]);
    let r = common::replay::<T, _>("crossflow_cmin_mixed_ntu", |_, a| {
        crossflow_cmin_mixed_ntu(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), expected[4]);
}

#[test]
fn replay_f64() {
    replay_all::<f64>([(151, 7), (151, 7), (151, 7), (134, 26), (132, 17)]);
}

#[test]
fn replay_f32() {
    replay_all::<f32>([(151, 7), (151, 7), (151, 7), (116, 26), (124, 19)]);
}

#[test]
fn zero_capacity_ratio_matches_phase_change() {
    for ntu in [0.01_f64, 1.0, 5.0] {
        let expected = phase_change_effectiveness(ntu).unwrap();
        for actual in [
            crossflow_cmax_mixed_effectiveness(ntu, 0.0),
            crossflow_cmin_mixed_effectiveness(ntu, 0.0),
            crossflow_both_mixed_effectiveness(ntu, 0.0),
        ] {
            assert!(common::close(actual.unwrap(), expected, 4.0));
        }
    }
}

#[test]
fn one_mixed_cases_agree_at_equal_capacity_rates() {
    for ntu in [1e-9_f64, 0.01, 0.125, 1.0, 5.0, 1e4] {
        let cmax = crossflow_cmax_mixed_effectiveness(ntu, 1.0).unwrap();
        let cmin = crossflow_cmin_mixed_effectiveness(ntu, 1.0).unwrap();
        assert!(common::close(cmax, cmin, 4.0));
    }
}

#[test]
fn one_mixed_inverse_round_trips() {
    for cr in [0.0_f64, 0.4, 1.0] {
        for ntu in [1e-5_f64, 0.7, 3.0] {
            let cmax = crossflow_cmax_mixed_effectiveness(ntu, cr).unwrap();
            let cmin = crossflow_cmin_mixed_effectiveness(ntu, cr).unwrap();
            for actual in [
                crossflow_cmax_mixed_ntu(cmax, cr).unwrap(),
                crossflow_cmin_mixed_ntu(cmin, cr).unwrap(),
            ] {
                assert!((actual - ntu).abs() <= 1e-9 * ntu, "{ntu} {cr}: {actual}");
            }
        }
    }
}

#[test]
fn both_mixed_small_ntu_and_series_switch() {
    let tiny = crossflow_both_mixed_effectiveness(1e-9_f64, 0.5).unwrap();
    assert!((tiny - 1e-9).abs() <= 1e-8 * 1e-9);
    let below = crossflow_both_mixed_effectiveness(0.124_f64, 0.5).unwrap();
    let at = crossflow_both_mixed_effectiveness(0.125_f64, 0.5).unwrap();
    assert!((at - below).abs() < 0.01);
}

#[test]
fn unattainable_effectiveness_has_no_value() {
    assert!(matches!(
        crossflow_cmax_mixed_ntu(0.9_f64, 1.0),
        Err(Error::NoValue { .. })
    ));
}
