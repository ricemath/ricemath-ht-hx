//! The LMTD correction factor `F` of a shell-and-tube exchanger with `N` shells (each 1 shell
//! pass and 2, 4, ... tube passes), from the P-R relations, and the largest `P` that has a
//! value of `F`.
//!
//! Row: `CORRECTION-FACTOR`. Spec: `spec/correction.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`, functions [`shell_tube_correction_factor`]
//! and [`shell_tube_max_p`] (column `variant`: the shell pass count, 1, 2 or 4).
//!
//! `p` is the temperature effectiveness `P` of one stream (its temperature change over the
//! difference of the two inlet temperatures) and `r` the ratio `R` of the capacity rate of
//! that stream to the capacity rate of the other stream; `R` may be above 1. `F` is the
//! factor that makes `Q = U A F LMTD_counterflow` true. `F` is the same whichever stream is
//! named (`P1 R1 = P2` and `R1 R2 = 1`).
//!
//! Inputs of [`shell_tube_correction_factor`], in the order of the arguments: `p` finite, at
//! least 0 and at most 1 (name `"p"`; the check is in this module), `r`
//! (`crate::error::check_non_negative("r", r)`), `shell_passes`
//! (`crate::error::check_shell_passes`). [`shell_tube_max_p`] checks `r`, then `shell_passes`.
//!
//! Method of [`shell_tube_correction_factor`] (design point C7 of `PLAN.md`; keep this
//! operation order: the tolerance factors of the fixture rows were measured for it),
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
//! Method of [`shell_tube_max_p`] (the limit of `P` at an infinite NTU; `F` goes to 0 there):
//!
//! ```text
//! r == 0: 1.   s = sqrt(1 + r * r);  p1 = 2 / (1 + r + s);  N == 1: p1.
//! w = p1 / (1 - p1);  d == 0: (n * w) / (n * w + 1);
//! else g = exp_m1(n * ln_1p(w * d));  1 / (1 + d / g)
//! ```
//!
//! Each result goes through `crate::error::value`.

pub use crate::arrangement::Arrangement;
use crate::crossflow_inverse::crossflow_unmixed_ntu;
use crate::crossflow_mixed::{crossflow_cmax_mixed_ntu, crossflow_cmin_mixed_ntu};
use crate::error::{Error, check_non_negative, check_shell_passes, value};
use crate::float::Float;
use crate::flow_inverse::{counterflow_ntu, parallel_flow_ntu};

/// `p` finite and in `[0, 1]` (name `"p"`). Written here: the shared checks have no `"p"`.
fn check_p<T: Float>(p: T) -> Result<(), Error> {
    if p.is_finite() && p >= T::ZERO && p <= T::ONE {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "p",
            reason: "must be finite, at least 0 and at most 1",
        })
    }
}

/// The `P` of one shell from the `P` of `N` shells in counterflow series, at the same `R`.
///
/// `p` is below 1 and `p * r` is below 1. Operation order of the module doc.
fn p_of_one_shell<T: Float>(p: T, r: T, shell_passes: u32) -> T {
    if shell_passes == 1 {
        return p;
    }
    let n = T::from_f64(f64::from(shell_passes));
    let d = T::ONE - r;
    if d == T::ZERO {
        return p / (n - (n - T::ONE) * p);
    }
    let h = ((p * d / (T::ONE - p)).ln_1p() / n).exp_m1();
    h / (h + d)
}

