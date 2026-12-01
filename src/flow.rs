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
/// # Errors
///
/// [`Error::InvalidInput`] `"ntu"` or `"cr"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::flow::counterflow_effectiveness;
/// assert_eq!(counterflow_effectiveness(1.0_f64, 1.0).unwrap(), 0.5);
/// // Cr = 0.5, NTU = 2: (1 - e^-1) / (1 - 0.5 e^-1) = 0.7746...
/// let e = counterflow_effectiveness(2.0_f64, 0.5).unwrap();
/// assert!((e - 0.774_600_326_439_435_9).abs() < 1e-15);
/// ```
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
/// # Errors
///
/// [`Error::InvalidInput`] `"ntu"` or `"cr"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::flow::parallel_flow_effectiveness;
/// // Cr = 1: (1 - e^(-2 NTU)) / 2.
/// let e = parallel_flow_effectiveness(1.0_f64, 1.0).unwrap();
/// assert!((e - 0.432_332_358_381_693_6).abs() < 1e-15);
/// ```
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
/// # Errors
///
/// [`Error::InvalidInput`] `"ntu"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_ht_hx::flow::phase_change_effectiveness;
/// let e = phase_change_effectiveness(1e-10_f64).unwrap();
/// assert!((e - 9.999_999_999_5e-11).abs() < 1e-25);
/// ```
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
