//! The effectiveness of counterflow and parallel-flow exchangers, and of any exchanger at
//! `Cr = 0` (one stream changes phase).
//!
//! Row: seed. Spec: `spec/flow.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `counterflow_effectiveness`, `parallel_flow_effectiveness` and
//! `phase_change_effectiveness`.
//!
//! With `d = 1 - Cr`:
//!
//! ```text
//! counterflow:   eps = (1 - exp(-NTU d)) / (1 - Cr exp(-NTU d))   = -e / (d - Cr e),
//!                                     e = exp_m1(-(NTU d));       Cr = 1: NTU / (1 + NTU)
//! parallel flow: eps = (1 - exp(-NTU (1 + Cr))) / (1 + Cr)        = -exp_m1(-(NTU s)) / s,
//!                                                                   s = 1 + Cr
//! Cr = 0:        eps = 1 - exp(-NTU)                              = -exp_m1(-NTU)
//! ```
//!
//! The forms with `exp_m1` keep their accuracy at a small NTU and at `Cr` near 1: the textbook
//! form cancels there (design point C7 of `PLAN.md`). The counterflow form has no 0/0 at
//! `Cr` near 1: its denominator `d - Cr e` is a sum of two values that are not negative.

use crate::Arrangement;
use crate::error::{Error, check_capacity_ratio, check_finite, check_ntu, value};
use crate::float::Float;
use crate::rating::rate;

/// The effectiveness of a counterflow exchanger.
///
/// `ntu` is the number of transfer units `UA / Cmin` (finite, at least 0) and `cr` the
/// capacity rate ratio `Cmin / Cmax` (finite, at least 0 and at most 1). The result is
/// `(1 - exp(-NTU (1 - Cr))) / (1 - Cr exp(-NTU (1 - Cr)))`, and `NTU / (1 + NTU)` at
/// `Cr = 1`, computed with `exp_m1` (module doc).
///
/// # Usage
///
/// Use for streams flowing in opposite directions; use
/// [`crate::parallel_flow_effectiveness`] for streams flowing in the same direction.
/// `ntu = UA / Cmin` is finite and nonnegative; `cr = Cmin / Cmax` is finite in
/// `[0, 1]`. Both inputs and the returned effectiveness have no unit.
/// Use the same units for `UA` and capacity rates; do not supply `Cmax / Cmin`.
/// Equal capacity rates (`cr = 1`) and `ntu = 0` are valid.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ntu"` or `"cr"` for an input outside its domain.
///
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::counterflow_effectiveness;
///
/// // UA / Cmin = 3, with equal capacity rates.
/// assert_eq!(counterflow_effectiveness(3.0_f64, 1.0).unwrap(), 0.75);
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`crate::counterflow_ntu`]: inverse relation.
/// - [`crate::parallel_flow_effectiveness`]: same-direction flow.
/// - [`crate::phase_change_effectiveness`]: zero capacity ratio.
///
/// # References
///
/// - Method: `docs/methods/flow.md#counterflow_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn counterflow_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    let d = T::ONE - cr;
    if d == T::ZERO {
        return value(ntu / (T::ONE + ntu));
    }
    let e = (-(ntu * d)).exp_m1();
    value(-e / (d - cr * e))
}

/// The effectiveness of a parallel-flow (cocurrent) exchanger.
///
/// `(1 - exp(-NTU (1 + Cr))) / (1 + Cr)`, computed as `-exp_m1(-(NTU s)) / s` with
/// `s = 1 + Cr`. Inputs as [`counterflow_effectiveness`]. The largest value, at an infinite
/// NTU, is `1 / (1 + Cr)`.
///
/// # Usage
///
/// Use for streams flowing in the same direction; use
/// [`crate::counterflow_effectiveness`] for streams flowing in opposite directions.
/// `ntu = UA / Cmin` is finite and nonnegative; `cr = Cmin / Cmax` is finite in
/// `[0, 1]`. Both inputs and the returned effectiveness have no unit.
/// Use consistent units for `UA` and capacity rates; the effectiveness limit is
/// `1 / (1 + cr)`, so do not assume it approaches 1 for positive `cr`.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ntu"` or `"cr"` for an input outside its domain.
///
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::parallel_flow_effectiveness;
///
/// let e = parallel_flow_effectiveness(2.0_f64, 0.5).unwrap();
/// let expected = (1.0 - (-3.0_f64).exp()) / 1.5;
/// assert!((e - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`crate::parallel_flow_ntu`]: inverse relation.
/// - [`crate::counterflow_effectiveness`]: opposite-direction flow.
///
/// # References
///
/// - Method: `docs/methods/flow.md#parallel_flow_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn parallel_flow_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    let s = T::ONE + cr;
    value(-(-(ntu * s)).exp_m1() / s)
}

