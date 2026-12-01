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
/// # Usage
///
/// Use when the two end temperature differences are known; use
/// [`crate::counterflow_lmtd`] or [`crate::parallel_flow_lmtd`] for four temperatures.
/// `dt_a` and `dt_b` must be finite and strictly positive, in the same temperature
/// interval unit (for example K); the result has that interval unit.
/// Supply differences, not absolute temperatures. Equal differences are valid;
/// a zero or negative difference is outside this function's domain.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first invalid argument, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::log_mean_temperature_difference;
///
/// // End differences in kelvins.
/// assert_eq!(log_mean_temperature_difference(60.0_f64, 60.0).unwrap(), 60.0);
/// ```
///
/// # See also
///
/// - [`counterflow_lmtd`](crate::counterflow_lmtd): opposite-direction end pairing.
/// - [`parallel_flow_lmtd`](crate::parallel_flow_lmtd): same-direction end pairing.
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
/// # Usage
///
/// Use for streams flowing in opposite directions; use
/// [`crate::parallel_flow_lmtd`] for streams flowing in the same direction.
/// `t_hot_in`, `t_hot_out`, `t_cold_in`, and `t_cold_out` must all be finite
/// and use one temperature scale (for example degrees Celsius).
/// `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must be finite and positive;
/// the result is a temperature interval in that scale (K for Celsius inputs).
/// Do not pair the two inlet temperatures as an end difference for counterflow.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first nonfinite temperature.
/// Returns [`Error::NoValue`] for a nonpositive or nonfinite end difference
/// (a temperature cross or difference overflow), or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::counterflow_lmtd;
///
/// // Temperatures in degrees Celsius; LMTD in kelvins.
/// assert_eq!(counterflow_lmtd(100.0_f64, 80.0, 20.0, 40.0).unwrap(), 60.0);
/// ```
///
/// # See also
///
/// - [`parallel_flow_lmtd`](crate::parallel_flow_lmtd): same-direction flow.
/// - [`log_mean_temperature_difference`](crate::log_mean_temperature_difference): two differences directly.
/// - [`shell_tube_correction_factor`](crate::shell_tube_correction_factor): shell-and-tube correction.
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
/// # Usage
///
/// Use for streams flowing in the same direction; use
/// [`crate::counterflow_lmtd`] for streams flowing in opposite directions.
/// `t_hot_in`, `t_hot_out`, `t_cold_in`, and `t_cold_out` must all be finite
/// and use one temperature scale (for example degrees Celsius).
/// `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must be finite and positive;
/// the result is a temperature interval in that scale (K for Celsius inputs).
/// Do not accept a zero outlet difference or a temperature cross.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first nonfinite temperature.
/// Returns [`Error::NoValue`] for a nonpositive or nonfinite end difference
/// (a temperature cross or difference overflow), or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::parallel_flow_lmtd;
///
/// // Temperatures in degrees Celsius; LMTD in kelvins.
/// let lmtd = parallel_flow_lmtd(100.0_f64, 80.0, 20.0, 40.0).unwrap();
/// let expected = (80.0 - 40.0) / 2.0_f64.ln();
/// assert!((lmtd - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - [`counterflow_lmtd`](crate::counterflow_lmtd): opposite-direction flow.
/// - [`log_mean_temperature_difference`](crate::log_mean_temperature_difference): two differences directly.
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
