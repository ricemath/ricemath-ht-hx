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

use crate::error::{Error, check_capacity_ratio, check_ntu, value};
use crate::float::Float;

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
/// - [`counterflow_ntu`](crate::counterflow_ntu): inverse relation.
/// - [`parallel_flow_effectiveness`](crate::parallel_flow_effectiveness): same-direction flow.
/// - [`phase_change_effectiveness`](crate::phase_change_effectiveness): zero capacity ratio.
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
/// - [`parallel_flow_ntu`](crate::parallel_flow_ntu): inverse relation.
/// - [`counterflow_effectiveness`](crate::counterflow_effectiveness): opposite-direction flow.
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
/// - [`phase_change_ntu`](crate::phase_change_ntu): inverse relation.
/// - [`counterflow_effectiveness`](crate::counterflow_effectiveness): nonzero capacity ratio in counterflow.
pub fn phase_change_effectiveness<T: Float>(ntu: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    value(-(-ntu).exp_m1())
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
