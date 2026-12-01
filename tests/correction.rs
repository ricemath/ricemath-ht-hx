//! Replay of the shell-and-tube LMTD correction factor and the largest `P`, and route P.

mod common;

use ricemath_ht_hx::correction::{shell_tube_correction_factor, shell_tube_max_p};
use ricemath_ht_hx::Error;

fn replay_f64_counts() -> [(usize, usize); 2] {
    let r = common::replay::<f64, _>("shell_tube_correction_factor", |v, a| {
        shell_tube_correction_factor(a[0], a[1], common::passes(v))
    });
    let s = common::replay::<f64, _>("shell_tube_max_p", |v, a| {
        shell_tube_max_p(a[0], common::passes(v))
    });
    [(r.rows, r.error_rows), (s.rows, s.error_rows)]
}

fn replay_f32_counts() -> [(usize, usize); 2] {
    let r = common::replay::<f32, _>("shell_tube_correction_factor", |v, a| {
        shell_tube_correction_factor(a[0], a[1], common::passes(v))
    });
    let s = common::replay::<f32, _>("shell_tube_max_p", |v, a| {
        shell_tube_max_p(a[0], common::passes(v))
    });
    [(r.rows, r.error_rows), (s.rows, s.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_f64_counts(), [(248, 32), (34, 4)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_f32_counts(), [(248, 32), (34, 4)]);
}

/// Route P: `F = 1` at `P = 0` and at `R = 0`.
#[test]
fn f_is_one_at_zero_p_or_zero_r() {
    for n in [1_u32, 2, 4] {
        for r in [0.0_f64, 0.5, 1.0, 2.0, 4.0] {
            assert_eq!(shell_tube_correction_factor(0.0, r, n).unwrap(), 1.0);
        }
        for p in [0.0_f64, 0.2, 0.5, 0.9] {
            assert_eq!(shell_tube_correction_factor(p, 0.0, n).unwrap(), 1.0);
        }
    }
}

/// Route P: `F` falls as `P` rises, and stays above 0, up to just below the largest `P`.
#[test]
fn f_falls_as_p_rises() {
    for r in [0.5_f64, 1.0, 2.0] {
        for n in [1_u32, 2, 4] {
            let pmax = shell_tube_max_p(r, n).unwrap();
            let mut prev = f64::INFINITY;
            for frac in [0.1_f64, 0.4, 0.7, 0.95] {
                let p = frac * pmax;
                let got = shell_tube_correction_factor(p, r, n).unwrap();
                assert!(got > 0.0, "r={r} n={n} p={p}: {got}");
                assert!(got < prev, "r={r} n={n} p={p}: {got} not below {prev}");
                prev = got;
            }
        }
    }
}

/// Route P: naming the other stream does not change `F` (`F(P, R) = F(P R, 1 / R)`).
#[test]
fn f_of_the_other_stream() {
    let cases = [(0.3_f64, 0.5_f64), (0.2, 2.0), (0.4, 1.5)];
    for n in [1_u32, 2] {
        for (p, r) in cases {
            let a = shell_tube_correction_factor(p, r, n).unwrap();
            let b = shell_tube_correction_factor(p * r, 1.0 / r, n).unwrap();
            let rel = (a - b).abs() / a.abs();
            assert!(rel <= 1e-12, "p={p} r={r} n={n}: {a} vs {b}, rel {rel}");
        }
    }
}

/// Route P: `F` at `R = 1 - 1e-9`, `1` and `1 + 1e-9` (`P = 0.4`, one shell) joins.
#[test]
fn f_is_continuous_at_r_one() {
    let p = 0.4_f64;
    let n = 1_u32;
    let below = shell_tube_correction_factor(p, 1.0 - 1e-9, n).unwrap();
    let at = shell_tube_correction_factor(p, 1.0, n).unwrap();
    let above = shell_tube_correction_factor(p, 1.0 + 1e-9, n).unwrap();
    assert!((below - at).abs() < 1e-8, "{below} {at}");
    assert!((above - at).abs() < 1e-8, "{above} {at}");
    assert!((below - above).abs() < 1e-8, "{below} {above}");
}

/// Route P: `P` just above the largest `P` has no `F`; `P` above 1 is an input error.
#[test]
fn above_the_largest_p_and_a_p_above_one() {
    for r in [0.5_f64, 1.0, 2.0] {
        for n in [1_u32, 2, 4] {
            let pmax = shell_tube_max_p(r, n).unwrap();
            let p = 1.001 * pmax;
            assert!(
                matches!(
                    shell_tube_correction_factor(p, r, n),
                    Err(Error::NoValue { .. })
                ),
                "r={r} n={n} p={p} pmax={pmax}"
            );
        }
    }
    assert!(matches!(
        shell_tube_correction_factor(1.5_f64, 0.5, 1),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}
