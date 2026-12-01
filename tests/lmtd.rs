//! LMTD fixture replays (routes O and X) and route P properties.

mod common;

use ricemath_ht_hx::lmtd::{counterflow_lmtd, log_mean_temperature_difference, parallel_flow_lmtd};
use ricemath_ht_hx::{Error, Float};

fn replay_all<T: Float>(expected: [(usize, usize); 3]) {
    let r = common::replay::<T, _>("log_mean_temperature_difference", |_, a| {
        log_mean_temperature_difference(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), expected[0]);
    let r = common::replay::<T, _>("counterflow_lmtd", |_, a| {
        counterflow_lmtd(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows), expected[1]);
    let r = common::replay::<T, _>("parallel_flow_lmtd", |_, a| {
        parallel_flow_lmtd(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows), expected[2]);
}

#[test]
fn replay_f64() {
    replay_all::<f64>([(81, 8), (22, 14), (20, 13)]);
}

#[test]
fn replay_f32() {
    replay_all::<f32>([(81, 9), (22, 14), (20, 13)]);
}

const PAIRS: [(f64, f64); 5] = [
    (1.0, 4.0),
    (10.0, 10.5),
    (1e-3, 1e3),
    (7.0, 7.0),
    (1.0, 1.0 + 1.0 / 1_073_741_824.0),
];

#[test]
fn log_mean_is_symmetric() {
    for (a, b) in PAIRS {
        assert_eq!(
            log_mean_temperature_difference(a, b),
            log_mean_temperature_difference(b, a)
        );
    }
}

#[test]
fn log_mean_is_between_geometric_and_arithmetic_means() {
    for (a, b) in [(1.0_f64, 4.0), (10.0, 10.5), (1e-3, 1e3)] {
        let mean = log_mean_temperature_difference(a, b).unwrap();
        assert!(mean >= (a * b).sqrt(), "a={a}, b={b}, mean={mean}");
        assert!(mean <= f64::midpoint(a, b), "a={a}, b={b}, mean={mean}");
    }
}

#[test]
fn equal_ends_give_the_end_difference() {
    assert_eq!(log_mean_temperature_difference(7.0_f64, 7.0), Ok(7.0));
    assert_eq!(log_mean_temperature_difference(7.0_f32, 7.0), Ok(7.0));
}

#[test]
fn log_mean_scales_with_the_end_differences() {
    for (a, b) in PAIRS {
        let expected = 3.0 * log_mean_temperature_difference(a, b).unwrap();
        let actual = log_mean_temperature_difference(3.0 * a, 3.0 * b).unwrap();
        assert!((actual - expected).abs() <= 4.0 * f64::EPSILON * expected);
    }
}

#[test]
fn temperature_cross_and_invalid_input() {
    assert!(matches!(
        counterflow_lmtd(100.0_f64, 30.0, 40.0, 105.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        counterflow_lmtd(f64::NAN, 1.0, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "t_hot_in",
            ..
        })
    ));
}

#[test]
fn inputs_are_checked_in_argument_order_before_end_differences() {
    for function in [counterflow_lmtd::<f64>, parallel_flow_lmtd::<f64>] {
        let names = ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"];
        for (index, name) in names.into_iter().enumerate() {
            let mut temperatures = [0.0; 4];
            temperatures[index..].fill(f64::NAN);
            assert!(matches!(
                function(temperatures[0], temperatures[1], temperatures[2], temperatures[3]),
                Err(Error::InvalidInput { name: actual, .. }) if actual == name
            ));
        }
    }
    assert!(matches!(
        log_mean_temperature_difference(0.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "dt_a", .. })
    ));
}
