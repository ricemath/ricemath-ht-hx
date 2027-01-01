//! The effectiveness of a shell-and-tube exchanger with `N` equal shells in counterflow
//! series, each with 1 shell pass and 2, 4, ... tube passes, and the NTU from the
//! effectiveness.
//!
//! Row `SHELL-AND-TUBE-EFFECTIVENESS`. Spec: `spec/shell_tube.yaml`.
//! Replay and property tests: `tests/shell_tube.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn shell_tube_effectiveness<T: Float>(ntu: T, cr: T, shell_passes: u32) -> Result<T, Error>
//! pub fn shell_tube_ntu<T: Float>(effectiveness: T, cr: T, shell_passes: u32) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `variant`: the shell pass count, 1, 2 or 4).
//!
//! `ntu` is the NTU of the whole exchanger (`UA / Cmin`); each shell has `NTU / N`. The
//! one-shell formula is the 1-2 exchanger relation; it is the same for 4, 6, ... tube passes
//! (the usual model: PLAN.md design point C7).
//!
//! Inputs, in the order of the arguments: `ntu` (`crate::error::check_ntu`) or
//! `effectiveness` (`crate::error::check_effectiveness`), then `cr`
//! (`crate::error::check_capacity_ratio`), then `shell_passes`
//! (`crate::error::check_shell_passes`).
//!
//! Method of `shell_tube_effectiveness` (keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`), `n = T::from_f64(N)`:
//!
//! ```text
//! ntu == 0: 0.   cr == 0: -exp_m1(-ntu).
//! n1 = ntu / n;  s = sqrt(1 + cr * cr);  e = exp_m1(-(n1 * s))
//! e1 = (-2 * e) / (s * (2 + e) - (1 + cr) * e)         // one shell: 2 / (1 + Cr + s coth(n1 s / 2))
//! N == 1: e1.
//! d = 1 - cr;  w = e1 / (1 - e1)
//! d == 0: (n * w) / (n * w + 1)                        // Cr = 1: N e1 / (1 + (N - 1) e1)
//! else:   g = exp_m1(n * ln_1p(w * d));  1 / (1 + d / g)
//! ```
//!
//! The last line is the textbook `(rho^N - 1) / (rho^N - Cr)`, `rho = (1 - e1 Cr) / (1 - e1)`,
//! with `rho = 1 + w d`: no 0/0 at `Cr` near 1, and `g` may overflow to infinity (the result
//! is then 1).
//!
//! Method of `shell_tube_ntu`, `v = effectiveness`:
//!
//! ```text
//! v == 0: 0.   v == 1: NoValue (crate::error::above_largest()).   cr == 0: -ln_1p(-v).
//! d = 1 - cr
//! N == 1: e1 = v;   d == 0: e1 = v / (n - (n - 1) * v);
//! else:   h = exp_m1(ln_1p(v * d / (1 - v)) / n);  e1 = h / (h + d)
//! s = sqrt(1 + cr * cr);  q = (2 / e1 - (1 + cr)) / s
//! q <= 1: NoValue (crate::error::above_largest())
//! NTU = n * (ln_1p(2 / (q - 1)) / s)
//! ```
//!
//! Each result goes through `crate::error::value`.

use crate::error::{
    Error, above_largest, check_capacity_ratio, check_effectiveness, check_ntu, check_shell_passes,
    value,
};
use crate::float::Float;

