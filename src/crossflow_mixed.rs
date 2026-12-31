//! The effectiveness of a crossflow exchanger with one fluid mixed (each side) or both fluids
//! mixed, and the NTU of the one-mixed cases from the effectiveness.
//!
//! Row `CROSSFLOW-MIXED`. Spec: `spec/crossflow_mixed.yaml`.
//! Replay and property tests: `tests/crossflow_mixed.rs`.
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
//!              c1 = 1 / 12, c3 = 1 / 720, c5 = 1 / 30_240, c7 = 1 / 1_209_600, c9 = 1 / 47_900_160,
//!              each computed as T::ONE / T::from_f64(<denominator>)
//! ```
//!
//! `h(t) = 1 / (1 - exp(-t)) - 1 / t` takes the cancellation out of the textbook form
//! `1 / (1 / (1 - exp(-NTU)) + Cr / (1 - exp(-Cr NTU)) - 1 / NTU)`; its series is the
//! Bernoulli series of `t / (1 - exp(-t))`. The both-mixed effectiveness is not monotonic in
//! NTU: [`crossflow_both_mixed_ntu`] inverts below [`crossflow_both_mixed_peak`].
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

use crate::error::{
    Error, above_largest, check_capacity_ratio, check_effectiveness, check_ntu, value,
};
use crate::float::Float;
use crate::solve::{Grow, solve_monotone};

/// Effectiveness of crossflow with the Cmax stream mixed.
///
/// `(1 - exp(-Cr (1 - exp(-NTU)))) / Cr`, with limit `1 - exp(-NTU)` at
/// `Cr = 0`. `ntu` must be finite and nonnegative; `cr` must be finite in `[0, 1]`.
///
/// # Usage
///
/// Use when only the larger-capacity stream mixes transversely; use
/// [`crate::crossflow_cmin_mixed_effectiveness`] for the other mixing condition.
/// `ntu = UA / Cmin` is finite and nonnegative; `cr = Cmin / Cmax` is finite in
/// `[0, 1]`. Both inputs and the returned effectiveness have no unit.
/// Use consistent units for `UA` and capacity rates; identify the mixed stream
/// by capacity rate, not by which stream is hot.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `ntu` or `cr`, checked in that order.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_cmax_mixed_effectiveness;
///
/// let e = crossflow_cmax_mixed_effectiveness(2.0_f64, 0.5).unwrap();
/// let expected = (1.0 - (-0.5 * (1.0 - (-2.0_f64).exp())).exp()) / 0.5;
/// assert!((e - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
/// - [`crate::crossflow_cmax_mixed_ntu`]: inverse relation.
/// - [`crate::crossflow_cmin_mixed_effectiveness`]: other stream mixed.
///
/// # References
///
/// - Method: `docs/methods/crossflow_mixed.md#crossflow_cmax_mixed_effectiveness`.
/// - Kind: published.
/// - Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_cmax_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    let a = -(-ntu).exp_m1();
    // Cr below EPSILON (zero and subnormal included): the first term in Cr is -Cr a^2 / 2,
    // below one rounding of a, and `Cr * a` would underflow (F6, D3.27).
    if cr < T::EPSILON {
        return value(a);
    }
    value(-(-(cr * a)).exp_m1() / cr)
}

/// Effectiveness of crossflow with the Cmin stream mixed.
///
/// `1 - exp(-(1 - exp(-Cr NTU)) / Cr)`, with limit `1 - exp(-NTU)` at
/// `Cr = 0`. `ntu` must be finite and nonnegative; `cr` must be finite in `[0, 1]`.
///
/// # Usage
///
/// Use when only the smaller-capacity stream mixes transversely; use
/// [`crate::crossflow_cmax_mixed_effectiveness`] for the other mixing condition.
/// `ntu = UA / Cmin` is finite and nonnegative; `cr = Cmin / Cmax` is finite in
/// `[0, 1]`. Both inputs and the returned effectiveness have no unit.
/// Use consistent units for `UA` and capacity rates; identify the mixed stream
/// by capacity rate, not by which stream is hot.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `ntu` or `cr`, checked in that order.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_cmin_mixed_effectiveness;
///
/// let e = crossflow_cmin_mixed_effectiveness(2.0_f64, 0.5).unwrap();
/// let expected = 1.0 - (-(1.0 - (-1.0_f64).exp()) / 0.5).exp();
/// assert!((e - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
/// - [`crate::crossflow_cmin_mixed_ntu`]: inverse relation.
/// - [`crate::crossflow_cmax_mixed_effectiveness`]: other stream mixed.
///
/// # References
///
/// - Method: `docs/methods/crossflow_mixed.md#crossflow_cmin_mixed_effectiveness`.
/// - Kind: published.
/// - Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_cmin_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    // Cr below EPSILON (zero and subnormal included): the first term in Cr is
    // -Cr NTU^2 exp(-NTU) / 2, at most about Cr / 3 relative to the Cr = 0 value (F6, D3.27).
    if cr < T::EPSILON {
        return value(-(-ntu).exp_m1());
    }
    let b = -(-(cr * ntu)).exp_m1();
    value(-(-(b / cr)).exp_m1())
}