/// The effectiveness of any exchanger at `Cr = 0`: one stream has an infinite capacity rate
/// (a condenser or an evaporator), so its temperature does not change.
///
/// `1 - exp(-NTU)`, computed as `-exp_m1(-NTU)`. `ntu` as in [`counterflow_effectiveness`].
///
/// # Usage
///
/// Use for a condenser or evaporator with `Cr = 0`, where one stream stays at
/// constant temperature; use [`crate::counterflow_effectiveness`] for finite
/// capacity rates in counterflow. `ntu = UA / Cmin` is finite and nonnegative.
/// The input and returned effectiveness are dimensionless; use consistent units
/// for `UA` and `Cmin`. Zero NTU gives zero effectiveness; do not use this
/// relation for a nonzero capacity rate ratio.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ntu"` for an input outside its domain.
///
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::phase_change_effectiveness;
///
/// let e = phase_change_effectiveness(2.0_f64).unwrap();
/// let expected = 1.0 - (-2.0_f64).exp();
/// assert!((e - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`crate::phase_change_ntu`]: inverse relation.
/// - [`crate::counterflow_effectiveness`]: nonzero capacity ratio in counterflow.
///
/// # References
///
/// - Method: `docs/methods/flow.md#phase_change_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn phase_change_effectiveness<T: Float>(ntu: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    value(-(-ntu).exp_m1())
}

/// `phi(s) = -exp_m1(-s) / s` for `s >= 0`, with `phi(0) = 1`.
fn phi<T: Float>(s: T) -> T {
    if s == T::ZERO {
        T::ONE
    } else {
        -(-s).exp_m1() / s
    }
}

/// Hot and cold stream temperatures `[t_hot, t_cold]` at the fraction `z` of the area of a
/// counterflow exchanger; `z = 0` is the hot inlet. Anchored at the end of larger difference.
///
/// # Usage
///
/// Use for inside temperatures (pinch, wall checks) after [`crate::rating::rate`] rates the
/// outlets. Use one unit system for temperatures and capacity rates; `z` has no unit.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// The errors of [`crate::rating::rate`] in its order, then [`Error::InvalidInput`] `"z"`
/// if `z` is not finite or not in `[0, 1]`. [`Error::NoValue`] for a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::flow::counterflow_temperatures_at;
///
/// let [h, c] = counterflow_temperatures_at(100.0_f64, 20.0, 1.0, 1.0, 3.0, 0.0).unwrap();
/// assert_eq!(h, 100.0);
/// assert!((c - 80.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`parallel_flow_temperatures_at`]: same-direction flow.
///
/// # References
///
/// - Method: `docs/methods/flow.md#counterflow_temperatures_at`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
pub fn counterflow_temperatures_at<T: Float>(
    t_hot_in: T,
    t_cold_in: T,
    c_hot: T,
    c_cold: T,
    ua: T,
    z: T,
) -> Result<[T; 2], Error> {
    let r = rate(
        Arrangement::Counterflow,
        t_hot_in,
        t_cold_in,
        c_hot,
        c_cold,
        ua,
    )?;
    check_finite("z", z)?;
    if z < T::ZERO || z > T::ONE {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must be in [0, 1]",
        });
    }
    let a = ua * (T::ONE / c_hot - T::ONE / c_cold);
    if a >= T::ZERO {
        let q = (t_hot_in - r.t_cold_out) * ua * z * phi(a * z);
        Ok([
            value(t_hot_in - q / c_hot)?,
            value(r.t_cold_out - q / c_cold)?,
        ])
    } else {
        let w = T::ONE - z;
        let q = (r.t_hot_out - t_cold_in) * ua * w * phi(-a * w);
        Ok([
            value(r.t_hot_out + q / c_hot)?,
            value(t_cold_in + q / c_cold)?,
        ])
    }
}

