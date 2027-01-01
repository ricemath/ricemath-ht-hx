//! Tests of the counterflow, parallel-flow and `Cr = 0` effectiveness (seed): the replay of
//! every fixture row with the routes O, X and P, and properties of the relations.

mod common;

use ricemath_ht_hx::flow::{
    counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness,
};
use ricemath_ht_hx::{Error, Float};

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    [
        counts(common::replay::<T, _>(
            "counterflow_effectiveness",
            |_, a| counterflow_effectiveness(a[0], a[1]),
        )),
        counts(common::replay::<T, _>(
            "parallel_flow_effectiveness",
            |_, a| parallel_flow_effectiveness(a[0], a[1]),
        )),
        counts(common::replay::<T, _>(
            "phase_change_effectiveness",
            |_, a| phase_change_effectiveness(a[0]),
        )),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(151, 7), (151, 7), (19, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(151, 7), (151, 7), (19, 3)]);
}

const CRS: [f64; 6] = [0.0, 0.1, 0.5, 0.9, 1.0 - 1.0 / 1_048_576.0, 1.0];
const NTUS: [f64; 7] = [1e-6, 0.1, 0.7, 1.0, 3.0, 12.0, 60.0];

/// Route P: the effectiveness is in [0, 1], parallel flow is at most counterflow, and parallel
/// flow is at most its limit 1 / (1 + Cr).
#[test]
fn bounds_and_order() {
    for c in CRS {
        for n in NTUS {
            let cf = counterflow_effectiveness(n, c).unwrap();
            let pf = parallel_flow_effectiveness(n, c).unwrap();
            assert!((0.0..=1.0).contains(&cf), "n={n} c={c}: {cf}");
            assert!(pf <= cf * (1.0 + 4.0 * f64::EPSILON), "n={n} c={c}");
            assert!(
                pf <= (1.0 / (1.0 + c)) * (1.0 + 4.0 * f64::EPSILON),
                "n={n} c={c}"
            );
        }
    }
}

/// Route P: at Cr = 1 counterflow is NTU / (1 + NTU), and the values at Cr just below 1 join
/// it without a jump (the 0/0 form of the textbook).
#[test]
fn counterflow_is_continuous_at_cr_one() {
    for n in NTUS {
        let at_one = counterflow_effectiveness(n, 1.0).unwrap();
        assert!(common::close(at_one, n / (1.0 + n), 2.0), "n={n}");
        let near = counterflow_effectiveness(n, 1.0 - 1e-9).unwrap();
        assert!(
            Float::abs(near - at_one) <= 1e-8 * at_one,
            "n={n}: {near} {at_one}"
        );
    }
}

/// Route P: for a small NTU every arrangement gives eps = NTU - (1 + Cr) NTU^2 / 2 + ...
/// for parallel flow and NTU - (1 - Cr) ... for counterflow: both start as NTU.
/// Route P: for 0 <= Cr <= 1 the counterflow and parallel-flow closed forms
/// satisfy 0 <= NTU - effectiveness <= NTU^2. The bound includes the analytic
/// finite-NTU remainder as well as the 16-epsilon forward rounding allowance.
#[test]
fn small_ntu_limit() {
    for c in CRS {
        let n = 1e-9;
        let bound = n * n + 16.0 * f64::EPSILON * n;
        for value in [
            counterflow_effectiveness(n, c).unwrap(),
            parallel_flow_effectiveness(n, c).unwrap(),
        ] {
            assert!((value - n).abs() <= bound, "n={n} c={c}: {value}");
        }
    }
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for c in [0.0_f32, 0.25, 0.75, 1.0] {
        for n in [0.0_f32, 0.01, 0.5, 2.0, 9.0] {
            let (c64, n64) = (f64::from(c), f64::from(n));
            let pairs = [
                (
                    counterflow_effectiveness(n, c).unwrap(),
                    counterflow_effectiveness(n64, c64).unwrap(),
                ),
                (
                    parallel_flow_effectiveness(n, c).unwrap(),
                    parallel_flow_effectiveness(n64, c64).unwrap(),
                ),
                (
                    phase_change_effectiveness(n).unwrap(),
                    phase_change_effectiveness(n64).unwrap(),
                ),
            ];
            for (a, b) in pairs {
                let err = (f64::from(a) - b).abs();
                assert!(err <= 16.0 * f64::from(f32::EPSILON) * b, "n={n} c={c}");
            }
        }
    }
}

/// The input checks come first, ntu before cr.
#[test]
fn ntu_is_checked_before_cr() {
    assert!(matches!(
        counterflow_effectiveness(-1.0_f64, 2.0),
        Err(Error::InvalidInput { name: "ntu", .. })
    ));
    assert!(matches!(
        parallel_flow_effectiveness(1.0_f32, f32::NAN),
        Err(Error::InvalidInput { name: "cr", .. })
    ));
}
