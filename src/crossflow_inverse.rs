//! The NTU of a crossflow exchanger with both fluids unmixed, from the effectiveness.
//!
//! Row `CROSSFLOW-UNMIXED-INVERSE`. Spec: `spec/crossflow_inverse.yaml`.
//! Tests: `tests/crossflow_inverse.rs`.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn crossflow_unmixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the function of the same
//! name.
//!
//! Inputs, in this order: `effectiveness` (`crate::error::check_effectiveness`), then `cr`
//! (`crate::error::check_capacity_ratio`).
//!
//! Method (design points C6 and C9 of `PLAN.md`), `v = effectiveness`,
//! `f(n) = crate::crossflow_unmixed::crossflow_unmixed_effectiveness(n.min(1e6), cr)`:
//!
//! ```text
//! v == 0: 0.
//! cr == 0: v == 1: NoValue (crate::error::above_largest());  else -ln_1p(-v)
//! v >= f(1e6): NoValue (crate::error::above_largest())
//! NTU = crate::solve::solve_monotone(f, 0, 1, Grow::Up, v)
//! ```
//!
//! The effectiveness rises with NTU to 1 for every `Cr`; the limit `1e6` is the input limit
//! of the forward function. The result goes through `crate::error::value`.

use crate::crossflow_unmixed::crossflow_unmixed_effectiveness;
use crate::error::{Error, above_largest, check_capacity_ratio, check_effectiveness, value};
use crate::float::Float;
use crate::solve::{Grow, solve_monotone};

/// The number of transfer units of a crossflow exchanger with both fluids unmixed.
///
/// Solves `crossflow_unmixed_effectiveness(NTU, cr) = effectiveness` by bracketing.
/// At `cr = 0`, the result is `-ln_1p(-effectiveness)`. Both inputs must be finite
/// and in `[0, 1]`, and are checked in argument order. Zero effectiveness gives zero
/// NTU. For positive `cr`, effectiveness must be below the forward value at NTU `1e6`.
///
/// # Usage
///
/// Use to size crossflow with both streams unmixed from a target effectiveness;
/// use [`crate::crossflow_unmixed_effectiveness`] when NTU is already known.
/// `effectiveness = Q / (Cmin (Th,in - Tc,in))` and `cr = Cmin / Cmax` are
/// dimensionless, finite, and in `[0, 1]`; the returned `NTU = UA / Cmin` has no unit.
/// Effectiveness 1 has no finite NTU. For positive `cr`, stay below the forward
/// value at NTU `1e6`; prefer `f64` when resolving targets close to that limit.
/// Choose the mixed-stream functions instead if either stream mixes transversely.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"effectiveness"` or `"cr"` for an input outside its
/// domain. [`Error::NoValue`] means effectiveness is unattainable within the forward
/// limit (or is 1 at `cr = 0`), or the result is not finite. [`Error::NoConvergence`]
/// means the bracketing solver reached its step limit.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_unmixed_ntu;
///
/// let e = ricemath_ht_hx::crossflow_unmixed_effectiveness(2.0_f64, 0.5).unwrap();
/// let ntu = crossflow_unmixed_ntu(e, 0.5).unwrap();
/// assert!((ntu - 2.0).abs() <= 256.0 * f64::EPSILON * 2.0);
/// ```
///
/// # See also
///
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
/// - [`crate::crossflow_unmixed_effectiveness`]: forward relation.
/// - [`crate::crossflow_cmax_mixed_ntu`]: larger-capacity stream mixed.
/// - [`crate::crossflow_cmin_mixed_ntu`]: smaller-capacity stream mixed.
///
/// # References
///
/// - Method: `docs/methods/crossflow_inverse.md#crossflow_unmixed_ntu`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_unmixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error> {
    check_effectiveness(effectiveness)?;
    check_capacity_ratio(cr)?;
    if effectiveness == T::ZERO {
        return value(T::ZERO);
    }
    // The forward series can round above 1 at the input limit.
    if effectiveness == T::ONE {
        return Err(above_largest());
    }
    if cr == T::ZERO {
        return value(-(-effectiveness).ln_1p());
    }
    let limit = T::from_f64(1e6);
    let f = |n: T| crossflow_unmixed_effectiveness(n.min(limit), cr);
    if effectiveness >= f(limit)? {
        return Err(above_largest());
    }
    value(solve_monotone(f, T::ZERO, T::ONE, Grow::Up, effectiveness)?)
}

#[rustfmt::skip]
#[path = "generated/crossflow_inverse.rs"]
mod forms;
pub use forms::*;