/// Hot and cold stream temperatures `[t_hot, t_cold]` at the fraction `z` of the area of a
/// parallel-flow exchanger; `z = 0` is the common inlet end.
///
/// # Usage
///
/// As [`counterflow_temperatures_at`], for streams flowing in the same direction.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// The errors of [`crate::rating::rate`] in its order, then [`Error::InvalidInput`] `"z"`
/// if `z` is not finite or not in `[0, 1]`. [`Error::NoValue`] for a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::flow::parallel_flow_temperatures_at;
///
/// let [h, c] = parallel_flow_temperatures_at(100.0_f64, 20.0, 1.0, 1.0, 0.0, 1.0).unwrap();
/// assert_eq!((h, c), (100.0, 20.0));
/// ```
///
/// # See also
///
/// - Read more: [effectiveness–NTU method](https://en.wikipedia.org/wiki/NTU_method).
/// - [`counterflow_temperatures_at`]: opposite-direction flow.
///
/// # References
///
/// - Method: `docs/methods/flow.md#parallel_flow_temperatures_at`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: derivation not yet written in the section; no source read (read: none).
pub fn parallel_flow_temperatures_at<T: Float>(
    t_hot_in: T,
    t_cold_in: T,
    c_hot: T,
    c_cold: T,
    ua: T,
    z: T,
) -> Result<[T; 2], Error> {
    rate(
        Arrangement::ParallelFlow,
        t_hot_in,
        t_cold_in,
        c_hot,
        c_cold,
        ua,
    )?;
    check_finite("z", z)?;
    if z < T::ZERO || z > T::ONE {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must be in [0, 1]",
        });
    }
    let b = ua * (T::ONE / c_hot + T::ONE / c_cold);
    let q = (t_hot_in - t_cold_in) * ua * z * phi(b * z);
    Ok([value(t_hot_in - q / c_hot)?, value(t_cold_in + q / c_cold)?])
}

#[cfg(test)]
mod tests {
    use super::{
        counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness,
    };
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn zero_ntu_and_zero_cr() {
        for c in [0.0_f64, 0.5, 1.0] {
            assert_eq!(counterflow_effectiveness(0.0, c), Ok(0.0));
            assert_eq!(parallel_flow_effectiveness(0.0, c), Ok(0.0));
        }
        for n in [1e-9_f64, 0.3, 2.0, 40.0] {
            let p = phase_change_effectiveness(n).unwrap();
            assert_eq!(counterflow_effectiveness(n, 0.0), Ok(p));
            assert_eq!(parallel_flow_effectiveness(n, 0.0), Ok(p));
        }
    }

    #[test]
    fn large_ntu_and_errors() {
        assert_eq!(counterflow_effectiveness(f64::MAX, 0.5), Ok(1.0));
        assert_eq!(counterflow_effectiveness(f32::MAX, 1.0), Ok(1.0));
        let e = parallel_flow_effectiveness(f64::MAX, 1.0).unwrap();
        assert!(Float::abs(e - 0.5) <= f64::EPSILON);
        assert!(matches!(
            counterflow_effectiveness(-1.0_f64, 0.5),
            Err(Error::InvalidInput { name: "ntu", .. })
        ));
        assert!(matches!(
            parallel_flow_effectiveness(1.0_f32, 1.5),
            Err(Error::InvalidInput { name: "cr", .. })
        ));
        assert!(phase_change_effectiveness(f64::NAN).is_err());
    }
}
