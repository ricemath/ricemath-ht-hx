//! The effectiveness of any arrangement, and the rating of an exchanger: the duty and the
//! outlet temperatures from the inlet temperatures, the capacity rates and `UA`.
//!
//! Status: planned. Row `RATING` writes this module and its test file `tests/rating.rs`, and
//! sets `status: implemented` in `spec/rating.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn effectiveness<T: Float>(arrangement: Arrangement, ntu: T, cr: T) -> Result<T, Error>
//! pub fn rate<T: Float>(arrangement: Arrangement, t_hot_in: T, t_cold_in: T, c_hot: T, c_cold: T, ua: T) -> Result<Rating<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the
//! same names (column `variant`: the arrangement, and for `rate` also the field of
//! [`crate::Rating`], for example `crossflow_cmin_mixed/t_hot_out`; `common::arrangement`
//! of the tests turns it into the enum).
//!
//! `effectiveness` calls the function of the arrangement (`crate::flow`,
//! `crate::shell_tube`, `crate::crossflow_unmixed`, `crate::crossflow_mixed`) with its
//! errors unchanged; a match on `Arrangement` inside the crate needs no wildcard arm.
//!
//! Inputs of `rate`, in this order: `t_hot_in` finite (`crate::error::check_finite`);
//! `t_cold_in` finite, and at most `t_hot_in` (else
//! `Error::InvalidInput { name: "t_cold_in", .. }`); `c_hot`, `c_cold` finite and greater
//! than 0 (`crate::error::check_positive`); `ua` finite and at least 0
//! (`crate::error::check_non_negative`). An NTU outside the domain of the arrangement (for
//! example an infinite `ua / cmin`) gives the error of `effectiveness` (name `"ntu"`).
//!
//! Method of `rate` (keep the operation order: the tolerance factors of the fixture rows were
//! measured for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! cmin = if c_hot <= c_cold { c_hot } else { c_cold };  cmax = the other
//! cr = cmin / cmax;  ntu = ua / cmin;  e = effectiveness(arrangement, ntu, cr)?
//! dt = t_hot_in - t_cold_in
//! duty       = (e * cmin) * dt
//! t_hot_out  = t_hot_in - (e * (cmin / c_hot)) * dt
//! t_cold_out = t_cold_in + (e * (cmin / c_cold)) * dt
//! ```
//!
//! Each of the three results goes through `crate::error::value`.