/// Effectiveness of crossflow with both streams mixed.
///
/// `1 / (1 / (1 - exp(-NTU)) + Cr / (1 - exp(-Cr NTU)) - 1 / NTU)`,
/// evaluated with the Bernoulli series described in the module doc for `NTU < 1/8`.
/// The result is zero at `NTU = 0` and has limit `1 - exp(-NTU)` at `Cr = 0`.
/// `ntu` must be finite and nonnegative; `cr` must be finite in `[0, 1]`.
/// [`crossflow_both_mixed_ntu`] selects the rising branch below the maximum.
///
/// # Usage
///
/// Use when both streams mix transversely; use
/// [`crate::crossflow_unmixed_effectiveness`] for the other mixing condition.
/// `ntu = UA / Cmin` is finite and nonnegative; `cr = Cmin / Cmax` is finite in
/// `[0, 1]`. Both inputs and the returned effectiveness have no unit.
/// Use consistent units for `UA` and capacity rates; identify the mixed stream
/// by capacity rate, not by which stream is hot.
/// For positive `cr`, effectiveness has a maximum and does not always rise with NTU.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `ntu` or `cr`, checked in that order.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_both_mixed_effectiveness;
///
/// let e = crossflow_both_mixed_effectiveness(2.0_f64, 0.5).unwrap();
/// let expected = 1.0 / (1.0 / (1.0 - (-2.0_f64).exp())
///     + 0.5 / (1.0 - (-1.0_f64).exp()) - 0.5);
/// assert!((e - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
/// - [`crate::crossflow_cmax_mixed_effectiveness`]: only the larger-capacity stream mixed.
/// - [`crate::crossflow_cmin_mixed_effectiveness`]: only the smaller-capacity stream mixed.
/// - [`crate::crossflow_unmixed_effectiveness`]: neither stream mixed.
///
/// # References
///
/// - Method: `docs/methods/crossflow_mixed.md#crossflow_both_mixed_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_both_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    if ntu == T::ZERO {
        return value(T::ZERO);
    }
    let y = cr * ntu;
    let c = if y == T::ZERO {
        T::ONE / ntu
    } else {
        cr / (-(-y).exp_m1())
    };
    let h = if ntu < T::ONE / T::from_f64(8.0) {
        let t2 = ntu * ntu;
        let c1 = T::ONE / T::from_f64(12.0);
        let c3 = T::ONE / T::from_f64(720.0);
        let c5 = T::ONE / T::from_f64(30_240.0);
        let c7 = T::ONE / T::from_f64(1_209_600.0);
        let c9 = T::ONE / T::from_f64(47_900_160.0);
        ((((c9 * t2 - c7) * t2 + c5) * t2 - c3) * t2 + c1) * ntu + T::HALF
    } else {
        T::ONE / (-(-ntu).exp_m1()) - T::ONE / ntu
    };
    value(T::ONE / (h + c))
}

