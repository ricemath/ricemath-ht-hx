//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a negative
    /// NTU, a capacity ratio above 1, or a shell pass count of 0).
    InvalidInput {
        /// The name of the argument (`"ntu"`, `"cr"`, `"effectiveness"`, `"shell_passes"`,
        /// `"dt_a"`, `"dt_b"`, `"t_hot_in"`, `"t_hot_out"`, `"t_cold_in"`, `"t_cold_out"`,
        /// `"p"`, `"r"`, `"c_hot"`, `"c_cold"`, `"ua"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example an
    /// effectiveness that no NTU of the arrangement gives, an end temperature difference
    /// that is not positive, or a result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// The solver of an inverse function did not meet its stop rule within its step limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks a number of transfer units: finite and at least 0 (name `"ntu"`).
pub(crate) fn check_ntu<T: Float>(ntu: T) -> Result<(), Error> {
    check_non_negative("ntu", ntu)
}

/// Checks a capacity rate ratio `Cr = Cmin / Cmax`: finite, at least 0 and at most 1
/// (name `"cr"`).
pub(crate) fn check_capacity_ratio<T: Float>(cr: T) -> Result<(), Error> {
    if cr.is_finite() && cr >= T::ZERO && cr <= T::ONE {
        Ok(())
    } else {
        Err(invalid("cr", "must be finite, at least 0 and at most 1"))
    }
}

/// Checks an effectiveness: finite, at least 0 and at most 1 (name `"effectiveness"`).
#[allow(dead_code)] // The inverse rows of PLAN.md call it.
pub(crate) fn check_effectiveness<T: Float>(effectiveness: T) -> Result<(), Error> {
    if effectiveness.is_finite() && effectiveness >= T::ZERO && effectiveness <= T::ONE {
        Ok(())
    } else {
        Err(invalid(
            "effectiveness",
            "must be finite, at least 0 and at most 1",
        ))
    }
}

/// Checks a count of shell passes: at least 1 (name `"shell_passes"`).
#[allow(dead_code)] // The shell-and-tube rows of PLAN.md call it.
pub(crate) fn check_shell_passes(shell_passes: u32) -> Result<(), Error> {
    if shell_passes >= 1 {
        Ok(())
    } else {
        Err(invalid("shell_passes", "must be at least 1"))
    }
}

/// Checks that `v` is finite (a temperature).
#[allow(dead_code)] // The LMTD and rating rows of PLAN.md call it.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Checks that `v` is finite and greater than 0.
#[allow(dead_code)] // The LMTD and rating rows of PLAN.md call it.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

/// The error of an effectiveness that no NTU of the arrangement gives (at or above the
/// largest effectiveness of the arrangement and capacity ratio).
#[allow(dead_code)] // The inverse rows of PLAN.md call it.
pub(crate) fn above_largest() -> Error {
    Error::NoValue {
        reason: "the effectiveness is at or above the largest value of the arrangement",
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, above_largest, check_capacity_ratio, check_effectiveness, check_finite,
        check_non_negative, check_ntu, check_positive, check_shell_passes, value,
    };

    #[test]
    fn checks() {
        assert_eq!(check_ntu(0.0_f64), Ok(()));
        assert_eq!(check_ntu(-0.0_f32), Ok(()));
        for bad in [-1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_ntu(bad),
                Err(Error::InvalidInput { name: "ntu", .. })
            ));
        }
        assert_eq!(check_capacity_ratio(1.0_f64), Ok(()));
        assert_eq!(check_capacity_ratio(0.0_f32), Ok(()));
        assert!(check_capacity_ratio(1.0_f64 + f64::EPSILON).is_err());
        assert!(matches!(
            check_capacity_ratio(f32::NAN),
            Err(Error::InvalidInput { name: "cr", .. })
        ));
        assert_eq!(check_effectiveness(1.0_f64), Ok(()));
        assert!(matches!(
            check_effectiveness(-0.5_f64),
            Err(Error::InvalidInput {
                name: "effectiveness",
                ..
            })
        ));
        assert_eq!(check_shell_passes(1), Ok(()));
        assert!(check_shell_passes(0).is_err());
        assert_eq!(check_finite("t_hot_in", -273.15_f64), Ok(()));
        assert!(check_finite("t_hot_in", f32::INFINITY).is_err());
        assert_eq!(check_non_negative("ua", 0.0_f64), Ok(()));
        assert!(check_non_negative("ua", -1.0_f64).is_err());
        assert_eq!(check_positive("c_hot", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("c_hot", 0.0_f64),
            Err(Error::InvalidInput { name: "c_hot", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert!(matches!(above_largest(), Error::NoValue { .. }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        extern crate std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "ntu",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input ntu: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
