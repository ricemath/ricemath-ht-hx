//! The NTU of a counterflow or parallel-flow exchanger, and at `Cr = 0`, from the
//! effectiveness.
//!
//! Row `FLOW-NTU-INVERSE`. Spec: `spec/flow_inverse.yaml`. Tests: `tests/flow_inverse.rs`.
//!
//! Public functions (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn counterflow_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
//! pub fn parallel_flow_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
//! pub fn phase_change_ntu<T: Float>(effectiveness: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs, in this order: `effectiveness` (`crate::error::check_effectiveness`), then `cr`
//! (`crate::error::check_capacity_ratio`). `effectiveness == 0` gives 0. An effectiveness
//! at or above the largest value of the arrangement is `crate::error::above_largest()`
//! (`Error::NoValue`): 1 for counterflow and `Cr = 0`, `1 / (1 + Cr)` for parallel flow.
//!
//! Method (design points C7 and C9 of `PLAN.md`; closed forms, no solver), `e = effectiveness`:
//!
//! ```text
//! counterflow:   e == 1: NoValue.  w = e / (1 - e);  d = 1 - cr;
//!                d == 0: NTU = w;  else NTU = ln_1p(w * d) / d
//! parallel flow: s = 1 + cr;  u = e * s;  u >= 1: NoValue;  NTU = -ln_1p(-u) / s
//! Cr = 0:        e == 1: NoValue;  NTU = -ln_1p(-e)
//! ```
//!
//! The counterflow form is the textbook `ln((1 - e Cr) / (1 - e)) / (1 - Cr)` written as
//! `ln_1p` of `(1 - e Cr) / (1 - e) - 1 = w d`: it has no 0/0 at `Cr` near 1 (the textbook
//! form fails the fixture rows of `cr = 1 - 2^-20`). Each result goes through
//! `crate::error::value`.

use crate::error::{Error, above_largest, check_capacity_ratio, check_effectiveness, value};
use crate::float::Float;

/// The number of transfer units of a counterflow exchanger.
///
/// With `w = effectiveness / (1 - effectiveness)` and `d = 1 - cr`, the result is
/// `ln_1p(w * d) / d`, or `w` at `cr = 1`. Both inputs must be finite and in `[0, 1]`;
/// effectiveness must be less than 1 for a finite NTU. Inputs are checked in argument order.
///
/// # Usage
///
/// Use to size a counterflow exchanger from effectiveness; use
/// [`crate::counterflow_effectiveness`] to calculate effectiveness from known NTU.
/// `effectiveness = Q / (Cmin (Th,in - Tc,in))` and `cr = Cmin / Cmax` are finite
/// in `[0, 1]`; both inputs and the returned `NTU = UA / Cmin` have no unit.
/// Effectiveness must be below 1 for finite NTU; `cr = 1` is valid.
/// Do not use the parallel-flow inverse for counterflow.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"effectiveness"` or `"cr"` for an input outside its
/// domain. [`Error::NoValue`] means effectiveness is 1 or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::counterflow_ntu;
///
/// assert_eq!(counterflow_ntu(0.75_f64, 1.0).unwrap(), 3.0);
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`crate::counterflow_effectiveness`]: forward relation.
/// - [`crate::parallel_flow_ntu`]: same-direction flow.
/// - [`crate::phase_change_ntu`]: zero capacity ratio.
///
/// # References
///
/// - Method: `docs/methods/flow_inverse.md#counterflow_ntu`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn counterflow_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error> {
    check_effectiveness(effectiveness)?;
    check_capacity_ratio(cr)?;
    if effectiveness == T::ONE {
        return Err(above_largest());
    }
    let w = effectiveness / (T::ONE - effectiveness);
    let d = T::ONE - cr;
    if d == T::ZERO {
        return value(w);
    }
    value((w * d).ln_1p() / d)
}

/// The number of transfer units of a parallel-flow exchanger.
///
/// With `s = 1 + cr`, the result is `-ln_1p(-effectiveness * s) / s`. Both inputs must
/// be finite and in `[0, 1]`; effectiveness must be less than `1 / s` for a finite NTU.
/// Inputs are checked in argument order.
///
/// # Usage
///
/// Use to size a parallel-flow exchanger from effectiveness; use
/// [`crate::parallel_flow_effectiveness`] when NTU is already known.
/// `effectiveness = Q / (Cmin (Th,in - Tc,in))` and `cr = Cmin / Cmax` are finite
/// in `[0, 1]`; both inputs and the returned `NTU = UA / Cmin` have no unit.
/// Keep effectiveness below `1 / (1 + cr)` for finite NTU, even though the input
/// check accepts values up to 1. Use consistent units in the defining ratios.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"effectiveness"` or `"cr"` for an input outside its
/// domain. [`Error::NoValue`] means effectiveness is at or above `1 / (1 + cr)`, or the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::parallel_flow_ntu;
///
/// let ntu = parallel_flow_ntu(0.5_f64, 0.5).unwrap();
/// let expected = 4.0_f64.ln() / 1.5;
/// assert!((ntu - expected).abs() <= 256.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`crate::parallel_flow_effectiveness`]: forward relation.
/// - [`crate::counterflow_ntu`]: opposite-direction flow.
///
/// # References
///
/// - Method: `docs/methods/flow_inverse.md#parallel_flow_ntu`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn parallel_flow_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error> {
    check_effectiveness(effectiveness)?;
    check_capacity_ratio(cr)?;
    let s = T::ONE + cr;
    let u = effectiveness * s;
    if u >= T::ONE {
        return Err(above_largest());
    }
    value(-(-u).ln_1p() / s)
}

/// The number of transfer units at `Cr = 0`, as in a condenser or evaporator.
///
/// The result is `-ln_1p(-effectiveness)`. Effectiveness must be finite and in `[0, 1]`,
/// and must be less than 1 for a finite NTU.
///
/// # Usage
///
/// Use to size a condenser or evaporator at `Cr = 0`; use
/// [`crate::phase_change_effectiveness`] when NTU is known, or
/// [`crate::counterflow_ntu`] for counterflow with a nonzero capacity rate ratio.
/// `effectiveness = Q / (Cmin (Th,in - Tc,in))` is dimensionless and finite in
/// `[0, 1]`; the returned `NTU = UA / Cmin` has no unit. Keep effectiveness
/// below 1 for finite NTU; zero effectiveness gives zero NTU.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"effectiveness"` for an input outside its domain.
/// [`Error::NoValue`] means effectiveness is 1 or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::phase_change_ntu;
///
/// let ntu = phase_change_ntu(0.5_f64).unwrap();
/// let expected = 2.0_f64.ln();
/// assert!((ntu - expected).abs() <= 256.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`crate::phase_change_effectiveness`]: forward relation.
/// - [`crate::counterflow_ntu`]: nonzero capacity ratio in counterflow.
///
/// # References
///
/// - Method: `docs/methods/flow_inverse.md#phase_change_ntu`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn phase_change_ntu<T: Float>(effectiveness: T) -> Result<T, Error> {
    check_effectiveness(effectiveness)?;
    if effectiveness == T::ONE {
        return Err(above_largest());
    }
    value(-(-effectiveness).ln_1p())
}

#[rustfmt::skip]
#[path = "generated/flow_inverse.rs"]
mod forms;
pub use forms::*;
