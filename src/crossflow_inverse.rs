//! The NTU of a crossflow exchanger with both fluids unmixed, from the effectiveness.
//!
//! Status: planned. Row `CROSSFLOW-UNMIXED-INVERSE` writes this module and its test file
//! `tests/crossflow_inverse.rs`, and sets `status: implemented` in
//! `spec/crossflow_inverse.yaml`. Nothing else is in this file yet.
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