/// The LMTD correction factor `F` of `N` shell-and-tube shells from `P` and `R`.
///
/// `F = S ln((1 - P1) / (1 - P1 R)) / ((R - 1) ln((2 - P1 (R + 1 - S)) / (2 - P1 (R + 1 + S))))`
/// with `S = sqrt(R^2 + 1)` and `P1` the temperature effectiveness of one shell. At `R = 1`
/// the numerator is `S P1 / (1 - P1)` over the same denominator. Both forms are computed with
/// `ln_1p` (module doc), so `R` near 1 does not cancel. `F = 1` at `P = 0` and at `R = 0`.
///
/// `p` is finite, at least 0 and at most 1. `r` is finite and at least 0. `shell_passes` is
/// at least 1.
///
/// # Usage
///
/// Use for `Q = UA F LMTD_counterflow` in shells in counterflow series, each with
/// one shell pass and an even number of tube passes; use [`crate::shell_tube_max_p`]
/// to find the admissible `P` limit first. All inputs and the result are dimensionless.
/// `p` is the chosen stream's temperature change divided by the inlet temperature
/// separation: finite in `[0, 1]`. `r` is its capacity rate divided by the other
/// stream's capacity rate: finite and nonnegative; `shell_passes >= 1`.
/// Do not confuse `r` with `Cmin / Cmax`: it may exceed 1. Keep `p` below its limit.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"`, `"r"` or `"shell_passes"` for an input outside its domain.
/// [`Error::NoValue`] when `P >= 1` with `R > 0`, when `P R >= 1`, or when `P` is at or above
/// the largest `P` of this `R` and shell count (the 1-2 limit: no finite `F`).
///
/// [`Error::NoValue`] also covers a nonfinite computed result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_tube_correction_factor;
///
/// let f = shell_tube_correction_factor(0.5_f64, 1.0, 1).unwrap();
/// let s = 2.0_f64.sqrt();
/// let expected = s / ((2.0 + s) / (2.0 - s)).ln();
/// assert!((f - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [logarithmic mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
/// - [`crate::shell_tube_max_p`]: limiting temperature effectiveness.
/// - [`crate::counterflow_lmtd`]: reference LMTD before correction.
/// - [`crate::shell_tube_effectiveness`]: effectiveness from NTU.
///
/// # References
///
/// - Method: `docs/methods/correction.md#shell_tube_correction_factor`.
/// - Kind: published.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: published formula; nobody read the source (read: none).
pub fn shell_tube_correction_factor<T: Float>(p: T, r: T, shell_passes: u32) -> Result<T, Error> {
    check_p(p)?;
    check_non_negative("r", r)?;
    check_shell_passes(shell_passes)?;
    let d = T::ONE - r;
    if p == T::ZERO || r == T::ZERO {
        return value(T::ONE);
    }
    if p >= T::ONE || p * r >= T::ONE {
        return Err(Error::NoValue {
            reason: "P is at or above 1, or P times R is at or above 1",
        });
    }
    if shell_passes > 1 && p >= shell_tube_max_p(r, shell_passes)? {
        return Err(Error::NoValue {
            reason: "P is at or above the largest P of this R and shell count",
        });
    }
    let p1 = p_of_one_shell(p, r, shell_passes);
    let s = (T::ONE + r * r).sqrt();
    let lo = T::TWO - p1 * (r + T::ONE + s);
    if lo <= T::ZERO {
        return Err(Error::NoValue {
            reason: "P is at or above the largest P of the 1-2 exchanger",
        });
    }
    let num = if d == T::ZERO {
        p1 / (T::ONE - p1)
    } else {
        (-(p1 * d) / (T::ONE - p1 * r)).ln_1p() / (-d)
    };
    let den = (T::TWO * p1 * s / lo).ln_1p();
    value(s * num / den)
}

/// The largest temperature effectiveness `P` of `N` shell-and-tube shells at the ratio `R`.
///
/// At an infinite NTU, `P` of one shell is `2 / (1 + R + sqrt(1 + R^2))`. `N` shells in
/// counterflow series combine that limit (module doc). `F` goes to 0 as `P` approaches this
/// value, and no `F` exists at or above it. At `R = 0` the largest `P` is 1.
///
/// `r` is finite and at least 0. `shell_passes` is at least 1.
///
/// # Usage
///
/// Use to bound the dimensionless temperature effectiveness `P` before calling
/// [`crate::shell_tube_correction_factor`] for shells in counterflow series, each
/// with one shell pass and an even number of tube passes. `r` is the chosen stream's
/// capacity rate divided by the other stream's capacity rate: finite and nonnegative;
/// `shell_passes >= 1`. The result is dimensionless and is a limiting value:
/// For positive `r`, evaluate `F` below it. `r` may exceed 1; do not invert it alone
/// without also changing which stream defines `P`.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"r"` or `"shell_passes"` for an input outside its domain.
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::shell_tube_max_p;
///
/// let p = shell_tube_max_p(1.0_f64, 1).unwrap();
/// let expected = 2.0 / (2.0 + 2.0_f64.sqrt());
/// assert!((p - expected).abs() <= 4.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [shell-and-tube heat exchanger](https://en.wikipedia.org/wiki/Shell_and_tube_heat_exchanger).
/// - [`crate::shell_tube_correction_factor`]: correction below this limit.
/// - [`crate::shell_tube_effectiveness`]: effectiveness at finite NTU.
///
/// # References
///
/// - Method: `docs/methods/correction.md#shell_tube_max_p`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
pub fn shell_tube_max_p<T: Float>(r: T, shell_passes: u32) -> Result<T, Error> {
    check_non_negative("r", r)?;
    check_shell_passes(shell_passes)?;
    if r == T::ZERO {
        return value(T::ONE);
    }
    let s = (T::ONE + r * r).sqrt();
    let p1 = T::TWO / (T::ONE + r + s);
    if shell_passes == 1 {
        return value(p1);
    }
    let n = T::from_f64(f64::from(shell_passes));
    let w = p1 / (T::ONE - p1);
    let d = T::ONE - r;
    if d == T::ZERO {
        return value((n * w) / (n * w + T::ONE));
    }
    let g = (n * (w * d).ln_1p()).exp_m1();
    value(T::ONE / (T::ONE + d / g))
}

