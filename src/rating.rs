//! The effectiveness of any arrangement, and the rating of an exchanger: the duty and the
//! outlet temperatures from the inlet temperatures, the capacity rates and `UA`.
//!
//! Row `RATING`; the validation routes are in `tests/rating.rs` and `spec/rating.yaml`.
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

use crate::error::{check_finite, check_non_negative, check_positive, value};
use crate::{Arrangement, Error, Float, Rating};

/// Returns the effectiveness `eps = Q / (Cmin * (Th,in - Tc,in))` of an arrangement.
///
/// For the P-R relation with `R <= 1`, P is the effectiveness. For `R > 1`,
/// `P = eps / R` at `NTU_this = NTU R` (evaluate this function at `NTU_this`).
///
/// # Usage
///
/// Use this dispatcher when the arrangement is selected at runtime; use
/// [`crate::counterflow_effectiveness`] for a fixed counterflow arrangement, or
/// [`rate`] when duty and outlet temperatures are needed.
/// Dimensionless `ntu = UA / Cmin` must be finite and nonnegative; dimensionless
/// `cr = Cmin / Cmax` must be finite and in `[0, 1]`. Do not invert this ratio.
/// Shell-and-tube requires `shell_passes >= 1`; both-unmixed crossflow requires
/// `ntu <= 1e6`. Use consistent units for `UA` and `Cmin` before forming NTU.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// Returns the arrangement function's error unchanged: [`Error::InvalidInput`]
/// for nonfinite or negative `ntu`, nonfinite `cr` or `cr` outside `[0, 1]`,
/// `shell_passes = 0`, or `ntu > 1e6` for both-unmixed crossflow;
/// [`Error::NoValue`] if the calculation has no finite result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::{effectiveness, Arrangement};
/// # fn main() -> Result<(), ricemath_ht_hx::Error> {
/// let eps = effectiveness(Arrangement::Counterflow, 1.0_f64, 1.0)?;
/// assert_eq!(eps, 0.5);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`rate`]: compute duty and outlet temperatures from dimensional inputs.
/// - [`crate::counterflow_effectiveness`]: evaluate counterflow directly.
/// - [`crate::shell_tube_effectiveness`]: evaluate shells in series directly.
///
/// # References
///
/// - Method: `docs/methods/rating.md#effectiveness`.
/// - Kind: definition.
/// - Status: complete.
pub fn effectiveness<T: Float>(arrangement: Arrangement, ntu: T, cr: T) -> Result<T, Error> {
    match arrangement {
        Arrangement::Counterflow => crate::flow::counterflow_effectiveness(ntu, cr),
        Arrangement::ParallelFlow => crate::flow::parallel_flow_effectiveness(ntu, cr),
        Arrangement::ShellTube { shell_passes } => {
            crate::shell_tube::shell_tube_effectiveness(ntu, cr, shell_passes)
        }
        Arrangement::CrossflowUnmixed => {
            crate::crossflow_unmixed::crossflow_unmixed_effectiveness(ntu, cr)
        }
        Arrangement::CrossflowCmaxMixed => {
            crate::crossflow_mixed::crossflow_cmax_mixed_effectiveness(ntu, cr)
        }
        Arrangement::CrossflowCminMixed => {
            crate::crossflow_mixed::crossflow_cmin_mixed_effectiveness(ntu, cr)
        }
        Arrangement::CrossflowBothMixed => {
            crate::crossflow_mixed::crossflow_both_mixed_effectiveness(ntu, cr)
        }
    }
}

