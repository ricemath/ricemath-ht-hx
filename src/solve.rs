//! The private bracketing solver of the inverse functions.
//!
//! Design point C6 (`PLAN.md`). [`solve_monotone`] finds `x` with `f(x) = target` for a
//! function `f` that is monotonic (rising or falling) between the ends of a bracket. Its
//! rule, in this order:
//!
//! 1. `f(lo)` and `f(hi)`. An error of `f` passes through unchanged (also in the later steps).
//! 2. The target is "inside" when it is between `f(lo)` and `f(hi)`, the ends included. When
//!    it is not inside, the bracket grows by [`Grow`]: `Up` sets `lo = hi` and `hi = 2 * hi`;
//!    `Down` sets `hi = lo` and `lo = lo / 2`; `No` does not grow. The growth stops with
//!    [`Error::NoValue`] when `hi` is not finite, when `lo` is 0, after 2200 growth steps, or
//!    at once for `No`.
//! 3. When `f(lo)` or `f(hi)` is equal to the target, that end is the result.
//! 4. Refinement, at most 200 steps; then [`Error::NoConvergence`]. A step takes the Illinois
//!    point (false position with the weight of an end halved when the same end moved two
//!    times in a row). It takes the middle of the bracket when the Illinois point is not
//!    strictly inside the bracket, or when the bracket is wider than half of its width two
//!    steps before (so the first step is a bisection). The new point replaces the end whose value has the same side of the target.
//!    The refinement stops when `f(x)` is equal to the target (result `x`), when the new point
//!    is equal to an end, or when `hi - lo <= 2 * EPSILON * max(|lo|, |hi|)`; the result is
//!    then the end whose value is nearer to the target.
//!
//! The solver uses no allocation and no other crate. The result is the root of the computed
//! `f` to the rounding of the bracket; the error that the rounding of `f` adds is the
//! condition of the problem (the fixture scale of an inverse function, `PLAN.md` design
//! point C9).

use crate::error::Error;
use crate::float::Float;

/// How the bracket of [`solve_monotone`] may grow when the target is not inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grow {
    /// The bracket does not grow: a target outside it gives `Error::NoValue`.
    No,
    /// `lo = hi`, `hi = 2 * hi` until the target is inside (a branch that ends at infinity).
    Up,
    /// `hi = lo`, `lo = lo / 2` until the target is inside (a branch that ends at 0).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "no relation grows a bracket toward 0 yet; the variant is the tested contract of solve_monotone"
        )
    )]
    Down,
}

const GROWTH_STEPS: usize = 2200;
const REFINE_STEPS: usize = 200;

fn inside<T: Float>(a: T, b: T, target: T) -> bool {
    (a <= target && target <= b) || (b <= target && target <= a)
}

/// Returns `x` in the bracket (after growth) with `f(x) = target`, for `f` monotonic in it.
/// The rule is in the module doc.
pub(crate) fn solve_monotone<T: Float, F: Fn(T) -> Result<T, Error>>(
    f: F,
    lo: T,
    hi: T,
    grow: Grow,
    target: T,
) -> Result<T, Error> {
    let (mut lo, mut hi, f_lo, f_hi) = grow_bracket(&f, lo, hi, grow, target)?;
    if f_lo == target {
        return Ok(lo);
    }
    if f_hi == target {
        return Ok(hi);
    }
    // Residuals; the sign of `g_lo` is the side of `lo`.
    let (mut g_lo, mut g_hi) = (f_lo - target, f_hi - target);
    let (mut w_lo, mut w_hi) = (g_lo, g_hi);
    let lo_side_negative = g_lo < T::ZERO;
    let mut last_end = 0_i8; // -1: lo moved, 1: hi moved
    let mut widths = [hi - lo, hi - lo];
    for _ in 0..REFINE_STEPS {
        let width = hi - lo;
        if width <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) {
            break;
        }
        let mut x = hi - w_hi * (width / (w_hi - w_lo));
        let strictly_inside = x > lo && x < hi;
        if !strictly_inside || width > T::HALF * widths[0] {
            x = lo + width * T::HALF;
        }
        widths = [widths[1], width];
        if x <= lo || x >= hi {
            break;
        }
        let fx = f(x)?;
        if fx == target {
            return Ok(x);
        }
        let gx = fx - target;
        if (gx < T::ZERO) == lo_side_negative {
            lo = x;
            g_lo = gx;
            w_lo = gx;
            if last_end == -1 {
                w_hi = w_hi * T::HALF;
            }
            last_end = -1;
        } else {
            hi = x;
            g_hi = gx;
            w_hi = gx;
            if last_end == 1 {
                w_lo = w_lo * T::HALF;
            }
            last_end = 1;
        }
        if hi - lo <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) {
            return Ok(if g_lo.abs() <= g_hi.abs() { lo } else { hi });
        }
    }
    if hi - lo <= T::TWO * T::EPSILON * lo.abs().max(hi.abs()) || lo + (hi - lo) * T::HALF <= lo {
        return Ok(if g_lo.abs() <= g_hi.abs() { lo } else { hi });
    }
    Err(Error::NoConvergence {
        reason: "the bracketing solver reached its step limit",
    })
}

