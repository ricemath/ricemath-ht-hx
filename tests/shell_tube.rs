//! Shell-and-tube fixture replay (routes O, X and P) and relation properties.
mod common;

use ricemath_ht_hx::flow::{
    counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness,
};
use ricemath_ht_hx::shell_tube::{shell_tube_effectiveness, shell_tube_ntu};
use ricemath_ht_hx::{Error, Float};

fn replay_all<T: Float>(inverse_counts: (usize, usize)) {
    let r = common::replay::<T, _>("shell_tube_effectiveness", |v, a| {
        shell_tube_effectiveness(a[0], a[1], common::passes(v))
    });
    assert_eq!((r.rows, r.error_rows), (440, 8));
    let r = common::replay::<T, _>("shell_tube_ntu", |v, a| {
        shell_tube_ntu(a[0], a[1], common::passes(v))
    });
    assert_eq!((r.rows, r.error_rows), inverse_counts);
}

#[test]
fn replay_f64() {
    replay_all::<f64>((392, 59));
}

#[test]
fn replay_f32() {
    replay_all::<f32>((353, 63));
}

#[test]
fn zero_cr_matches_phase_change() {
    for shells in [1, 2, 4] {
        for ntu in [0.0_f64, 1e-8, 0.3, 1.5, 6.0, 100.0] {
            assert_eq!(
                shell_tube_effectiveness(ntu, 0.0, shells),
                phase_change_effectiveness(ntu)
            );
        }
    }
}

#[test]
fn flow_bounds_and_more_shells() {
    for cr in [0.25_f64, 0.75, 1.0] {
        for ntu in [0.3, 1.5, 6.0] {
            let one = shell_tube_effectiveness(ntu, cr, 1).unwrap();
            let four = shell_tube_effectiveness(ntu, cr, 4).unwrap();
            let parallel = parallel_flow_effectiveness(ntu, cr).unwrap();
            let counter = counterflow_effectiveness(ntu, cr).unwrap();
            assert!(parallel <= one && one <= four && four <= counter);
        }
    }
}

#[test]
fn inverse_round_trip() {
    for shells in [1, 2, 4] {
        for cr in [0.0_f64, 0.5, 1.0 - 1e-7, 1.0] {
            for ntu in [0.01, 0.8, 3.0] {
                let v = shell_tube_effectiveness(ntu, cr, shells).unwrap();
                let back = shell_tube_ntu(v, cr, shells).unwrap();
                assert!(
                    (back - ntu).abs() <= 1e-9 * ntu,
                    "shells={shells} cr={cr} ntu={ntu} back={back}"
                );
            }
        }
    }
}

#[test]
fn checks_follow_argument_order_before_limits() {
    for (a, cr, shells, name) in [
        (-1.0_f64, 2.0, 0, "ntu"),
        (0.0, 2.0, 0, "cr"),
        (1.0, 0.5, 0, "shell_passes"),
    ] {
        assert!(matches!(shell_tube_effectiveness(a, cr, shells),
            Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
    for (a, cr, shells, name) in [
        (-1.0_f64, 2.0, 0, "effectiveness"),
        (1.0, 2.0, 0, "cr"),
        (0.0, 0.5, 0, "shell_passes"),
    ] {
        assert!(matches!(shell_tube_ntu(a, cr, shells),
            Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
    assert!(matches!(
        shell_tube_ntu(0.99_f64, 1.0, 1),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        shell_tube_ntu(1.0_f64, 0.0, 4),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn many_shells_allow_overflow_in_combination() {
    assert_eq!(shell_tube_effectiveness(1e6_f64, 0.01, 1000), Ok(1.0));
    assert_eq!(shell_tube_effectiveness(1e6_f32, 0.01, 1000), Ok(1.0));
}
