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
//! inlets at the two ends) is not in this release; the TEMA H shell waits for an owner decision
//! (see `docs/expansion/f-h-j-x-shells.md`).
//!
//! # J shell, two tube passes
//!
//! See [`shell_j2_p`]: the shell halves each meet both tube passes; the coupled balances are solved
//! with a 3 by 3 matrix exponential.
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
//! pub fn shell_j2_p<T: Float>(ntu1: T, r: T) -> Result<T, Error>
//! pub fn shell_j2_ntu1<T: Float>(p: T, r: T) -> Result<T, Error>
//! pub fn shell_j2_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>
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
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_j_ntu1`]: the inverse.
/// - [`crate::shell_f_h::shell_f_p`]: the F shell.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_j_p`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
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
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_j_p`]: the forward relation.
/// - [`shell_j_correction_factor`]: the `F` factor.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_j_ntu1`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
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
/// - Read more: [logarithmic mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
/// - [`shell_j_ntu1`]: the NTU of the same case.
/// - [`crate::shell_tube_correction_factor`]: the 1-2 and N-shell factor.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_j_correction_factor`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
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
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_x_ntu1`]: the inverse.
/// - [`crate::crossflow_unmixed_effectiveness`]: the function it equals.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_x_p`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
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
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_x_p`]: the forward relation.
/// - [`crate::crossflow_unmixed_ntu`]: the function it equals.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_x_ntu1`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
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
/// - Read more: [logarithmic mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
/// - [`shell_x_ntu1`]: the NTU of the same case.
/// - [`crate::correction::correction_factor`]: the same factor with the `Cmin` convention.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_x_correction_factor`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
pub fn shell_x_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    if p == T::ZERO {
        return Ok(T::ONE);
    }
    let n = x_ntu1(p, r)?;
    value(counter_ntu_p(p, r)? / n)
}

// ---------------------------------------------------------------------------------------------
// J shell, two tube passes
// ---------------------------------------------------------------------------------------------

/// Largest `ntu1` accepted by the J shell with two tube passes.
const J2_NTU_MAX: f64 = 50.0;
/// Largest `ntu1 (1 + r)`: the balances grow like `exp` of it and the accuracy falls above it.
const J2_STIFF_MAX: f64 = 60.0;

type Mat3<T> = [[T; 3]; 3];

fn mat_mul<T: Float>(a: &Mat3<T>, b: &Mat3<T>) -> Mat3<T> {
    let mut c = [[T::ZERO; 3]; 3];
    for (crow, arow) in c.iter_mut().zip(a.iter()) {
        for (j, cv) in crow.iter_mut().enumerate() {
            let mut s = T::ZERO;
            for (av, brow) in arow.iter().zip(b.iter()) {
                if let Some(bv) = brow.get(j) {
                    s = s + *av * *bv;
                }
            }
            *cv = s;
        }
    }
    c
}

/// Matrix exponential of a 3x3 matrix: scaling to a norm below 1/2, Taylor series, squaring.
fn expm3<T: Float>(a: &Mat3<T>) -> Mat3<T> {
    let mut norm = T::ZERO;
    for row in a {
        let s = row[0].abs() + row[1].abs() + row[2].abs();
        if s > norm {
            norm = s;
        }
    }
    let mut squarings = 0_u32;
    let mut scale = T::ONE;
    while norm * scale > T::HALF {
        scale = scale * T::HALF;
        squarings += 1;
    }
    let mut x = *a;
    for row in &mut x {
        for v in row.iter_mut() {
            *v = *v * scale;
        }
    }
    let ident = [
        [T::ONE, T::ZERO, T::ZERO],
        [T::ZERO, T::ONE, T::ZERO],
        [T::ZERO, T::ZERO, T::ONE],
    ];
    let mut sum = ident;
    let mut term = ident;
    let mut k = T::ONE;
    for _ in 0..24 {
        term = mat_mul(&term, &x);
        for (trow, srow) in term.iter_mut().zip(sum.iter_mut()) {
            for (tv, sv) in trow.iter_mut().zip(srow.iter_mut()) {
                *tv = *tv / k;
                *sv = *sv + *tv;
            }
        }
        k = k + T::ONE;
    }
    for _ in 0..squarings {
        sum = mat_mul(&sum, &sum);
    }
    sum
}

