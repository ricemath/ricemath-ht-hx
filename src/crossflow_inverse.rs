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
/// # Errors
///
/// [`Error::InvalidInput`] names `"effectiveness"` or `"cr"` for an input outside its
/// domain. [`Error::NoValue`] means effectiveness is unattainable within the forward
/// limit (or is 1 at `cr = 0`), or the result is not finite. [`Error::NoConvergence`]
/// means the forward series or the bracketing solver reached its step limit.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::crossflow_inverse::crossflow_unmixed_ntu;
/// assert_eq!(crossflow_unmixed_ntu(0.0_f64, 0.5), Ok(0.0));
/// ```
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