// Evaluate and grow the bracket in the same order as the solver's public rule.
fn grow_bracket<T: Float, F: Fn(T) -> Result<T, Error>>(
    f: &F,
    lo: T,
    hi: T,
    grow: Grow,
    target: T,
) -> Result<(T, T, T, T), Error> {
    let (mut lo, mut hi) = (lo, hi);
    let mut f_lo = f(lo)?;
    let mut f_hi = f(hi)?;
    let mut steps = 0;
    while !inside(f_lo, f_hi, target) {
        steps += 1;
        if grow == Grow::No || steps > GROWTH_STEPS {
            return Err(no_value());
        }
        if grow == Grow::Up {
            lo = hi;
            f_lo = f_hi;
            hi = hi * T::TWO;
            if !hi.is_finite() {
                return Err(no_value());
            }
            f_hi = f(hi)?;
        } else {
            hi = lo;
            f_hi = f_lo;
            lo = lo * T::HALF;
            if lo == T::ZERO {
                return Err(no_value());
            }
            f_lo = f(lo)?;
        }
    }
    Ok((lo, hi, f_lo, f_hi))
}

fn no_value() -> Error {
    Error::NoValue {
        reason: "no value of the branch gives the target",
    }
}

#[cfg(test)]
mod tests {
    use super::{GROWTH_STEPS, Grow, solve_monotone};
    use crate::error::Error;
    use crate::float::Float;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        Float::abs(a - b) <= rel * Float::abs(b)
    }

    #[test]
    fn rising_and_falling() {
        let x = solve_monotone(|x: f64| Ok(x * x + x), 0.0, 10.0, Grow::No, 6.0).unwrap();
        assert!(close(x, 2.0, 4.0 * f64::EPSILON), "{x}");
        let x = solve_monotone(|x: f64| Ok(1.0 / x), 0.25, 4.0, Grow::No, 3.0).unwrap();
        assert!(close(x, 1.0 / 3.0, 4.0 * f64::EPSILON), "{x}");
        let x = solve_monotone(|x: f32| Ok(x * x * x), 0.0, 2.0, Grow::No, 0.125).unwrap();
        assert!(
            close(f64::from(x), 0.5, 4.0 * f64::from(f32::EPSILON)),
            "{x}"
        );
    }

    #[test]
    fn ends_and_no_value() {
        assert_eq!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.0, 1.0, Grow::No, 1.0),
            Ok(0.0)
        );
        assert_eq!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.0, 1.0, Grow::No, 2.0),
            Ok(1.0)
        );
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x), 0.0, 1.0, Grow::No, 2.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn growth() {
        let x = solve_monotone(|x: f64| Ok(x), 1.0, 2.0, Grow::Up, 1e300).unwrap();
        assert!(close(x, 1e300, 4.0 * f64::EPSILON), "{x}");
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x / (1.0 + x)), 1.0, 2.0, Grow::Up, 1.5),
            Err(Error::NoValue { .. })
        ));
        let x = solve_monotone(|x: f64| Ok(1.0 / x), 0.5, 1.0, Grow::Down, 1e30).unwrap();
        assert!(close(x, 1e-30, 4.0 * f64::EPSILON), "{x}");
        assert!(matches!(
            solve_monotone(|x: f64| Ok(x + 1.0), 0.5, 1.0, Grow::Down, 0.5),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn errors_pass_through() {
        let f = |x: f64| {
            if x > 0.5 {
                Err(Error::NoConvergence { reason: "test" })
            } else {
                Ok(x)
            }
        };
        assert_eq!(
            solve_monotone(f, 0.0, 1.0, Grow::No, 0.25),
            Err(Error::NoConvergence { reason: "test" })
        );
    }

    #[test]
    fn a_step_function_stops_at_the_jump() {
        let f = |x: f64| Ok(if x < 1.0 / 3.0 { 0.0 } else { 1.0 });
        let x = solve_monotone(f, 0.0, 1.0, Grow::No, 0.5).unwrap();
        assert!(close(x, 1.0 / 3.0, 4.0 * f64::EPSILON), "{x}");
    }

    #[test]
    fn mutants_growth_budget_and_no_growth() {
        use core::cell::Cell;
        for (grow, expected) in [(Grow::No, 2), (Grow::Up, GROWTH_STEPS + 2)] {
            let calls = Cell::new(0);
            let result = solve_monotone(
                |_: f64| {
                    calls.set(calls.get() + 1);
                    assert!(calls.get() <= expected);
                    Ok(0.0)
                },
                0.0,
                0.0,
                grow,
                1.0,
            );
            assert!(matches!(result, Err(Error::NoValue { .. })));
            assert_eq!(calls.get(), expected);
        }
    }

    #[test]
    fn mutants_quadratic_trial_order() {
        use core::cell::Cell;
        // Exact bisection and secant intersections for y=x^2, then a forced midpoint.
        let trials = [0.0_f64, 4.0, 2.0, 0.5, 0.8, 1.4];
        for (sign, shift, mirror) in [
            (1.0, 0.0, false),
            (-1.0, 0.0, false),
            (1.0, 4.0, false),
            (1.0, 0.0, true),
            (1.0, -4.0, true),
        ] {
            let calls = Cell::new(0);
            let result = solve_monotone(
                |x: f64| {
                    let i = calls.get();
                    calls.set(i + 1);
                    if i == trials.len() {
                        return Err(Error::NoValue {
                            reason: "trace complete",
                        });
                    }
                    let t = if mirror { 4.0 - (x - shift) } else { x - shift };
                    let expected = if mirror && i < 2 {
                        trials[1 - i]
                    } else {
                        trials[i]
                    };
                    assert!(
                        Float::abs(t - expected) <= 8.0 * f64::EPSILON,
                        "trial {i}: {x}"
                    );
                    Ok(sign * t * t)
                },
                shift,
                4.0 + shift,
                Grow::No,
                sign,
            );
            assert_eq!(
                result,
                Err(Error::NoValue {
                    reason: "trace complete"
                })
            );
            assert_eq!(calls.get(), trials.len() + 1);
        }
    }

    #[test]
    fn mutants_tolerance_and_residual_selection() {
        use core::cell::Cell;
        // One and two ulps at 1 are already within the inclusive width tolerance.
        for ulps in [1_u64, 2] {
            let lo = 1.0_f64;
            let hi = f64::from_bits(lo.to_bits() + ulps);
            for (left, right, expected) in [(-1.0, 1.0, lo), (-2.0, 1.0, hi), (1.0, -2.0, lo)] {
                let calls = Cell::new(0);
                let answer = solve_monotone(
                    |x: f64| {
                        calls.set(calls.get() + 1);
                        Ok(if x.to_bits() == lo.to_bits() {
                            left
                        } else {
                            right
                        })
                    },
                    lo,
                    hi,
                    Grow::No,
                    0.0,
                )
                .unwrap();
                assert_eq!(answer.to_bits(), expected.to_bits());
                assert_eq!(calls.get(), 2);
            }
        }
    }

    #[test]
    fn mutants_refinement_limit_is_an_error() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let answer = solve_monotone(
            |x: f64| {
                calls.set(calls.get() + 1);
                Ok(if x < f64::MIN_POSITIVE { -1.0 } else { 1.0 })
            },
            0.0,
            f64::MAX,
            Grow::No,
            0.0,
        );
        assert_eq!(
            answer,
            Err(Error::NoConvergence {
                reason: "the bracketing solver reached its step limit"
            })
        );
        assert_eq!(calls.get(), 202);
    }

    #[test]
    fn mutants_illinois_halves_the_retained_weight() {
        use core::cell::Cell;
        // A continuous monotone piecewise-linear function with exact rational intersections.
        // Its values at x=0,1,4/3,2,4 are 0,1/2,3/4,2,16 respectively.
        let trials = [0.0_f64, 4.0, 2.0, 1.0, 4.0 / 3.0, 14.0 / 9.0];
        for mirror in [false, true] {
            let calls = Cell::new(0);
            let answer = solve_monotone(
                |x: f64| {
                    let i = calls.get();
                    calls.set(i + 1);
                    if i == trials.len() {
                        return Err(Error::NoValue {
                            reason: "trace complete",
                        });
                    }
                    let x = if mirror { 4.0 - x } else { x };
                    let expected = if mirror && i < 2 {
                        trials[1 - i]
                    } else {
                        trials[i]
                    };
                    assert!(
                        Float::abs(x - expected) <= 4.0 * f64::EPSILON,
                        "trial {i}: {x}"
                    );
                    Ok(if x <= 1.0 {
                        x * 0.5
                    } else if x <= 4.0 / 3.0 {
                        0.5 + (x - 1.0) * 0.75
                    } else if x <= 2.0 {
                        0.75 + (x - 4.0 / 3.0) * 1.875
                    } else {
                        2.0 + (x - 2.0) * 7.0
                    })
                },
                0.0,
                4.0,
                Grow::No,
                1.0,
            );
            assert_eq!(
                answer,
                Err(Error::NoValue {
                    reason: "trace complete"
                })
            );
            assert_eq!(calls.get(), trials.len() + 1);
        }
    }

    #[test]
    fn mutants_refined_bracket_selects_nearest_end() {
        use core::cell::Cell;
        let lo = 1.0_f64;
        let hi = f64::from_bits(lo.to_bits() + 4);
        let middle = f64::from_bits(lo.to_bits() + 2);
        for (left, expected) in [(-1.0, lo), (-2.0, middle)] {
            let calls = Cell::new(0);
            let answer = solve_monotone(
                |x: f64| {
                    calls.set(calls.get() + 1);
                    Ok(if x.to_bits() == lo.to_bits() {
                        left
                    } else {
                        1.0
                    })
                },
                lo,
                hi,
                Grow::No,
                0.0,
            )
            .unwrap();
            assert_eq!(answer.to_bits(), expected.to_bits());
            assert_eq!(calls.get(), 3);
        }
    }

    #[test]
    fn mutants_subnormal_midpoint_rounds_to_lower_end() {
        use core::cell::Cell;
        let lo = f64::from_bits(2);
        let hi = f64::from_bits(3);
        for (left, expected) in [(-1.0, lo), (-2.0, hi)] {
            let calls = Cell::new(0);
            let answer = solve_monotone(
                |x: f64| {
                    calls.set(calls.get() + 1);
                    Ok(if x.to_bits() == lo.to_bits() {
                        left
                    } else {
                        1.0
                    })
                },
                lo,
                hi,
                Grow::No,
                0.0,
            )
            .unwrap();
            assert_eq!(answer.to_bits(), expected.to_bits());
            assert_eq!(calls.get(), 2);
        }
    }

    #[test]
    fn mutants_negative_brackets_use_width_not_endpoint_sum() {
        let answer = solve_monotone(|x: f64| Ok(x * x), -4.0, 0.0, Grow::No, 1.0).unwrap();
        assert!(Float::abs(answer + 1.0) <= 2.0 * f64::EPSILON);
        assert!(matches!(
            solve_monotone(
                |x: f64| Ok(if x < 0.0 { -1.0 } else { f64::MAX }),
                -f64::MAX,
                0.0,
                Grow::No,
                0.0,
            ),
            Err(Error::NoConvergence { .. })
        ));
    }

    #[test]
    fn mutants_secant_rounded_to_upper_end_uses_midpoint() {
        use core::cell::Cell;
        let trials = [0.0_f64, 4.0, 2.0, 3.0];
        let calls = Cell::new(0);
        let answer = solve_monotone(
            |x: f64| {
                let i = calls.get();
                calls.set(i + 1);
                if i == trials.len() {
                    return Err(Error::NoValue {
                        reason: "trace complete",
                    });
                }
                assert_eq!(x.to_bits(), trials[i].to_bits());
                Ok(if x < 4.0 { -1.0 } else { f64::MIN_POSITIVE })
            },
            0.0,
            4.0,
            Grow::No,
            0.0,
        );
        assert_eq!(
            answer,
            Err(Error::NoValue {
                reason: "trace complete"
            })
        );
        assert_eq!(calls.get(), trials.len() + 1);
    }
}