/// `P` of the J shell with two tube passes (state `(t1, t2, s)` along the shell, half length 1/2).
///
/// Tube pass 1 flows toward +x and pass 2 toward -x, each with `UA/2` and flow `Ct`. The shell
/// half A (x from 1/2 to 0) and half B (x from 1/2 to 1) each carry `Cs/2` and meet both passes:
/// `dt1/dx = (a/2)(s - t1)`, `dt2/dx = -(a/2)(s - t2)`, `ds/dx = +-ntu1 (2 s - t1 - t2)`, with
/// `a = ntu1 r`. The unknown tube temperatures at the middle follow from `t1(0) = 0` and
/// `t2(1) = t1(1)`; both halves start at the shell inlet `s = 1`.
pub(crate) fn j2_p<T: Float>(ntu1: T, r: T) -> T {
    let a = ntu1 * r * T::HALF;
    let n = ntu1;
    let z = T::ZERO;
    // half A integrated backward (from the middle to x = 0), half B forward
    let ma = expm3(&[
        [a * T::HALF, z, -a * T::HALF],
        [z, -a * T::HALF, a * T::HALF],
        [n * T::HALF, n * T::HALF, -n],
    ]);
    let mb = expm3(&[
        [-a * T::HALF, z, a * T::HALF],
        [z, a * T::HALF, -a * T::HALF],
        [n * T::HALF, n * T::HALF, -n],
    ]);
    // ma = exp(-M_A h), mb = exp(M_B h), h = 1/2; w = (t1m, t2m, 1)
    // t1(0) = 0:  ma[0][0] t1m + ma[0][1] t2m + ma[0][2] = 0
    // t2(1) = t1(1): (mb[1][0] - mb[0][0]) t1m + (mb[1][1] - mb[0][1]) t2m + (mb[1][2] - mb[0][2]) = 0
    let (a11, a12, b1) = (ma[0][0], ma[0][1], -ma[0][2]);
    let (a21, a22, b2) = (
        mb[1][0] - mb[0][0],
        mb[1][1] - mb[0][1],
        mb[0][2] - mb[1][2],
    );
    let det = a11 * a22 - a12 * a21;
    let t1m = (b1 * a22 - a12 * b2) / det;
    let t2m = (a11 * b2 - a21 * b1) / det;
    let s_a = ma[2][0] * t1m + ma[2][1] * t2m + ma[2][2];
    let s_b = mb[2][0] * t1m + mb[2][1] * t2m + mb[2][2];
    T::ONE - (s_a + s_b) * T::HALF
}

fn j2_check<T: Float>(ntu1: T, r: T) -> Result<(), Error> {
    check_ntu1_r(ntu1, r)?;
    if ntu1 > T::from_f64(J2_NTU_MAX) {
        return Err(Error::InvalidInput {
            name: "ntu1",
            reason: "must be at most 50 for the J shell with two tube passes",
        });
    }
    if ntu1 * (T::ONE + r) > T::from_f64(J2_STIFF_MAX) {
        return Err(Error::InvalidInput {
            name: "ntu1",
            reason: "ntu1 (1 + r) must be at most 60 for the J shell with two tube passes",
        });
    }
    Ok(())
}

/// The ntu1 at which `P` of the J shell with two tube passes is largest, and that `P`.
///
/// `P` rises to one peak and then falls (a temperature cross in the tube loop); a golden-section
/// search over `[0, 50]` finds the peak.
pub(crate) fn j2_peak<T: Float>(r: T) -> (T, T) {
    let g = T::from_f64(0.618_033_988_749_894_9);
    let top = T::from_f64(J2_NTU_MAX).min(T::from_f64(J2_STIFF_MAX) / (T::ONE + r));
    let (mut lo, mut hi) = (T::ZERO, top);
    let mut x1 = hi - g * (hi - lo);
    let mut x2 = lo + g * (hi - lo);
    let (mut f1, mut f2) = (j2_p(x1, r), j2_p(x2, r));
    for _ in 0..80 {
        if f1 < f2 {
            lo = x1;
            x1 = x2;
            f1 = f2;
            x2 = lo + g * (hi - lo);
            f2 = j2_p(x2, r);
        } else {
            hi = x2;
            x2 = x1;
            f2 = f1;
            x1 = hi - g * (hi - lo);
            f1 = j2_p(x1, r);
        }
    }
    let x = (lo + hi) * T::HALF;
    (x, j2_p(x, r))
}

