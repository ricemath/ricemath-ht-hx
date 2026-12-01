//! The LMTD correction factor `F` of a shell-and-tube exchanger with `N` shells (each 1 shell
//! pass and 2, 4, ... tube passes), from the P-R relations, and the largest `P` that has a
//! value of `F`.
//!
//! Status: planned. Row `CORRECTION-FACTOR` writes this module and its test file
//! `tests/correction.rs`, and sets `status: implemented` in `spec/correction.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn shell_tube_correction_factor<T: Float>(p: T, r: T, shell_passes: u32) -> Result<T, Error>
//! pub fn shell_tube_max_p<T: Float>(r: T, shell_passes: u32) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `variant`: the shell pass count, 1, 2 or 4).
//!
//! `p` is the temperature effectiveness `P` of one stream (its temperature change over the
//! difference of the two inlet temperatures) and `r` the ratio `R` of the capacity rate of
//! that stream to the capacity rate of the other stream; `R` may be above 1. `F` is the
//! factor that makes `Q = U A F LMTD_counterflow` true. `F` is the same whichever stream is
//! named (P1 R1 = P2 and R1 R2 = 1).
//!
//! Inputs, in the order of the arguments: `p` finite, at least 0 and at most 1 (name `"p"`;
//! write the check in this module with `Error::InvalidInput`), `r`
//! (`crate::error::check_non_negative("r", r)`), `shell_passes`
//! (`crate::error::check_shell_passes`).
//!
//! Method of `shell_tube_correction_factor` (design point C7; keep the operation order: the
//! tolerance factors of the fixture rows were measured for it, `tools/oracle/mirror.py`),
//! `n = T::from_f64(N)`, `d = 1 - r`:
//!
//! ```text
//! p == 0 or r == 0: 1.
//! p >= 1 or p * r >= 1: NoValue
//! P of one shell:  N == 1: p1 = p;  d == 0: p1 = p / (n - (n - 1) * p);
//!                  else h = exp_m1(ln_1p(p * d / (1 - p)) / n);  p1 = h / (h + d)
//! s = sqrt(1 + r * r);  lo = 2 - p1 * (r + 1 + s)
//! lo <= 0: NoValue (P at or above the 1-2 limit: no F)
//! num = if d == 0 { p1 / (1 - p1) } else { ln_1p(-(p1 * d) / (1 - p1 * r)) / (-d) }
//! den = ln_1p(2 * p1 * s / lo)
//! F = s * num / den
//! ```
//!
//! This is the textbook 1-2 relation
//! `F = S ln((1 - P) / (1 - P R)) / ((R - 1) ln((2 - P (R + 1 - S)) / (2 - P (R + 1 + S))))`,
//! `S = sqrt(R^2 + 1)`, at the P of one shell, with `ln_1p` forms that have no 0/0 at `R`
//! near 1 (the textbook form fails the fixture rows of `r = 1 +- 2^-20`).
//!
//! Method of `shell_tube_max_p` (the limit of `P` at an infinite NTU; `F` goes to 0 there):
//!
//! ```text
//! r == 0: 1.   s = sqrt(1 + r * r);  p1 = 2 / (1 + r + s);  N == 1: p1.
//! w = p1 / (1 - p1);  d == 0: (n * w) / (n * w + 1);
//! else g = exp_m1(n * ln_1p(w * d));  1 / (1 + d / g)
//! ```
//!
//! Each result goes through `crate::error::value`.
