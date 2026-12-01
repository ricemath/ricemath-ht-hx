//! Fixture replay and energy-balance properties for exchanger rating.
mod common;

use ricemath_ht_hx::flow::counterflow_effectiveness;
use ricemath_ht_hx::rating::{effectiveness, rate};
use ricemath_ht_hx::{Arrangement, Error, Float, Rating};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("effectiveness", |v, a| {
        effectiveness(common::arrangement(v), a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (105, 9));
    let r = common::replay::<T, _>("rate", |v, a| {
        rate(common::arrangement(v), a[0], a[1], a[2], a[3], a[4]).map(|r| common::field(v, r))
    });
    assert_eq!((r.rows, r.error_rows), (236, 20));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

const VARIANTS: [&str; 8] = [
    "counterflow",
    "parallel_flow",
    "shell_tube_1",
    "shell_tube_2",
    "crossflow_unmixed",
    "crossflow_cmax_mixed",
    "crossflow_cmin_mixed",
    "crossflow_both_mixed",
];

fn relative(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs(),
        "{actual} != {expected} at relative tolerance {tolerance}"
    );
}

fn rating_properties<T: Float>(tolerance: f64) {
    for variant in VARIANTS {
        let arrangement = common::arrangement(variant);
        for (hot, cold, ch, cc, ua) in [(100.0, 20.0, 2.0, 1.0, 1.5), (100.0, 20.0, 1.0, 3.0, 4.0)]
        {
            let [hot, cold, ch, cc, ua] = [hot, cold, ch, cc, ua].map(T::from_f64);
            let r: Rating<T> = rate(arrangement, hot, cold, ch, cc, ua).unwrap();
            relative(
                (ch * (hot - r.t_hot_out)).to_f64(),
                r.duty.to_f64(),
                tolerance,
            );
            relative(
                (cc * (r.t_cold_out - cold)).to_f64(),
                r.duty.to_f64(),
                tolerance,
            );
            assert!(r.t_hot_out >= cold && r.t_hot_out <= hot);
            assert!(r.t_cold_out >= cold && r.t_cold_out <= hot);
            let zero = rate(arrangement, hot, cold, ch, cc, T::ZERO).unwrap();
            assert_eq!(
                zero,
                Rating {
                    duty: T::ZERO,
                    t_hot_out: hot,
                    t_cold_out: cold
                }
            );
            let equal = rate(arrangement, hot, hot, ch, cc, ua).unwrap();
            assert_eq!(
                equal,
                Rating {
                    duty: T::ZERO,
                    t_hot_out: hot,
                    t_cold_out: hot
                }
            );

            let swapped = rate(arrangement, hot, cold, cc, ch, ua).unwrap();
            relative(swapped.duty.to_f64(), r.duty.to_f64(), tolerance);
            relative(
                (hot - swapped.t_hot_out).to_f64(),
                (r.t_cold_out - cold).to_f64(),
                tolerance,
            );
            relative(
                (swapped.t_cold_out - cold).to_f64(),
                (hot - r.t_hot_out).to_f64(),
                tolerance,
            );
            if arrangement == Arrangement::Counterflow {
                let cmin = ch.min(cc);
                let cr = cmin / ch.max(cc);
                let expected =
                    counterflow_effectiveness(ua / cmin, cr).unwrap() * cmin * (hot - cold);
                relative(r.duty.to_f64(), expected.to_f64(), tolerance);
            }
        }
    }
}

#[test]
fn energy_balance_outlet_bounds_and_limits_f64() {
    rating_properties::<f64>(1e-12);
}

#[test]
fn energy_balance_outlet_bounds_and_limits_f32() {
    rating_properties::<f32>(1e-5);
}

#[test]
fn input_checks_follow_argument_order() {
    let bad_shell = Arrangement::ShellTube { shell_passes: 0 };
    for (args, expected) in [
        ([f64::NAN, f64::NAN, 0.0, 0.0, -1.0], "t_hot_in"),
        ([100.0, f64::INFINITY, 0.0, 0.0, -1.0], "t_cold_in"),
        ([100.0, 101.0, 0.0, 0.0, -1.0], "t_cold_in"),
        ([100.0, 20.0, 0.0, 0.0, -1.0], "c_hot"),
        ([100.0, 20.0, 1.0, 0.0, -1.0], "c_cold"),
        ([100.0, 20.0, 1.0, 1.0, -1.0], "ua"),
        ([100.0, 20.0, 1.0, 1.0, 1.0], "shell_passes"),
    ] {
        assert!(matches!(
            rate(bad_shell, args[0], args[1], args[2], args[3], args[4]),
            Err(Error::InvalidInput { name, .. }) if name == expected
        ));
    }
}

#[test]
fn derived_ntu_and_result_overflow_are_reported() {
    assert!(matches!(
        rate(
            Arrangement::Counterflow,
            100.0,
            20.0,
            f64::MIN_POSITIVE,
            1.0,
            f64::MAX
        ),
        Err(Error::InvalidInput { name: "ntu", .. })
    ));
    assert!(matches!(
        rate(Arrangement::Counterflow, f64::MAX, -f64::MAX, 1.0, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        rate(Arrangement::Counterflow, f64::MAX, 0.0, 4.0, 4.0, 4.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        rate(
            Arrangement::CrossflowUnmixed,
            100.0,
            20.0,
            1.0,
            1.0,
            1e6 + 1.0
        ),
        Err(Error::InvalidInput { name: "ntu", .. })
    ));
}
