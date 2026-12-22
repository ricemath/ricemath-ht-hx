//! The TEMA J shell (divided flow, one tube pass) and the TEMA X shell (pure crossflow) in the
//! `P`-`NTU` form.
//!
//! Spec: `spec/shell_j_x.yaml`. Tests: `tests/shell_j_x.rs`. Citation: derived here from the
//! differential energy balances; `read: none`, `locator: missing`; method: the energy-balance
//! derivation below. No fitted constant is used. Convention (shell fluid is side 1):
//! `ntu1 = UA / Cs`, `r = Cs / Ct`, `P = (Ts_in - Ts_out) / (Ts_in - Tt_in)`; see
//! [`crate::shell_f_h`] for the segment relations.
//!
//! # J shell, one tube pass
//!
//! The shell fluid enters at the middle nozzle, splits into two equal streams that flow to the
//! two ends, and leaves there; the outlet temperature is the mean of the two. The tube fluid
//! passes the whole length once: in one half the shell stream flows against it (counterflow),
//! in the other half with it (parallel flow), and the tube fluid meets the counterflow half
//! first. Each half has area `UA / 2` and shell flow `Cs / 2`, so each half has `n = ntu1` and
//! `r' = r / 2`. With `Pc = P_counter(ntu1, r/2)` and `Pp = P_parallel(ntu1, r/2)`, the tube
//! fluid leaves the first half at `(r/2) Pc` (shell inlet 1, tube inlet 0), so
//!
//! ```text
//! P = (Pc + Pp (1 - (r/2) Pc)) / 2
//! ```
//!
//! The largest `P` is `2 / (2 + r)` for `r <= 2` and `1 / r` above. The reverse J shell (shell
//! inlets at the two ends) and J with two tube passes are not in this release (they need the
//! coupled three-stream balances; see `docs/expansion/`).
//!
//! # X shell
//!
//! With the shell fluid unmixed across the tube bank and the tube fluid unmixed in separate
//! tubes, the X shell is crossflow with both fluids unmixed. It equals
//! [`crate::crossflow_unmixed_effectiveness`] (and [`crate::crossflow_unmixed_ntu`]) with
//! `Cmin` as the base: for `r <= 1`, `P = eps(ntu1, r)`; for `r > 1` the tube fluid is `Cmin`,
//! `eps = eps(ntu1 r, 1/r)` and `P = eps / r`.
//!
//! ```text
//! pub fn shell_j_p<T: Float>(ntu1: T, r: T) -> Result<T, Error>
//! pub fn shell_j_ntu1<T: Float>(p: T, r: T) -> Result<T, Error>
//! pub fn shell_j_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>
//! pub fn shell_x_p<T: Float>(ntu1: T, r: T) -> Result<T, Error>
//! pub fn shell_x_ntu1<T: Float>(p: T, r: T) -> Result<T, Error>
//! pub fn shell_x_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>
//! ```

use crate::crossflow_inverse::crossflow_unmixed_ntu;
use crate::crossflow_unmixed::crossflow_unmixed_effectiveness;
use crate::error::{Error, above_largest, value};
use crate::float::Float;
use crate::shell_f_h::{check_ntu1_r, check_p_r, counter_ntu_p, counter_p, parallel_p};
use crate::solve::{Grow, solve_monotone};

fn j_p<T: Float>(ntu1: T, r: T) -> T {
    let rh = r * T::HALF;
    let pc = counter_p(ntu1, rh);
    let pp = parallel_p(ntu1, rh);
    (pc + pp * (T::ONE - rh * pc)) * T::HALF
}

fn j_pmax<T: Float>(r: T) -> T {
    if r < T::TWO {
        T::TWO / (T::TWO + r)
    } else {
        T::ONE / r
    }
}

fn j_ntu1<T: Float>(p: T, r: T) -> Result<T, Error> {
    if p == T::ZERO {
        return Ok(T::ZERO);
    }
    if p >= j_pmax(r) {
        return Err(above_largest());
    }
    value(solve_monotone(
        |x| Ok(j_p(x, r)),
        T::ZERO,
        T::ONE,
        Grow::Up,
        p,
    )?)
}

/// The shell-side effectiveness `P` of a TEMA J shell, one tube pass, shell inlet at the middle.
///
/// `P = (Pc + Pp (1 - (r/2) Pc)) / 2`; derivation in the module doc. `ntu1 = UA / Cs` and
/// `r = Cs / Ct`, dimensionless; `P` in `[0, 2/(2+r)]` for `r <= 2`, else `[0, 1/r]`.
///
/// # Usage
///
/// Call `shell_j_p(ntu1, r)` with the shell fluid as side 1; `ntu1` and `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `ntu1` or `r` in argument order; [`Error::NoValue`] if the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::shell_j_p;
/// let p = shell_j_p(1.0_f64, 0.0).unwrap();
/// assert!((p - (1.0 - (-1.0_f64).exp())).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`shell_j_ntu1`]: the inverse.
/// - [`crate::shell_f_h::shell_f_p`]: the F shell.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
pub fn shell_j_p<T: Float>(ntu1: T, r: T) -> Result<T, Error> {
    check_ntu1_r(ntu1, r)?;
    value(j_p(ntu1, r))
}