#[cfg(test)]
mod tests_mutants_9 {
    use super::{Grow, solve_monotone};
    use core::cell::Cell;

    /// A bracket whose width is exactly `2 * eps * max(|lo|, |hi|)` is already tight: no function
    /// evaluation is made after the two end values, and the end nearer the target is returned.
    #[test]
    fn tight_bracket_stops_before_any_step() {
        let e = f64::EPSILON;
        let (lo, hi) = (2.0 - 4.0 * e, 2.0);
        assert_eq!(2.0 * e * hi, hi - lo);
        let calls = Cell::new(0_u32);
        let f = |x: f64| {
            calls.set(calls.get() + 1);
            Ok(x)
        };
        let x = solve_monotone(f, lo, hi, Grow::No, 2.0 - 2.0 * e).unwrap();
        assert_eq!(x, lo);
        assert_eq!(calls.get(), 2);
    }

    /// After a step the bracket may be exactly as wide as the limit: the solver stops there.
    #[test]
    fn bracket_tight_after_a_step_returns_without_more_calls() {
        let e = f64::EPSILON;
        let (lo, hi) = (2.0 - 8.0 * e, 2.0);
        let calls = Cell::new(0_u32);
        let f = |x: f64| {
            calls.set(calls.get() + 1);
            Ok((x - 2.0) + 3.5 * e)
        };
        let x = solve_monotone(f, lo, hi, Grow::No, 0.0).unwrap();
        assert_eq!(x, 2.0 - 4.0 * e);
        assert_eq!(calls.get(), 3);
    }
}