/// The effectiveness of `shell_passes` equal shells in counterflow series.
///
/// Each shell has one shell pass and an even number of tube passes. With
/// `s = sqrt(1 + cr^2)`, its effectiveness is
/// `e1 = 2 / (1 + cr + s coth(ntu s / (2 N)))`. The combined effectiveness is
/// `(rho^N - 1) / (rho^N - cr)`, where `rho = (1 - e1 cr) / (1 - e1)`;
/// at `cr = 1` it is `N e1 / (1 + (N - 1) e1)`. The stable evaluation is in the module doc.
///
/// # Usage
///
/// Use for equal shells, each with one shell pass and an even number of tube passes;
/// use [`shell_tube_ntu`] to recover NTU, or [`crate::rate`] for duty and outlets.
/// Dimensionless `ntu = UA / Cmin` must be finite and nonnegative and applies to
/// the whole exchanger, not one shell. Use consistent units for `UA` and `Cmin`.
/// Dimensionless `cr = Cmin / Cmax` must be finite and in `[0, 1]`.
/// `shell_passes` must be at least one: it counts shells in series, not tube passes.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `ntu`, nonfinite `cr` or `cr`
/// outside `[0, 1]`, or `shell_passes = 0`, checked in that order.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_tube_effectiveness;
/// # fn main() -> Result<(), ricemath_ht_hx::Error> {
/// let eps = shell_tube_effectiveness(2.0_f64, 0.5, 2)?;
/// assert!(eps > 0.0 && eps < 1.0);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_tube_ntu`]: invert the combined effectiveness to total NTU.
/// - [`crate::effectiveness`]: select an arrangement at runtime.
/// - [`crate::shell_tube_correction_factor`]: find the LMTD correction from P and R.
///
/// # References
///
/// - Method: `docs/methods/shell_tube.md#shell_tube_effectiveness`.
/// - Kind: published.
/// - Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn shell_tube_effectiveness<T: Float>(ntu: T, cr: T, shell_passes: u32) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    check_shell_passes(shell_passes)?;
    if ntu == T::ZERO {
        return value(T::ZERO);
    }
    if cr == T::ZERO {
        return value(-(-ntu).exp_m1());
    }
    let n = T::from_f64(f64::from(shell_passes));
    let n1 = ntu / n;
    let s = (T::ONE + cr * cr).sqrt();
    let e = (-(n1 * s)).exp_m1();
    let e1 = (-T::TWO * e) / (s * (T::TWO + e) - (T::ONE + cr) * e);
    if shell_passes == 1 {
        return value(e1);
    }
    let d = T::ONE - cr;
    let w = e1 / (T::ONE - e1);
    if d == T::ZERO {
        return value((n * w) / (n * w + T::ONE));
    }
    let g = (n * (w * d).ln_1p()).exp_m1();
    value(T::ONE / (T::ONE + d / g))
}

/// The total NTU of `shell_passes` equal shells from their combined effectiveness.
///
/// This inverts [`shell_tube_effectiveness`]. With `v = effectiveness`, `d = 1 - cr`,
/// recover one-shell effectiveness as `e1 = h / (h + d)`, where
/// `h = exp_m1(ln_1p(v d / (1 - v)) / N)`. At `cr = 1`, use
/// `e1 = v / (N - (N - 1) v)` instead. For `q = (2 / e1 - (1 + cr)) / sqrt(1 + cr^2)`,
/// the total NTU is `N ln_1p(2 / (q - 1)) / sqrt(1 + cr^2)`.
/// At `cr = 0`, it is `-ln_1p(-v)`.
///
/// # Usage
///
/// Use to size equal shells in counterflow series, each with one shell pass and
/// an even number of tube passes; use [`shell_tube_effectiveness`] when NTU is known.
/// Dimensionless `effectiveness` and `cr = Cmin / Cmax` must be finite in `[0, 1]`;
/// effectiveness must also be below the arrangement limit, not merely below one.
/// `shell_passes >= 1` counts shells in series, not tube passes. The dimensionless
/// result is total `UA / Cmin`, not NTU per shell; use consistent units for UA and Cmin.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `effectiveness` or `cr`, either outside
/// `[0, 1]`, or `shell_passes = 0`, checked in argument order.
/// [`Error::NoValue`] at or above the arrangement's largest effectiveness,
/// including effectiveness one, or if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::{shell_tube_ntu, shell_tube_effectiveness};
/// # fn main() -> Result<(), ricemath_ht_hx::Error> {
/// let ntu = shell_tube_ntu(0.5_f64, 0.5, 2)?;
/// assert!(ntu > 0.0);
/// let eps = shell_tube_effectiveness(ntu, 0.5, 2)?;
/// assert!((eps - 0.5).abs() <= 16.0 * f64::EPSILON * 0.5);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_tube_effectiveness`]: compute combined effectiveness from total NTU.
/// - [`crate::counterflow_ntu`]: invert the ideal counterflow relation instead.
/// - [`crate::rate`]: compute duty and outlets from UA and capacity rates.
///
/// # References
///
/// - Method: `docs/methods/shell_tube.md#shell_tube_ntu`.
/// - Kind: published.
/// - Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn shell_tube_ntu<T: Float>(effectiveness: T, cr: T, shell_passes: u32) -> Result<T, Error> {
    check_effectiveness(effectiveness)?;
    check_capacity_ratio(cr)?;
    check_shell_passes(shell_passes)?;
    let v = effectiveness;
    if v == T::ZERO {
        return value(T::ZERO);
    }
    if v == T::ONE {
        return Err(above_largest());
    }
    if cr == T::ZERO {
        return value(-(-v).ln_1p());
    }
    // `q <= 1` below is this same supremum on the recovered one-shell effectiveness.
    // That recovery can sit one ulp under the limit when `v` is the rounded supremum
    // (f32, N = 4, Cr = 0.9), so test the forward limit first.
    if v >= largest_effectiveness(cr, shell_passes) {
        return Err(above_largest());
    }
    let n = T::from_f64(f64::from(shell_passes));
    let d = T::ONE - cr;
    let e1 = if shell_passes == 1 {
        v
    } else if d == T::ZERO {
        v / (n - (n - T::ONE) * v)
    } else {
        let h = ((v * d / (T::ONE - v)).ln_1p() / n).exp_m1();
        h / (h + d)
    };
    let s = (T::ONE + cr * cr).sqrt();
    let q = (T::TWO / e1 - (T::ONE + cr)) / s;
    if q <= T::ONE {
        return Err(above_largest());
    }
    value(n * ((T::TWO / (q - T::ONE)).ln_1p() / s))
}

