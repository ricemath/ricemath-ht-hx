//! The TEMA F shell (two shell passes, a longitudinal baffle, two tube passes) in the `P`-`NTU`
//! form, and the counterflow and parallel-flow segment relations that the shell types of this
//! crate are built from.
//!
//! Spec: `spec/shell_f_h.yaml`. Tests: `tests/shell_f_h.rs`. Citation: derived here from the
//! differential energy balances; `read: none`, `locator: missing`; method: the energy-balance
//! derivation below. No fitted constant is used.
//!
//! # Convention
//!
//! The shell fluid is side 1. `ntu1 = UA / Cs`, `r = Cs / Ct` (both fluids have a positive
//! capacity rate; `r` may exceed 1), and `P = (Ts_in - Ts_out) / (Ts_in - Tt_in)` is the
//! temperature change of the shell fluid over the largest difference. Temperatures in any
//! one unit; `UA` in W/K and capacity rates in W/K.
//!
//! # Derivation
//!
//! A segment of area `A` with shell flow `c_s` and tube flow `c_t` obeys
//! `c_t dT_t/dx = U' (T_s - T_t)` and `c_s dT_s/dx = -+ U' (T_s - T_t)` along the tube
//! (counterflow: the shell fluid flows against `x`). With `n = UA_seg / c_s` and `r' = c_s / c_t`
//! the linear system has the closed forms
//!
//! ```text
//! counterflow:    P = (1 - E) / (1 - r' E),   E = exp(-n (1 - r'))
//! parallel flow:  P = (1 - exp(-n (1 + r'))) / (1 + r')
//! ```
//!
//! In the F shell the shell fluid passes half A, turns at the end of the baffle and passes half B.
//! Each tube pass lies in one half, and the tube fluid meets half B first and half A second. Each
//! pass is then in counterflow with its half, and the shell stream and the tube stream run in
//! opposite order through the two halves. The balances of the two halves joined at the turns are
//! those of one counterflow exchanger of area `UA`: the temperature of the shell stream after
//! half A and that of the tube stream after half B are the same as at the middle of a single
//! counterflow exchanger. So `P_F(ntu1, r) = P_counterflow(ntu1, r)` and the `F` factor is 1.
//! (Ideal case: no heat flows through the baffle and no stream leaks past it.) With four tube
//! passes (two per half) the F shell is the 2-shell series of [`crate::shell_tube`]; that case
//! is present there. The two same-order arrangements (tube fluid meets half A first) have a
//! temperature cross and are not offered.
//!
//! Functions:
//!
//! ```text
//! pub fn shell_f_p<T: Float>(ntu1: T, r: T) -> Result<T, Error>
//! pub fn shell_f_ntu1<T: Float>(p: T, r: T) -> Result<T, Error>
//! pub fn shell_f_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>
//! ```
//!
//! The TEMA H shell is not in this release (see `docs/expansion/`).

use crate::error::{Error, above_largest, check_non_negative, value};
use crate::float::Float;

/// `(1 - exp(-x)) / x`, stable at `x` near 0.
fn g<T: Float>(x: T) -> T {
    if x < T::from_f64(1e-8) {
        T::ONE - x * T::HALF
    } else {
        -(-x).exp_m1() / x
    }
}

/// `P` of counterflow, `ntu = UA / c_s`, `r = c_s / c_t`; no input check.
pub(crate) fn counter_p<T: Float>(ntu: T, r: T) -> T {
    if r <= T::ONE {
        let ng = ntu * g(ntu * (T::ONE - r));
        ng / (T::ONE + r * ng)
    } else {
        let ng = ntu * g(ntu * (r - T::ONE));
        ng / (T::ONE + ng)
    }
}

/// `P` of parallel flow; no input check.
pub(crate) fn parallel_p<T: Float>(ntu: T, r: T) -> T {
    -(-(ntu * (T::ONE + r))).exp_m1() / (T::ONE + r)
}