/// NTU of crossflow with the Cmax stream mixed, from effectiveness.
///
/// `-ln(1 - a)`, where `a = -ln(1 - Cr effectiveness) / Cr`, or
/// `a = effectiveness` at `Cr = 0`. `effectiveness` and `cr` must be finite in
/// `[0, 1]`. A finite NTU requires `a < 1`, corresponding to effectiveness below
/// `(1 - exp(-Cr)) / Cr` (limit 1 at `Cr = 0`).
///
/// # Usage
///
/// Use to size crossflow with only the larger-capacity stream mixed; use
/// [`crate::crossflow_cmax_mixed_effectiveness`] when NTU is known.
/// `effectiveness = Q / (Cmin (Th,in - Tc,in))` and `cr = Cmin / Cmax` are finite
/// in `[0, 1]`; both inputs and the returned `NTU = UA / Cmin` have no unit.
/// For positive `cr`, effectiveness must be below `(1 - exp(-cr)) / cr`;
/// at `cr = 0` it must be below 1. Do not swap the mixed stream or assume every
/// effectiveness below 1 is attainable.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `effectiveness` or `cr`, checked in that order.
/// [`Error::NoValue`] at or above the limiting effectiveness, or for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_cmax_mixed_ntu;
///
/// let ntu = crossflow_cmax_mixed_ntu(0.5_f64, 0.5).unwrap();
/// let expected = -(1.0 + 0.75_f64.ln() / 0.5).ln();
/// assert!((ntu - expected).abs() <= 256.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
/// - [`crate::crossflow_cmax_mixed_effectiveness`]: forward relation.
/// - [`crate::crossflow_cmin_mixed_ntu`]: other stream mixed.
///
/// # References
///
/// - Method: `docs/methods/crossflow_mixed.md#crossflow_cmax_mixed_ntu`.
/// - Kind: published.
/// - Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_cmax_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error> {
    check_effectiveness(effectiveness)?;
    check_capacity_ratio(cr)?;
    if effectiveness == T::ZERO {
        return value(T::ZERO);
    }
    let a = if cr == T::ZERO {
        effectiveness
    } else {
        -(-(cr * effectiveness)).ln_1p() / cr
    };
    if a >= T::ONE {
        return Err(above_largest());
    }
    value(-(-a).ln_1p())
}

/// NTU of crossflow with the Cmin stream mixed, from effectiveness.
///
/// `-ln(1 - b) / Cr`, where `b = -Cr ln(1 - effectiveness)`, with limit
/// `-ln(1 - effectiveness)` at `Cr = 0`. `effectiveness` and `cr` must be finite
/// in `[0, 1]`. A finite NTU requires `effectiveness < 1` and `b < 1`.
///
/// # Usage
///
/// Use to size crossflow with only the smaller-capacity stream mixed; use
/// [`crate::crossflow_cmin_mixed_effectiveness`] when NTU is known.
/// `effectiveness = Q / (Cmin (Th,in - Tc,in))` and `cr = Cmin / Cmax` are finite
/// in `[0, 1]`; both inputs and the returned `NTU = UA / Cmin` have no unit.
/// For positive `cr`, effectiveness must be below `1 - exp(-1 / cr)`;
/// at `cr = 0` it must be below 1. Do not swap the mixed stream or assume every
/// effectiveness below 1 is attainable.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`). For `f32`, when `Cr * w`
/// rounds to 1, it computes in `f64` and rounds once to `f32`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs or inputs outside `[0, 1]`,
/// checked as `effectiveness`, then `cr`. [`Error::NoValue`] at effectiveness 1,
/// at or above the positive-`cr` limit `1 - exp(-1 / cr)`, or for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_cmin_mixed_ntu;
///
/// let ntu = crossflow_cmin_mixed_ntu(0.5_f64, 0.5).unwrap();
/// let expected = -(1.0 + 0.5 * 0.5_f64.ln()).ln() / 0.5;
/// assert!((ntu - expected).abs() <= 256.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
/// - [`crate::crossflow_cmin_mixed_effectiveness`]: forward relation.
/// - [`crate::crossflow_cmax_mixed_ntu`]: other stream mixed.
///
/// # References
///
/// - Method: `docs/methods/crossflow_mixed.md#crossflow_cmin_mixed_ntu`.
/// - Kind: published.
/// - Lienhard IV, J. H., Lienhard V, J. H. (2024), A Heat Transfer Textbook; locator: Table 3.1, p. 125 (PDF page 139); read directly.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_cmin_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error> {
    check_effectiveness(effectiveness)?;
    check_capacity_ratio(cr)?;
    if effectiveness == T::ZERO {
        return value(T::ZERO);
    }
    if effectiveness == T::ONE {
        return Err(above_largest());
    }
    if cr == T::ZERO {
        return value(-(-effectiveness).ln_1p());
    }
    // `b = -(cr * ln_1p(-v))` in the module doc. Near the limit this product
    // rounds to 1 while the exact value is still below 1 (a finite NTU).
    let w = -(-effectiveness).ln_1p();
    let b = cr * w;
    if b >= T::ONE && T::MANTISSA_DIGITS == 24 {
        // f32 has lost the gap. The same inputs in f64 still have it, or show
        // that the value really is past the limit.
        return crossflow_cmin_mixed_ntu(effectiveness.to_f64(), cr.to_f64()).map(T::from_f64);
    }
    if b >= T::ONE {
        return ntu_when_rounded_product_is_one(cr.to_f64(), w.to_f64()).map(T::from_f64);
    }
    value(-(-b).ln_1p() / cr)
}

