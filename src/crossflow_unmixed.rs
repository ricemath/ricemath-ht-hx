//! The effectiveness of a crossflow exchanger with both fluids unmixed, by its exact series.
//!
//! Status: planned. Row `CROSSFLOW-UNMIXED-SERIES` writes this module and its test file
//! `tests/crossflow_unmixed.rs`, and sets `status: implemented` in
//! `spec/crossflow_unmixed.yaml`. Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn crossflow_unmixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the function of the same
//! name.
//!
//! Inputs: `ntu` (`crate::error::check_ntu`) and at most `1e6` (else
//! `Error::InvalidInput { name: "ntu", .. }`), then `cr`
//! (`crate::error::check_capacity_ratio`).
//!
//! The relation (design point C8 of `PLAN.md`), with `x = NTU`, `y = Cr * NTU` and
//! `P(n + 1, z) = Pr[X > n]` for `X ~ Poisson(z)` (the regularized lower incomplete gamma
//! function):
//!
//! ```text
//! eps = (1 / y) * sum over n >= 0 of P(n + 1, x) * P(n + 1, y)
//! ```
//!
//! Every term is positive: no cancellation. The Poisson weights are taken relative to the
//! weight at the mode, so nothing underflows at a large NTU, and the tails are sums of small
//! weights, so `P` is exact also where it is small (a small NTU).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `EPS2 = T::EPSILON * T::EPSILON`; an integer `m` is
//! used as `T::from_f64(m as f64)`:
//!
//! ```text
//! ntu == 0: 0.   cr == 0: -exp_m1(-ntu).
//! y = cr * ntu
//! window(z) for z = x and z = y (no allocation; returns lo, hi, r_hi, total):
//!     m0 = floor(z) as an integer (z.to_f64() as u64)
//!     up:   r = 1, m = m0, total = 1;
//!           loop { r = r * z / (m + 1); m += 1; total = total + r; if r <= EPS2 { break } }
//!           hi = m, r_hi = r
//!     down: r = 1, m = m0;
//!           while m > 0 { r = r * m / z; m -= 1; total = total + r; if r <= EPS2 { break } }
//!           lo = m
//! (lo_x, hi_x, rx, tot_x) = window(x);  (lo_y, hi_y, ry, tot_y) = window(y)
//! top = max(hi_x, hi_y);  floor_n = min(lo_x, lo_y);  tx = 0, ty = 0, s = 0
//! for m from top down to floor_n + 1:
//!     if lo_x <= m <= hi_x { tx = tx + rx; rx = rx * m / x }
//!     if lo_y <= m <= hi_y { ty = ty + ry; ry = ry * m / y }
//!     s = s + (tx / tot_x) * (ty / tot_y)            // the term n = m - 1
//! s = s + floor_n                                     // the terms n < floor_n are 1 each
//! eps = s / y
//! ```
//!
//! The loop runs at most about `24 sqrt(NTU) + 100` times beside the windows. The result goes
//! through `crate::error::value`.