/// `ntu1` of counterflow from `p` and `r`; `p` already checked to be in `[0, 1]`.
pub(crate) fn counter_ntu_p<T: Float>(p: T, r: T) -> Result<T, Error> {
    if p == T::ZERO {
        return Ok(T::ZERO);
    }
    if p >= T::ONE || r * p >= T::ONE {
        return Err(above_largest());
    }
    if r == T::ONE {
        return value(p / (T::ONE - p));
    }
    let d = T::ONE - r;
    let z = d * p / (T::ONE - r * p);
    value(-(-z).ln_1p() / d)
}

/// Checks `ntu1` and `r`.
pub(crate) fn check_ntu1_r<T: Float>(ntu1: T, r: T) -> Result<(), Error> {
    check_non_negative("ntu1", ntu1)?;
    check_non_negative("r", r)
}

/// Checks `p` in `[0, 1]` and `r`.
pub(crate) fn check_p_r<T: Float>(p: T, r: T) -> Result<(), Error> {
    if !(p.is_finite() && p >= T::ZERO && p <= T::ONE) {
        return Err(Error::InvalidInput {
            name: "p",
            reason: "must be finite, at least 0 and at most 1",
        });
    }
    check_non_negative("r", r)
}

/// The shell-side effectiveness `P` of a TEMA F shell with two tube passes.
///
/// `P = P_counterflow(ntu1, r)`; see the module doc for the derivation. Units: `ntu1 =
/// UA / Cs` and `r = Cs / Ct` are dimensionless; `P` is dimensionless in `[0, min(1, 1/r)]`.
///
/// # Usage
///
/// Call `shell_f_p(ntu1, r)` with the shell fluid as side 1. The result needs no option.
/// `ntu1` finite and at least 0; `r` finite and at least 0 (it may exceed 1).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `ntu1` or `r` for a nonfinite or negative argument, checked
/// in argument order. [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_f_h::shell_f_p;
/// let p = shell_f_p(1.0_f64, 1.0).unwrap();
/// assert!((p - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_f_ntu1`]: the inverse.
/// - [`crate::counterflow_effectiveness`]: the same relation with `Cmin` as the base.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_f_h.md#shell_f_p`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn shell_f_p<T: Float>(ntu1: T, r: T) -> Result<T, Error> {
    check_ntu1_r(ntu1, r)?;
    value(counter_p(ntu1, r))
}

/// The `ntu1 = UA / Cs` of a TEMA F shell with two tube passes for a given `P` and `r`.
///
/// Units: dimensionless. Inverse of [`shell_f_p`].
///
/// # Usage
///
/// Call `shell_f_ntu1(p, r)`; `p` finite in `[0, 1]`, `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `p` or `r`, in argument order. [`Error::NoValue`] when `p`
/// is at or above `min(1, 1/r)`, the largest `P`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_f_h::shell_f_ntu1;
/// let n = shell_f_ntu1(0.5_f64, 1.0).unwrap();
/// assert!((n - 1.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_f_p`]: the forward relation.
/// - [`crate::counterflow_ntu`]: the same relation with `Cmin` as the base.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_f_h.md#shell_f_ntu1`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn shell_f_ntu1<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    counter_ntu_p(p, r)
}

/// The correction factor `F` of a TEMA F shell with two tube passes: always 1.
///
/// `F = NTU_counterflow / NTU_shell`; the F shell is a counterflow exchanger (module doc).
///
/// # Usage
///
/// Call `shell_f_correction_factor(p, r)`. Dimensionless; `p` finite in `[0, 1]`, `r` finite and
/// at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `p` or `r`, in argument order. [`Error::NoValue`] when `p`
/// is at or above `min(1, 1/r)`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_f_h::shell_f_correction_factor;
/// assert_eq!(shell_f_correction_factor(0.5_f64, 1.0).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// - Read more: [logarithmic mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
/// - [`shell_f_ntu1`]: the NTU of the same case.
/// - [`crate::shell_tube_correction_factor`]: the factor of the 1-2 and N-shell exchangers.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_f_h.md#shell_f_correction_factor`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn shell_f_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    counter_ntu_p(p, r)?;
    Ok(T::ONE)
}

#[rustfmt::skip]
#[path = "generated/shell_f_h.rs"]
mod forms;
pub use forms::*;
