//! The NTU of a counterflow or parallel-flow exchanger, and at `Cr = 0`, from the
//! effectiveness.
//!
//! Status: planned. Row `FLOW-NTU-INVERSE` writes this module and its test file
//! `tests/flow_inverse.rs`, and sets `status: implemented` in `spec/flow_inverse.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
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
