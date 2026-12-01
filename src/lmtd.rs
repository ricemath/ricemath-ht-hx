//! The log mean temperature difference (LMTD), and the LMTD of counterflow and parallel-flow
//! exchangers from their four end temperatures.
//!
//! Status: planned. Row `LMTD` writes this module and its test file `tests/lmtd.rs`, and sets
//! `status: implemented` in `spec/lmtd.yaml`. Nothing else is in this file yet.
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