/// Supremum of the effectiveness as NTU grows: one shell at `coth -> 1`, then the
/// forward N-shell combination. Not attained at a finite NTU.
pub(crate) fn largest_effectiveness<T: Float>(cr: T, shell_passes: u32) -> T {
    let n = T::from_f64(f64::from(shell_passes));
    let s = (T::ONE + cr * cr).sqrt();
    let e1 = T::TWO / (T::ONE + cr + s);
    if shell_passes == 1 {
        return e1;
    }
    let d = T::ONE - cr;
    let w = e1 / (T::ONE - e1);
    if d == T::ZERO {
        return (n * w) / (n * w + T::ONE);
    }
    let g = (n * (w * d).ln_1p()).exp_m1();
    T::ONE / (T::ONE + d / g)
}

/// Combine equal units into counterflow series effectiveness.
/// # Usage
/// Give dimensionless effectiveness and `cr` in `[0, 1]`, and `units >= 1`.
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or out-of-range `unit_effectiveness` or `cr`,
/// or zero `units`, checked in argument order. Zero and one are accepted as limiting values.
/// # Examples
/// ```
/// use ricemath_ht_hx::shell_tube::series_counterflow_effectiveness;
/// assert_eq!(series_counterflow_effectiveness(0.25_f64, 0.5, 1), Ok(0.25));
/// ```
/// # See also
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
///
/// [`series_counterflow_unit_effectiveness`].
///
/// # References
///
/// - Method: `docs/methods/shell_tube.md#series_counterflow_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn series_counterflow_effectiveness<T: Float>(
    unit_effectiveness: T,
    cr: T,
    units: u32,
) -> Result<T, Error> {
    check_series("unit_effectiveness", unit_effectiveness, cr, units)?;
    if units == 1 || unit_effectiveness == T::ZERO || unit_effectiveness == T::ONE {
        return value(unit_effectiveness);
    }
    let n = T::from_f64(f64::from(units));
    let d = T::ONE - cr;
    let w = unit_effectiveness / (T::ONE - unit_effectiveness);
    if d == T::ZERO {
        return value((n * w) / (n * w + T::ONE));
    }
    let g = (n * (w * d).ln_1p()).exp_m1();
    value(T::ONE / (T::ONE + d / g))
}

/// Recover unit effectiveness from counterflow series effectiveness.
/// # Usage
/// Give dimensionless effectiveness and `cr` in `[0, 1]`, and `units >= 1`.
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or out-of-range effectiveness or `cr`,
/// or zero `units`, checked in argument order. Zero and one are accepted as limiting values.
/// # Examples
/// ```
/// use ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness;
/// assert_eq!(series_counterflow_unit_effectiveness(0.25_f64, 0.5, 1), Ok(0.25));
/// ```
/// # See also
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
///
/// [`series_counterflow_effectiveness`].
///
/// # References
///
/// - Method: `docs/methods/shell_tube.md#series_counterflow_unit_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn series_counterflow_unit_effectiveness<T: Float>(
    effectiveness: T,
    cr: T,
    units: u32,
) -> Result<T, Error> {
    check_series("effectiveness", effectiveness, cr, units)?;
    if units == 1 || effectiveness == T::ZERO || effectiveness == T::ONE {
        return value(effectiveness);
    }
    let n = T::from_f64(f64::from(units));
    let d = T::ONE - cr;
    if d == T::ZERO {
        return value(effectiveness / (n - (n - T::ONE) * effectiveness));
    }
    let h = ((effectiveness * d / (T::ONE - effectiveness)).ln_1p() / n).exp_m1();
    value(h / (h + d))
}