/// The `ntu1 = UA / Cs` of a TEMA J shell, one tube pass, for a given `P` and `r`.
///
/// Dimensionless. The inverse of [`shell_j_p`] by a bracketed root search on its increasing branch.
///
/// # Usage
///
/// Call `shell_j_ntu1(p, r)`; `p` finite in `[0, 1]`, `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `p` or `r` in argument order; [`Error::NoValue`] when `p` is
/// at or above the largest `P` (`2/(2+r)` for `r <= 2`, else `1/r`).
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::{shell_j_ntu1, shell_j_p};
/// let p = shell_j_p(2.0_f64, 1.0).unwrap();
/// assert!((shell_j_ntu1(p, 1.0).unwrap() - 2.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`shell_j_p`]: the forward relation.
/// - [`shell_j_correction_factor`]: the `F` factor.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
pub fn shell_j_ntu1<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    j_ntu1(p, r)
}

/// The correction factor `F` of a TEMA J shell, one tube pass: `NTU_counterflow / NTU_J`.
///
/// Dimensionless, in `(0, 1]`; 1 at `p = 0`.
///
/// # Usage
///
/// Call `shell_j_correction_factor(p, r)`; `p` finite in `[0, 1]`, `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `p` or `r` in argument order; [`Error::NoValue`] when `p` is
/// at or above the largest `P` of the arrangement.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::shell_j_correction_factor;
/// let f = shell_j_correction_factor(0.4_f64, 1.0).unwrap();
/// assert!(f > 0.0 && f < 1.0);
/// ```
///
/// # See also
///
/// - [`shell_j_ntu1`]: the NTU of the same case.
/// - [`crate::shell_tube_correction_factor`]: the 1-2 and N-shell factor.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
pub fn shell_j_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    if p == T::ZERO {
        return Ok(T::ONE);
    }
    let n = j_ntu1(p, r)?;
    value(counter_ntu_p(p, r)? / n)
}

fn x_p<T: Float>(ntu1: T, r: T) -> Result<T, Error> {
    if r <= T::ONE {
        crossflow_unmixed_effectiveness(ntu1, r)
    } else {
        Ok(crossflow_unmixed_effectiveness(ntu1 * r, T::ONE / r)? / r)
    }
}

fn x_ntu1<T: Float>(p: T, r: T) -> Result<T, Error> {
    if r <= T::ONE {
        crossflow_unmixed_ntu(p, r)
    } else if p * r > T::ONE {
        Err(above_largest())
    } else {
        Ok(crossflow_unmixed_ntu(p * r, T::ONE / r)? / r)
    }
}

/// The shell-side effectiveness `P` of a TEMA X shell (pure crossflow, both fluids unmixed).
///
/// Equal to [`crate::crossflow_unmixed_effectiveness`] with the conversion in the module doc.
/// `ntu1 = UA / Cs`, `r = Cs / Ct`; dimensionless.
///
/// # Usage
///
/// Call `shell_x_p(ntu1, r)`; `ntu1` finite and at least 0 (at most `1e6` times `max(1, r)`
/// on the `Cmin` base), `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `ntu1` or `r` in argument order, or the error of
/// [`crate::crossflow_unmixed_effectiveness`] for its limit; [`Error::NoValue`] as there.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::shell_x_p;
/// let p = shell_x_p(1.0_f64, 0.0).unwrap();
/// assert!((p - (1.0 - (-1.0_f64).exp())).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`shell_x_ntu1`]: the inverse.
/// - [`crate::crossflow_unmixed_effectiveness`]: the function it equals.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
pub fn shell_x_p<T: Float>(ntu1: T, r: T) -> Result<T, Error> {
    check_ntu1_r(ntu1, r)?;
    x_p(ntu1, r)
}

/// The `ntu1 = UA / Cs` of a TEMA X shell for a given `P` and `r`.
///
/// Dimensionless. The inverse of [`shell_x_p`].
///
/// # Usage
///
/// Call `shell_x_ntu1(p, r)`; `p` finite in `[0, 1]`, `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `p` or `r` in argument order; [`Error::NoValue`] when `p`
/// is at or above the largest value (`1` for `r <= 1`, `1/r` above).
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::{shell_x_ntu1, shell_x_p};
/// let p = shell_x_p(1.0_f64, 0.5).unwrap();
/// assert!((shell_x_ntu1(p, 0.5).unwrap() - 1.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`shell_x_p`]: the forward relation.
/// - [`crate::crossflow_unmixed_ntu`]: the function it equals.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
pub fn shell_x_ntu1<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    x_ntu1(p, r)
}

/// The correction factor `F` of a TEMA X shell: `NTU_counterflow / NTU_X`.
///
/// Dimensionless, in `(0, 1]`; 1 at `p = 0`.
///
/// # Usage
///
/// Call `shell_x_correction_factor(p, r)`; `p` finite in `[0, 1]`, `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `p` or `r` in argument order; [`Error::NoValue`] when `p`
/// is at or above the largest value of the arrangement.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::shell_x_correction_factor;
/// let f = shell_x_correction_factor(0.4_f64, 0.5).unwrap();
/// assert!(f > 0.0 && f <= 1.0);
/// ```
///
/// # See also
///
/// - [`shell_x_ntu1`]: the NTU of the same case.
/// - [`crate::correction::correction_factor`]: the same factor with the `Cmin` convention.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
pub fn shell_x_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    if p == T::ZERO {
        return Ok(T::ONE);
    }
    let n = x_ntu1(p, r)?;
    value(counter_ntu_p(p, r)? / n)
}