/// Error-free product `hi + lo = a * b` (Dekker), for a gap `1 - cr * w` that
/// the rounded product has lost.
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let hi = a * b;
    // 2^27 + 1 splits a binary64 significand into two 26-bit pieces.
    let s = 134_217_729.0;
    let ca = s * a;
    let a_hi = ca - (ca - a);
    let a_lo = a - a_hi;
    let cb = s * b;
    let b_hi = cb - (cb - b);
    let b_lo = b - b_hi;
    let lo = a_lo * b_lo - (((hi - a_hi * b_hi) - a_lo * b_hi) - a_hi * b_lo);
    (hi, lo)
}

/// NTU when `cr * w` rounds to at least 1, with `w = -ln(1 - effectiveness)`.
///
/// The module-doc test `b >= 1` is the exact test. The rounded product can sit
/// on 1 while `1 - cr * w` is still a fraction of an ulp, which is a finite root.
fn ntu_when_rounded_product_is_one(cr: f64, w: f64) -> Result<f64, Error> {
    let (hi, lo) = two_prod(cr, w);
    let gap = (1.0 - hi) - lo;
    if gap > 0.0 {
        return value(-<f64 as Float>::ln(gap) / cr);
    }
    if gap == 0.0 {
        // `ln(1 - effectiveness)` rounded onto `-1/cr`, so the product carries
        // no residual. `1 - exp(-cr NTU)` first rounds to 1 when
        // `exp(-cr NTU)` is half an ulp of 1; that NTU is the forward saturation
        // of this same formula and lies inside the condition bound of the root.
        let half_ulp = <f64 as Float>::EPSILON * <f64 as Float>::HALF;
        return value(-<f64 as Float>::ln(half_ulp) / cr);
    }
    Err(above_largest())
}

/// Both-mixed maximum [NTU, effectiveness], for finite `cr` in `[0, 1]`.
///
/// # Usage
///
/// Supply the dimensionless capacity ratio `cr = Cmin / Cmax` in `(0, 1]`.
/// The returned pair locates the maximum before effectiveness decreases with NTU.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
/// Invalid `cr`: [`Error::InvalidInput`]; zero `cr`: [`Error::NoValue`].
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_mixed::{
///     crossflow_both_mixed_effectiveness, crossflow_both_mixed_peak,
/// };
/// let [ntu, peak] = crossflow_both_mixed_peak(0.5_f64)?;
/// assert!(ntu > 0.0);
/// assert_eq!(crossflow_both_mixed_effectiveness(ntu, 0.5)?, peak);
/// # Ok::<(), ricemath_ht_hx::Error>(())
/// ```
///
/// # See also
///
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
///
/// [`crossflow_both_mixed_effectiveness`] evaluates the forward relation;
/// [`crossflow_both_mixed_ntu`] selects the rising branch below this peak.
///
/// # References
///
/// - Method: `docs/methods/crossflow_mixed.md#crossflow_both_mixed_peak`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_both_mixed_peak<T: Float>(cr: T) -> Result<[T; 2], Error> {
    check_capacity_ratio(cr)?;
    if cr == T::ZERO {
        return Err(above_largest());
    }
    let derivative = |n: T| peak_condition(n, cr);
    let n = solve_monotone(derivative, T::ONE, T::TWO, Grow::Up, T::ZERO)?;
    Ok([value(n)?, crossflow_both_mixed_effectiveness(n, cr)?])
}