/// Returns the heat duty and both outlet temperatures for the given arrangement.
///
/// With `Cmin = min(c_hot, c_cold)`, `Cr = Cmin / Cmax`, `NTU = ua / Cmin` and
/// `eps = effectiveness(arrangement, NTU, Cr)`, the duty is
/// `Q = eps * Cmin * (t_hot_in - t_cold_in)`. The outlets are
/// `t_hot_in - Q / c_hot` and `t_cold_in + Q / c_cold`, evaluated using the
/// normalized capacity ratios as described in the module documentation.
///
/// # Usage
///
/// Use this for duty and outlet temperatures; use [`effectiveness`] for only the
/// dimensionless effectiveness. Inlets must be finite, with `t_cold_in <= t_hot_in`.
/// Use one temperature unit (for example degrees Celsius) for both inlets.
/// `c_hot` and `c_cold` are heat capacity rates, finite and positive (e.g. W/K);
/// `ua` is thermal conductance, finite and nonnegative in the same units (W/K).
/// Duty then has units W and outlets use the inlet temperature unit; do not mix W/K
/// with kW/K. Shell-and-tube needs `shell_passes >= 1`; both-unmixed crossflow
/// needs `ua / min(c_hot, c_cold) <= 1e6`. Zero `ua` gives zero duty.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inlets, `t_cold_in > t_hot_in`,
/// nonfinite or nonpositive capacity rates, or nonfinite or negative `ua`, checked
/// in argument order. Propagates errors from [`effectiveness`], including a
/// nonfinite derived NTU, the both-unmixed NTU limit, or zero shell passes.
/// Returns [`Error::NoValue`] if effectiveness or any rating result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::{rate, Arrangement};
/// # fn main() -> Result<(), ricemath_ht_hx::Error> {
/// // Inlets in degrees Celsius; capacity rates and UA in W/K; duty in W.
/// let r = rate(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 2.0)?;
/// assert_eq!(r.duty, 80.0);
/// assert_eq!(r.t_hot_out, 60.0);
/// assert_eq!(r.t_cold_out, 60.0);
/// # Ok(())
/// # }
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`effectiveness`]: compute only the dimensionless effectiveness.
/// - [`crate::counterflow_lmtd`]: compute LMTD from known end temperatures.
/// - [`crate::shell_tube_ntu`]: find total shell-and-tube NTU from effectiveness.
///
/// # References
///
/// - Method: `docs/methods/rating.md#rate`.
/// - Kind: definition.
/// - Status: complete.
pub fn rate<T: Float>(
    arrangement: Arrangement,
    t_hot_in: T,
    t_cold_in: T,
    c_hot: T,
    c_cold: T,
    ua: T,
) -> Result<Rating<T>, Error> {
    check_finite("t_hot_in", t_hot_in)?;
    check_finite("t_cold_in", t_cold_in)?;
    if t_cold_in > t_hot_in {
        return Err(Error::InvalidInput {
            name: "t_cold_in",
            reason: "must be at most t_hot_in",
        });
    }
    check_positive("c_hot", c_hot)?;
    check_positive("c_cold", c_cold)?;
    check_non_negative("ua", ua)?;
    let (cmin, cmax) = if c_hot <= c_cold {
        (c_hot, c_cold)
    } else {
        (c_cold, c_hot)
    };
    let cr = cmin / cmax;
    let ntu = ua / cmin;
    let e = effectiveness(arrangement, ntu, cr)?;
    let dt = t_hot_in - t_cold_in;
    let duty = value((e * cmin) * dt)?;
    let t_hot_out = value(t_hot_in - (e * (cmin / c_hot)) * dt)?;
    let t_cold_out = value(t_cold_in + (e * (cmin / c_cold)) * dt)?;
    Ok(Rating {
        duty,
        t_hot_out,
        t_cold_out,
    })
}