fn j2_ntu1<T: Float>(p: T, r: T) -> Result<T, Error> {
    if p == T::ZERO {
        return Ok(T::ZERO);
    }
    let (x_peak, p_peak) = j2_peak(r);
    if p >= p_peak {
        return Err(above_largest());
    }
    value(solve_monotone(
        |x| Ok(j2_p(x, r)),
        T::ZERO,
        x_peak,
        Grow::No,
        p,
    )?)
}

/// The shell-side effectiveness `P` of a TEMA J shell with two tube passes, shell inlet at the middle.
///
/// The shell stream splits into two halves of flow `Cs / 2`; each half meets both tube passes
/// (one with, one against its flow), each pass with area `UA / 2`. The coupled balances of the
/// module doc are solved with a 3 by 3 matrix exponential (scaling, Taylor series, squaring).
/// `ntu1 = UA / Cs` and `r = Cs / Ct`, dimensionless; `P` dimensionless. `P` rises with `ntu1` to a
/// peak and then falls, so the inverse uses the rising branch only.
///
/// # Usage
///
/// Call `shell_j2_p(ntu1, r)` with the shell fluid as side 1; `ntu1` in `[0, 50]` with `ntu1 (1 + r)` at
/// most 60, `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `ntu1` or `r` in argument order (`ntu1` above 50 included);
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::shell_j2_p;
/// let p = shell_j2_p(1.0_f64, 0.0).unwrap();
/// assert!((p - (1.0 - (-1.0_f64).exp())).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_j2_ntu1`]: the inverse.
/// - [`shell_j_p`]: the J shell with one tube pass.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_j2_p`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
pub fn shell_j2_p<T: Float>(ntu1: T, r: T) -> Result<T, Error> {
    j2_check(ntu1, r)?;
    value(j2_p(ntu1, r))
}

/// The `ntu1 = UA / Cs` of a TEMA J shell with two tube passes for a given `P` and `r`.
///
/// Dimensionless. The inverse of [`shell_j2_p`] on its rising branch (below the peak), by a
/// bracketed root search.
///
/// # Usage
///
/// Call `shell_j2_ntu1(p, r)`; `p` finite in `[0, 1]`, `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `p` or `r` in argument order; [`Error::NoValue`] when `p` is
/// at or above the peak `P` of the arrangement for that `r`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::{shell_j2_ntu1, shell_j2_p};
/// let p = shell_j2_p(1.0_f64, 1.0).unwrap();
/// assert!((shell_j2_ntu1(p, 1.0).unwrap() - 1.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`shell_j2_p`]: the forward relation.
/// - [`shell_j2_correction_factor`]: the `F` factor.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_j2_ntu1`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
pub fn shell_j2_ntu1<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    j2_ntu1(p, r)
}

/// The correction factor `F` of a TEMA J shell with two tube passes: `NTU_counterflow / NTU_J2`.
///
/// Dimensionless, in `(0, 1]`; 1 at `p = 0`.
///
/// # Usage
///
/// Call `shell_j2_correction_factor(p, r)`; `p` finite in `[0, 1]`, `r` finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `p` or `r` in argument order; [`Error::NoValue`] when `p` is
/// at or above the peak `P` of the arrangement, or the counterflow `P` limit.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_j_x::shell_j2_correction_factor;
/// let f = shell_j2_correction_factor(0.3_f64, 1.0).unwrap();
/// assert!(f > 0.0 && f < 1.0);
/// ```
///
/// # See also
///
/// - Read more: [logarithmic mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
/// - [`shell_j2_ntu1`]: the NTU of the same case.
/// - [`shell_j_correction_factor`]: the J shell with one tube pass.
///
/// f32 rule: All arithmetic uses the caller's number type; transcendental operations use libm.
/// Citation: differential energy-balance derivation in the module doc; locator: missing; read: none.
///
/// # References
///
/// - Method: `docs/methods/shell_j_x.md#shell_j2_correction_factor`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
pub fn shell_j2_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error> {
    check_p_r(p, r)?;
    if p == T::ZERO {
        return Ok(T::ONE);
    }
    let n = j2_ntu1(p, r)?;
    value(counter_ntu_p(p, r)? / n)
}