/// The LMTD correction factor `F` of any arrangement from `P` and `R`.
///
/// `R <= 1`: `v = P`, `cr = R`. `R > 1`: `v = P R`, `cr = 1 / R` (stream 1 is then `Cmax`).
/// Then `F = NTU_counterflow(v, cr) / NTU_arrangement(v, cr)`. Counterflow gives 1, `P = 0`
/// gives 1, and [`Arrangement::ShellTube`] is [`shell_tube_correction_factor`].
///
/// `p` is finite and in `[0, 1]`. `r` is finite and at least 0.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"`, `"r"` or `"shell_passes"` for an input outside its domain;
/// `"arrangement"` for [`Arrangement::CrossflowBothMixed`] (no inverse in this release).
/// [`Error::NoValue`] when `v` is at or above 1, or when the inverse has no value.
///
/// # Usage
///
/// Use to convert temperature effectiveness `P` and capacity-rate ratio `R` to the LMTD
/// correction factor for parallel flow or crossflow. Inputs and result are dimensionless.
/// `R` may exceed 1; the function converts to the equivalent `Cmin / Cmax` convention.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::correction::Arrangement;
/// use ricemath_ht_hx::correction::correction_factor;
///
/// let f = correction_factor(Arrangement::ParallelFlow, 0.25_f64, 0.5).unwrap();
/// assert!(f > 0.0 && f <= 1.0);
/// ```
///
/// # See also
///
/// - Read more: [logarithmic mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
/// - [`shell_tube_correction_factor`]: correction for shell-and-tube exchangers.
/// - [`crate::counterflow_lmtd`]: counterflow reference LMTD.
///
/// # References
///
/// - Method: `docs/methods/correction.md#correction_factor`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
pub fn correction_factor<T: Float>(arrangement: Arrangement, p: T, r: T) -> Result<T, Error> {
    check_p(p)?;
    check_non_negative("r", r)?;
    match arrangement {
        Arrangement::ShellTube { shell_passes } => {
            return shell_tube_correction_factor(p, r, shell_passes);
        }
        Arrangement::CrossflowBothMixed => {
            return Err(Error::InvalidInput {
                name: "arrangement",
                reason: "no correction factor for crossflow with both fluids mixed",
            });
        }
        Arrangement::Counterflow => return value(T::ONE),
        _ => {}
    }
    if p == T::ZERO {
        return value(T::ONE);
    }
    let (v, cr) = if r <= T::ONE {
        (p, r)
    } else {
        (p * r, T::ONE / r)
    };
    if v >= T::ONE {
        return Err(Error::NoValue {
            reason: "P times R is at or above 1",
        });
    }
    let ntu_c = counterflow_ntu(v, cr)?;
    let ntu_a = match arrangement {
        Arrangement::ParallelFlow => parallel_flow_ntu(v, cr)?,
        Arrangement::CrossflowUnmixed => crossflow_unmixed_ntu(v, cr)?,
        Arrangement::CrossflowCmaxMixed => crossflow_cmax_mixed_ntu(v, cr)?,
        _ => crossflow_cmin_mixed_ntu(v, cr)?,
    };
    value(ntu_c / ntu_a)
}