/// Returns the number of transfer units of an arrangement from its effectiveness.
///
/// Dispatches to the inverse of the arrangement and returns its result unchanged. Both
/// fluids mixed has no inverse here (`crossflow_both_mixed_ntu` is not dispatched).
///
/// # Usage
///
/// Supply an arrangement, dimensionless effectiveness and `cr = Cmin / Cmax`.
/// Use the returned dimensionless NTU to obtain `UA = NTU * Cmin`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::{Arrangement, rating::ntu};
/// assert_eq!(ntu(Arrangement::Counterflow, 0.5_f64, 1.0)?, 1.0);
/// # Ok::<(), ricemath_ht_hx::Error>(())
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
///
/// [`effectiveness`] evaluates the forward relation; [`size_ua`] sizes from duty.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); for the arrangement
/// `CminMixed` it uses the f32 rule of `crossflow_cmin_mixed_ntu` (computes in `f64` near
/// `Cr * w = 1` and rounds once to `f32`).
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"arrangement"` for both fluids mixed, or the error of
/// the arrangement's inverse for an invalid `effectiveness` or `cr`. [`Error::NoValue`] at
/// or above the largest effectiveness of the arrangement.
///
/// # References
///
/// - Method: `docs/methods/rating.md#ntu`.
/// - Kind: definition.
/// - Status: complete.
pub fn ntu<T: Float>(arrangement: Arrangement, effectiveness: T, cr: T) -> Result<T, Error> {
    match arrangement {
        Arrangement::Counterflow => crate::flow_inverse::counterflow_ntu(effectiveness, cr),
        Arrangement::ParallelFlow => crate::flow_inverse::parallel_flow_ntu(effectiveness, cr),
        Arrangement::ShellTube { shell_passes } => {
            crate::shell_tube::shell_tube_ntu(effectiveness, cr, shell_passes)
        }
        Arrangement::CrossflowUnmixed => {
            crate::crossflow_inverse::crossflow_unmixed_ntu(effectiveness, cr)
        }
        Arrangement::CrossflowCmaxMixed => {
            crate::crossflow_mixed::crossflow_cmax_mixed_ntu(effectiveness, cr)
        }
        Arrangement::CrossflowCminMixed => {
            crate::crossflow_mixed::crossflow_cmin_mixed_ntu(effectiveness, cr)
        }
        Arrangement::CrossflowBothMixed => Err(Error::InvalidInput {
            name: "arrangement",
            reason: "no inverse for crossflow with both fluids mixed",
        }),
    }
}

/// Returns the UA of an exchanger that transfers `duty` for the given arrangement and inlets.
///
/// With `Cmin = min(c_hot, c_cold)`, `Cr = Cmin / Cmax`, the effectiveness is
/// `eps = duty / (Cmin * (t_hot_in - t_cold_in))` and the result is `UA = ntu(eps, Cr) * Cmin`.
/// Inputs are checked in argument order, as in [`rate`]; `duty` must be finite and at least 0.
/// Equal inlet temperatures give `0` for a zero duty and [`Error::NoValue`] otherwise.
///
/// # Usage
///
/// Give inlet temperatures in one unit, with the hot inlet at least as warm as the cold.
/// Supply positive capacity rates and nonnegative duty in consistent units, such as
/// W/K and W; the resulting UA is then in W/K.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::{Arrangement, rating::size_ua};
/// let ua = size_ua(Arrangement::Counterflow, 80.0_f64, 20.0, 100.0, 100.0, 3000.0)?;
/// assert_eq!(ua, 100.0);
/// # Ok::<(), ricemath_ht_hx::Error>(())
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
///
/// [`rate`] computes duty from UA; [`ntu`] supplies the dimensionless inverse.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); for the arrangement
/// `CminMixed` it uses the f32 rule of `crossflow_cmin_mixed_ntu` (computes in `f64` near
/// `Cr * w = 1` and rounds once to `f32`).
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid input (name as in [`rate`], or `"duty"`), or the
/// error of [`ntu`] for the derived effectiveness. [`Error::NoValue`] as described above.
///
/// # References
///
/// - Method: `docs/methods/rating.md#size_ua`.
/// - Kind: definition.
/// - Status: complete.
pub fn size_ua<T: Float>(
    arrangement: Arrangement,
    t_hot_in: T,
    t_cold_in: T,
    c_hot: T,
    c_cold: T,
    duty: T,
) -> Result<T, Error> {
    check_finite("t_hot_in", t_hot_in)?;
    check_finite("t_cold_in", t_cold_in)?;
    if t_cold_in > t_hot_in {
        return Err(Error::InvalidInput {
            name: "t_cold_in",
            reason: "must be at most t_hot_in",
        });
    }
    check_positive("c_hot", c_hot)?;
    check_positive("c_cold", c_cold)?;
    check_non_negative("duty", duty)?;
    let (cmin, cmax) = if c_hot <= c_cold {
        (c_hot, c_cold)
    } else {
        (c_cold, c_hot)
    };
    let dt = t_hot_in - t_cold_in;
    if dt == T::ZERO {
        if duty == T::ZERO {
            return value(T::ZERO);
        }
        return Err(Error::NoValue {
            reason: "equal inlet temperatures need a zero duty",
        });
    }
    let eps = value(duty / (cmin * dt))?;
    let units = ntu(arrangement, eps, cmin / cmax)?;
    value(units * cmin)
}

#[rustfmt::skip]
#[path = "generated/rating.rs"]
mod forms;
pub use forms::*;