/// The log of the condition that the peak solves: it is zero where the effectiveness has its
/// maximum with respect to `ntu`. It is also the equation that gives the derivative of the peak.
pub(crate) fn peak_condition<T: Float>(n: T, cr: T) -> Result<T, Error> {
    let t = cr * n;
    let h1 = if t < T::ONE / T::from_f64(8.0) {
        let t2 = t * t;
        let f = T::from_f64;
        ((((f(9.0 / 47_900_160.0) * t2 - f(7.0 / 1_209_600.0)) * t2 + f(5.0 / 30_240.0)) * t2
            - f(3.0 / 720.0))
            * t2)
            + f(1.0 / 12.0)
    } else {
        let a = -(-t).exp_m1();
        (T::ONE / t) * (T::ONE / t) - (-t).exp() / (a * a)
    };
    value(cr.ln() + T::HALF * h1.ln() + n * T::HALF + (-(-n).exp_m1()).ln())
}

/// Rising-branch NTU for finite inputs in `[0, 1]`; at `cr = 0`, `-ln(1-e)`.
///
/// # Usage
///
/// Supply dimensionless effectiveness and `cr = Cmin / Cmax`. For positive `cr`,
/// effectiveness must be below the peak; the result selects the lower NTU solution.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
/// [`Error::InvalidInput`] in argument order; [`Error::NoValue`] at/above the peak.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu;
/// assert_eq!(crossflow_both_mixed_ntu(0.0_f64, 0.5)?, 0.0);
/// assert!(crossflow_both_mixed_ntu(0.2_f64, 0.5)? > 0.0);
/// # Ok::<(), ricemath_ht_hx::Error>(())
/// ```
///
/// # See also
///
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
///
/// [`crossflow_both_mixed_peak`] gives the upper effectiveness bound;
/// [`crossflow_both_mixed_effectiveness`] evaluates either NTU branch.
///
/// # References
///
/// - Method: `docs/methods/crossflow_mixed.md#crossflow_both_mixed_ntu`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_both_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error> {
    check_effectiveness(effectiveness)?;
    check_capacity_ratio(cr)?;
    if cr == T::ZERO || effectiveness == T::ZERO {
        return value(-(-effectiveness).ln_1p());
    }
    let [n, e] = crossflow_both_mixed_peak(cr)?;
    if effectiveness >= e {
        return Err(above_largest());
    }
    let f = |n| crossflow_both_mixed_effectiveness(n, cr);
    value(solve_monotone(f, T::ZERO, n, Grow::No, effectiveness)?)
}

#[rustfmt::skip]
#[path = "generated/crossflow_mixed.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutant_tests {
    use super::*;

    #[test]
    fn two_prod_is_error_free() {
        let cases = [
            (0.1, 0.3),
            (0.7, 1.0 / 0.7),
            (1.0e10 + 0.123, 3.7e-3),
            (-0.3, 0.9),
            (123_456.789, 0.000_321),
            (0.5, 2.0),
            (1.0 / 3.0, 3.0),
        ];
        for (a, b) in cases {
            let (hi, lo) = two_prod(a, b);
            assert_eq!(hi, a * b);
            assert_eq!(lo, libm::fma(a, b, -hi), "a={a} b={b}");
        }
    }

    #[test]
    fn rounded_product_one_branches() {
        // gap == 0: cr = w = 1.
        let r = ntu_when_rounded_product_is_one(1.0, 1.0).unwrap();
        assert_eq!(r, -libm::log(f64::EPSILON * 0.5));
        let r = ntu_when_rounded_product_is_one(0.5, 1.0).unwrap();
        assert_eq!(r, -libm::log(0.5) / 0.5);
        // gap > 0 with exact product below 1.
        let w = 2.0 - 2.0 * f64::EPSILON;
        let r = ntu_when_rounded_product_is_one(0.5, w).unwrap();
        assert_eq!(r, -libm::log(f64::EPSILON) / 0.5);
        // gap > 0 only through the low part.
        let cr = 0.7;
        let w = 1.0 / cr;
        let (hi, lo) = two_prod(cr, w);
        let gap = (1.0 - hi) - lo;
        match ntu_when_rounded_product_is_one(cr, w) {
            Ok(v) => {
                assert!(gap >= 0.0);
                let expected = if gap > 0.0 {
                    -libm::log(gap) / cr
                } else {
                    -libm::log(f64::EPSILON * 0.5) / cr
                };
                assert_eq!(v, expected);
            }
            Err(_) => assert!(gap < 0.0),
        }
        // gap < 0: product above 1.
        assert!(ntu_when_rounded_product_is_one(0.5, 2.0 + 4.0 * f64::EPSILON).is_err());
        assert!(ntu_when_rounded_product_is_one(0.1, 10.0).is_err());
    }
}
