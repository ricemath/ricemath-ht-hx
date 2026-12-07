//! Boundary tests aimed at mutants of `src/correction.rs`.
use ricemath_ht_hx::{Error, shell_tube_correction_factor as f};

const AT_ONE: Error = Error::NoValue {
    reason: "P is at or above 1, or P times R is at or above 1",
};

/// `P = 1` with `P R < 1`: only the first half of the guard is true.
#[test]
fn p_exactly_one_alone_takes_the_p_guard() {
    for n in [1_u32, 2, 3] {
        for r in [0.25_f64, 0.5, 0.75] {
            assert_eq!(f(1.0_f64, r, n), Err(AT_ONE), "r={r} n={n}");
        }
        for r in [0.25_f32, 0.5, 0.75] {
            assert_eq!(f(1.0_f32, r, n), Err(AT_ONE), "r={r} n={n}");
        }
    }
}

/// `P < 1` with `P R` exactly 1 or above: only the second half of the guard is true.
#[test]
fn p_times_r_at_one_alone_takes_the_p_guard() {
    for n in [1_u32, 2, 4] {
        for (p, r) in [(0.5_f64, 2.0_f64), (0.25, 4.0), (0.5, 3.0), (0.75, 2.0)] {
            assert_eq!(f(p, r, n), Err(AT_ONE), "p={p} r={r} n={n}");
        }
        for (p, r) in [(0.5_f32, 2.0_f32), (0.25, 4.0), (0.5, 3.0), (0.75, 2.0)] {
            assert_eq!(f(p, r, n), Err(AT_ONE), "p={p} r={r} n={n}");
        }
    }
}
