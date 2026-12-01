//! The log mean temperature difference (LMTD), and the LMTD of counterflow and parallel-flow
//! exchangers from their four end temperatures.
//!
//! Row `LMTD` implements these functions, validated by `tests/lmtd.rs` and specified in
//! `spec/lmtd.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn log_mean_temperature_difference<T: Float>(dt_a: T, dt_b: T) -> Result<T, Error>
//! pub fn counterflow_lmtd<T: Float>(t_hot_in: T, t_hot_out: T, t_cold_in: T, t_cold_out: T) -> Result<T, Error>
//! pub fn parallel_flow_lmtd<T: Float>(t_hot_in: T, t_hot_out: T, t_cold_in: T, t_cold_out: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs: `log_mean_temperature_difference`: `dt_a`, then `dt_b`, each finite and greater
//! than 0 (`crate::error::check_positive`). The two exchanger functions: each temperature
//! finite (`crate::error::check_finite`, names `"t_hot_in"`, `"t_hot_out"`, `"t_cold_in"`,
//! `"t_cold_out"`, in this order); then the end differences
//!
//! ```text
//! counterflow:   a = t_hot_in - t_cold_out,  b = t_hot_out - t_cold_in
//! parallel flow: a = t_hot_in - t_cold_in,   b = t_hot_out - t_cold_out
//! ```
//!
//! must be finite and greater than 0, else `Error::NoValue` (a temperature cross, or an
//! overflow of the difference). Then the log mean of `a` and `b` (the private form below).
//!
//! Method of the log mean (design point C7 of `PLAN.md`; keep the operation order: the
//! tolerance factors of the fixture rows were measured for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! lo = min(a, b), hi = max(a, b);  hi == lo: hi
//! r = hi / lo
//! r <= 2:       (hi - lo) / ln_1p((hi - lo) / lo)
//! r finite:     (hi - lo) / ln(r)
//! else:         (hi - lo) / (ln(hi) - ln(lo))
//! ```
//!
//! The textbook form `(a - b) / ln(a / b)` is 0/0 when `a` is near `b`: the `ln_1p` form is
//! exact there (`hi - lo` is exact when `r <= 2`). Each result goes through
//! `crate::error::value`.

use crate::error::{check_finite, check_positive, value};
use crate::{Error, Float};

fn log_mean<T: Float>(a: T, b: T) -> T {
    let lo = a.min(b);
    let hi = a.max(b);
    if hi == lo {
        return hi;
    }
    let r = hi / lo;
    if r <= T::TWO {
        (hi - lo) / ((hi - lo) / lo).ln_1p()
    } else if r.is_finite() {
        (hi - lo) / r.ln()
    } else {
        (hi - lo) / (hi.ln() - lo.ln())
    }
}

/// The log mean of two positive end temperature differences.
///
/// Returns `(dt_a - dt_b) / ln(dt_a / dt_b)`, or `dt_a` for equal ends.
/// Near equal ends use `ln_1p` to avoid cancellation. Both arguments must be
/// finite and greater than zero, checked in argument order.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first invalid argument, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::lmtd::log_mean_temperature_difference;
/// assert_eq!(log_mean_temperature_difference(7.0_f64, 7.0), Ok(7.0));
/// ```
pub fn log_mean_temperature_difference<T: Float>(dt_a: T, dt_b: T) -> Result<T, Error> {
    check_positive("dt_a", dt_a)?;
    check_positive("dt_b", dt_b)?;
    value(log_mean(dt_a, dt_b))
}

/// The LMTD of a counterflow exchanger from its four end temperatures.
///
/// Uses `a = t_hot_in - t_cold_out`, `b = t_hot_out - t_cold_in`, and
/// `(a - b) / ln(a / b)`, with the limit `a` for equal differences.
/// All temperatures must be finite and in the same unit, checked in argument
/// order. Both end differences must be finite and greater than zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first nonfinite temperature.
/// Returns [`Error::NoValue`] for a nonpositive or nonfinite end difference
/// (a temperature cross or difference overflow), or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::lmtd::counterflow_lmtd;
/// // Both end differences are exactly 60.
/// assert_eq!(counterflow_lmtd(100.0_f64, 80.0, 20.0, 40.0), Ok(60.0));
/// ```
pub fn counterflow_lmtd<T: Float>(
    t_hot_in: T,
    t_hot_out: T,
    t_cold_in: T,
    t_cold_out: T,
) -> Result<T, Error> {
    check_finite("t_hot_in", t_hot_in)?;
    check_finite("t_hot_out", t_hot_out)?;
    check_finite("t_cold_in", t_cold_in)?;
    check_finite("t_cold_out", t_cold_out)?;
    let a = t_hot_in - t_cold_out;
    let b = t_hot_out - t_cold_in;
    if !a.is_finite() || a <= T::ZERO || !b.is_finite() || b <= T::ZERO {
        return Err(Error::NoValue {
            reason: "end temperature differences must be finite and greater than zero",
        });
    }
    value(log_mean(a, b))
}

/// The LMTD of a parallel-flow exchanger from its four end temperatures.
///
/// Uses `a = t_hot_in - t_cold_in`, `b = t_hot_out - t_cold_out`, and
/// `(a - b) / ln(a / b)`, with the limit `a` for equal differences.
/// All temperatures must be finite and in the same unit, checked in argument
/// order. Both end differences must be finite and greater than zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first nonfinite temperature.
/// Returns [`Error::NoValue`] for a nonpositive or nonfinite end difference
/// (a temperature cross or difference overflow), or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::lmtd::parallel_flow_lmtd;
/// // Both end differences are exactly 80.
/// assert_eq!(parallel_flow_lmtd(100.0_f64, 100.0, 20.0, 20.0), Ok(80.0));
/// ```
pub fn parallel_flow_lmtd<T: Float>(
    t_hot_in: T,
    t_hot_out: T,
    t_cold_in: T,
    t_cold_out: T,
) -> Result<T, Error> {
    check_finite("t_hot_in", t_hot_in)?;
    check_finite("t_hot_out", t_hot_out)?;
    check_finite("t_cold_in", t_cold_in)?;
    check_finite("t_cold_out", t_cold_out)?;
    let a = t_hot_in - t_cold_in;
    let b = t_hot_out - t_cold_out;
    if !a.is_finite() || a <= T::ZERO || !b.is_finite() || b <= T::ZERO {
        return Err(Error::NoValue {
            reason: "end temperature differences must be finite and greater than zero",
        });
    }
    value(log_mean(a, b))
}
