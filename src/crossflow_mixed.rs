//! The effectiveness of a crossflow exchanger with one fluid mixed (each side) or both fluids
//! mixed, and the NTU of the one-mixed cases from the effectiveness.
//!
//! Status: planned. Row `CROSSFLOW-MIXED` writes this module and its test file
//! `tests/crossflow_mixed.rs`, and sets `status: implemented` in `spec/crossflow_mixed.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn crossflow_cmax_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
//! pub fn crossflow_cmin_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
//! pub fn crossflow_both_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
//! pub fn crossflow_cmax_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
//! pub fn crossflow_cmin_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names.
//!
//! Inputs, in the order of the arguments: `ntu` (`crate::error::check_ntu`) or
//! `effectiveness` (`crate::error::check_effectiveness`), then `cr`
//! (`crate::error::check_capacity_ratio`).
//!
//! Method (design point C7 of `PLAN.md`; keep the operation order: the tolerance factors of
//! the fixture rows were measured for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! Cmax mixed:  a = -exp_m1(-ntu);  cr == 0: a;  else -exp_m1(-(cr * a)) / cr
//! Cmin mixed:  cr == 0: -exp_m1(-ntu);  b = -exp_m1(-(cr * ntu));  -exp_m1(-(b / cr))
//! both mixed:  ntu == 0: 0.  y = cr * ntu;  c = if y == 0 { 1 / ntu } else { cr / (-exp_m1(-y)) }
//!              h = if ntu < 1/8 { ((((c9 t2 - c7) t2 + c5) t2 - c3) t2 + c1) t + 1/2 }  (t = ntu, t2 = t * t)
//!                  else { 1 / (-exp_m1(-ntu)) - 1 / ntu }
//!              eps = 1 / (h + c)
//!              c1 = 1 / 12, c3 = 1 / 720, c5 = 1 / 30240, c7 = 1 / 1209600, c9 = 1 / 47900160,
//!              each computed as T::ONE / T::from_f64(<denominator>)
//! ```
//!
//! `h(t) = 1 / (1 - exp(-t)) - 1 / t` takes the cancellation out of the textbook form
//! `1 / (1 / (1 - exp(-NTU)) + Cr / (1 - exp(-Cr NTU)) - 1 / NTU)`; its series is the
//! Bernoulli series of `t / (1 - exp(-t))`. The both-mixed effectiveness is not monotonic in
//! NTU (it has a maximum): release 0.1 has no inverse for it (PLAN.md).
//!
//! The inverse functions, `v = effectiveness` (closed forms, no solver):
//!
//! ```text
//! Cmax mixed:  v == 0: 0.  a = if cr == 0 { v } else { -ln_1p(-(cr * v)) / cr };
//!              a >= 1: NoValue (crate::error::above_largest());  NTU = -ln_1p(-a)
//! Cmin mixed:  v == 0: 0.  v == 1: NoValue.  cr == 0: -ln_1p(-v);
//!              b = -(cr * ln_1p(-v));  b >= 1: NoValue;  NTU = -ln_1p(-b) / cr
//! ```
//!
//! Each result goes through `crate::error::value`.
