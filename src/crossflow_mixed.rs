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
//! NTU (it has a maximum). [`crossflow_both_mixed_peak`] locates the maximum;
//! [`crossflow_both_mixed_ntu`] inverts only the rising branch below it.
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

/// Effectiveness of crossflow with the Cmax stream mixed.
///
/// `(1 - exp(-Cr (1 - exp(-NTU)))) / Cr`, with limit `1 - exp(-NTU)` at
/// `Cr = 0`. `ntu` must be finite and nonnegative; `cr` must be finite in `[0, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `ntu` or `cr`, checked in that order.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::crossflow_mixed::crossflow_cmax_mixed_effectiveness;
/// assert_eq!(crossflow_cmax_mixed_effectiveness(0.0_f64, 0.5), Ok(0.0));
/// ```
pub fn crossflow_cmax_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    let a = -(-ntu).exp_m1();
    if cr == T::ZERO {
        return value(a);
    }
    value(-(-(cr * a)).exp_m1() / cr)
}

/// Effectiveness of crossflow with the Cmin stream mixed.
///
/// `1 - exp(-(1 - exp(-Cr NTU)) / Cr)`, with limit `1 - exp(-NTU)` at
/// `Cr = 0`. `ntu` must be finite and nonnegative; `cr` must be finite in `[0, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `ntu` or `cr`, checked in that order.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::crossflow_mixed::crossflow_cmin_mixed_effectiveness;
/// assert_eq!(crossflow_cmin_mixed_effectiveness(0.0_f64, 0.5), Ok(0.0));
/// ```
pub fn crossflow_cmin_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    if cr == T::ZERO {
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
/// For positive `Cr`, effectiveness has a maximum; [`crossflow_both_mixed_ntu`]
/// selects the rising branch below that peak.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `ntu` or `cr`, checked in that order.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_effectiveness;
/// let e = crossflow_both_mixed_effectiveness(1e-9_f64, 0.5).unwrap();
/// assert!((e - 1e-9).abs() < 1e-17);
/// ```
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
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `effectiveness` or `cr`, checked in that order.
/// [`Error::NoValue`] at or above the limiting effectiveness, or for a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::crossflow_mixed::crossflow_cmax_mixed_ntu;
/// assert_eq!(crossflow_cmax_mixed_ntu(0.0_f64, 0.5), Ok(0.0));
/// ```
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
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `effectiveness` or `cr`, checked in that order.
/// [`Error::NoValue`] at or above the limiting effectiveness, or for a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::crossflow_mixed::crossflow_cmin_mixed_ntu;
/// assert_eq!(crossflow_cmin_mixed_ntu(0.0_f64, 0.5), Ok(0.0));
/// ```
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

/// NTU and effectiveness at the maximum of both-mixed crossflow, in that order.
///
/// `cr` must be finite in `[0, 1]`. The peak solves the zero of the derivative
/// of the reciprocal effectiveness, using the Bernoulli derivative near zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `cr`; [`Error::NoValue`] at `cr = 0`
/// (the maximum is approached only at infinite NTU) or a nonfinite result.
/// [`Error::NoConvergence`] if the bracket solver reaches its iteration limit.
pub fn crossflow_both_mixed_peak<T: Float>(cr: T) -> Result<[T; 2], Error> {
    use crate::solve::{Grow, solve_monotone};
    check_capacity_ratio(cr)?;
    if cr == T::ZERO {
        return Err(above_largest());
    }
    // g(N) = cr² h'(cr N) - exp(-N) / (1 - exp(-N))².
    // Equating the positive square roots avoids overflow of exp(N), and
    // underflow of cr². Logarithms preserve subnormal capacity ratios.
    let derivative = |n: T| {
        let t = cr * n;
        let h1 = if t < T::ONE / T::from_f64(8.0) {
            let t2 = t * t;
            (((T::from_f64(9.0) / T::from_f64(47_900_160.0) * t2
                - T::from_f64(7.0) / T::from_f64(1_209_600.0))
                * t2
                + T::from_f64(5.0) / T::from_f64(30_240.0))
                * t2
                - T::from_f64(3.0) / T::from_f64(720.0))
                * t2
                + T::ONE / T::from_f64(12.0)
        } else {
            let a = -(-t).exp_m1();
            (T::ONE / t) * (T::ONE / t) - (-t).exp() / (a * a)
        };
        value(cr.ln() + T::HALF * h1.ln() + n * T::HALF + (-(-n).exp_m1()).ln())
    };
    let n = solve_monotone(derivative, T::ONE, T::TWO, Grow::Up, T::ZERO)?;
    Ok([
        value(n)?,
        value(crossflow_both_mixed_effectiveness(n, cr)?)?,
    ])
}

/// NTU on the rising branch of both-mixed crossflow from effectiveness.
///
/// Both inputs must be finite in `[0, 1]`. For positive `cr`, effectiveness
/// must be strictly below the peak. At `cr = 0`, the result is `-ln(1 - e)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid effectiveness or `cr`, in that order.
/// [`Error::NoValue`] at or above the peak (or at effectiveness 1 for `cr = 0`).
/// [`Error::NoConvergence`] if the bracket solver reaches its iteration limit.
pub fn crossflow_both_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error> {
    use crate::solve::{Grow, solve_monotone};
    check_effectiveness(effectiveness)?;
    check_capacity_ratio(cr)?;
    if effectiveness == T::ZERO {
        return value(T::ZERO);
    }
    if cr == T::ZERO {
        return value(-(-effectiveness).ln_1p());
    }
    let [n, e] = crossflow_both_mixed_peak(cr)?;
    if effectiveness >= e {
        return Err(above_largest());
    }
    value(solve_monotone(
        |n| crossflow_both_mixed_effectiveness(n, cr),
        T::ZERO,
        n,
        Grow::No,
        effectiveness,
    )?)
}
