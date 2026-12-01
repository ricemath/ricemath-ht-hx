//! The effectiveness of a shell-and-tube exchanger with `N` equal shells in counterflow
//! series, each with 1 shell pass and 2, 4, ... tube passes, and the NTU from the
//! effectiveness.
//!
//! Status: planned. Row `SHELL-AND-TUBE-EFFECTIVENESS` writes this module and its test file
//! `tests/shell_tube.rs`, and sets `status: implemented` in `spec/shell_tube.yaml`. Nothing
//! else is in this file yet.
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