/// Combine equal units into parallel-flow series effectiveness.
/// # Usage
/// Give dimensionless effectiveness and `cr` in `[0, 1]`, and `units >= 1`.
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or out-of-range `unit_effectiveness` or `cr`,
/// or zero `units`, checked in argument order. [`Error::NoValue`] at or above `1 / (1 + cr)`.
/// # Examples
/// ```
/// use ricemath_ht_hx::shell_tube::series_parallel_effectiveness;
/// assert_eq!(series_parallel_effectiveness(0.25_f64, 0.5, 1), Ok(0.25));
/// ```
/// # See also
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
///
/// [`series_parallel_unit_effectiveness`].
///
/// # References
///
/// - Method: `docs/methods/shell_tube.md#series_parallel_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn series_parallel_effectiveness<T: Float>(
    unit_effectiveness: T,
    cr: T,
    units: u32,
) -> Result<T, Error> {
    check_series("unit_effectiveness", unit_effectiveness, cr, units)?;
    let s = T::ONE + cr;
    if unit_effectiveness >= T::ONE / s {
        return Err(above_largest());
    }
    if units == 1 || unit_effectiveness == T::ZERO {
        return value(unit_effectiveness);
    }
    let n = T::from_f64(f64::from(units));
    value(-((-unit_effectiveness * s).ln_1p() * n).exp_m1() / s)
}

/// Recover unit effectiveness from parallel-flow series effectiveness.
/// # Usage
/// Give dimensionless effectiveness and `cr` in `[0, 1]`, and `units >= 1`.
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite or out-of-range effectiveness or `cr`,
/// or zero `units`, checked in argument order. [`Error::NoValue`] at or above `1 / (1 + cr)`.
/// # Examples
/// ```
/// use ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness;
/// assert_eq!(series_parallel_unit_effectiveness(0.25_f64, 0.5, 1), Ok(0.25));
/// ```
/// # See also
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
///
/// [`series_parallel_effectiveness`].
///
/// # References
///
/// - Method: `docs/methods/shell_tube.md#series_parallel_unit_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn series_parallel_unit_effectiveness<T: Float>(
    effectiveness: T,
    cr: T,
    units: u32,
) -> Result<T, Error> {
    check_series("effectiveness", effectiveness, cr, units)?;
    let s = T::ONE + cr;
    if effectiveness >= T::ONE / s {
        return Err(above_largest());
    }
    if units == 1 || effectiveness == T::ZERO {
        return value(effectiveness);
    }
    let n = T::from_f64(f64::from(units));
    value(-((-effectiveness * s).ln_1p() / n).exp_m1() / s)
}

fn check_series<T: Float>(
    name: &'static str,
    effectiveness: T,
    cr: T,
    units: u32,
) -> Result<(), Error> {
    if check_effectiveness(effectiveness).is_err() {
        return Err(Error::InvalidInput {
            name,
            reason: "must be finite, at least 0 and at most 1",
        });
    }
    check_capacity_ratio(cr)?;
    if units == 0 {
        return Err(Error::InvalidInput {
            name: "units",
            reason: "must be at least 1",
        });
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/shell_tube.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::largest_effectiveness;

    /// At `cr = 1` one shell tends to `2 / (2 + sqrt2)`, whose `e1 / (1 - e1)` is `sqrt2`, so
    /// N shells tend to `N sqrt2 / (N sqrt2 + 1)` (exact mathematics, not the code path).
    #[test]
    fn supremum_at_cr_one_is_n_sqrt2_over_n_sqrt2_plus_one() {
        let root2 = libm::sqrt(2.0_f64);
        for n in 2_u32..=8 {
            let nr = f64::from(n) * root2;
            let exact = nr / (nr + 1.0);
            let got = largest_effectiveness(1.0_f64, n);
            let diff = if got > exact {
                got - exact
            } else {
                exact - got
            };
            assert!(diff <= 8.0 * f64::EPSILON, "n {n}: {got} vs {exact}");
        }
    }
}
