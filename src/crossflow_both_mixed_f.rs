//! The LMTD correction factor `F` of crossflow with both fluids mixed.
//!
//! Spec: `spec/crossflow_both_mixed_f.yaml`. Replay and property tests:
//! `tests/crossflow_both_mixed_f.rs`.
//!
//! ```text
//! pub fn crossflow_both_mixed_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>
//! ```
//!
//! Derivation in short form. For constant `U` and constant heat capacity rates, the
//! energy balance over a mixed cross-section of each fluid gives the effectiveness
//! `eps(NTU, Cr) = 1 / (1 / (1 - e^-NTU) + Cr / (1 - e^(-Cr NTU)) - 1 / NTU)`
//! (implemented by [`crate::crossflow_mixed::crossflow_both_mixed_effectiveness`]); the counterflow balance
//! gives `NTU_c = ln((1 - Cr v) / (1 - v)) / (1 - Cr)` (`v / (1 - v)` at `Cr = 1`). The LMTD
//! correction factor is the ratio of the NTU values at the same `v` and `Cr`:
//! `F = NTU_c / NTU_both_mixed`. The NTU is the rising-branch root of `eps`
//! ([`crate::crossflow_mixed::crossflow_both_mixed_ntu`]); `eps` has a maximum below 1,
//! so a `v` above it has no value. No fitted constant is used.
//!
//! Method: `p` and `r` are checked first (`p` in `[0, 1]`, `r >= 0`). `p == 0`: 1.
//! `r <= 1`: `v = p`, `cr = r`; else `v = p r`, `cr = 1 / r`. `v >= 1`: `NoValue`.
//! Then `F = counterflow_ntu(v, cr) / crossflow_both_mixed_ntu(v, cr)`.

use crate::crossflow_mixed::crossflow_both_mixed_ntu;
use crate::error::{Error, check_non_negative, value};
use crate::float::Float;
use crate::flow_inverse::counterflow_ntu;

/// The LMTD correction factor `F` for crossflow with both fluids mixed, from `P` and `R`.
///
/// `R <= 1`: `v = P`, `cr = R`. `R > 1`: `v = P R`, `cr = 1 / R`. Then
/// `F = NTU_counterflow(v, cr) / NTU_both_mixed(v, cr)`; `P = 0` gives 1.
///
/// # Usage
///
/// `p` (dimensionless temperature effectiveness) is finite and in `[0, 1]`. `r`
/// (dimensionless capacity-rate ratio) is finite and at least 0. The result is
/// dimensionless. The plain call is `crossflow_both_mixed_correction_factor(p, r)`;
/// there are no options.
///
/// f32 rule: computes in the caller's number type; no step goes through `f64`.
///
/// Citation: crossflow with both fluids mixed, effectiveness-NTU method derived from the
/// energy balances; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"` or `"r"` outside its domain, checked in that order.
/// [`Error::NoValue`] when `v` is at or above 1, or above the peak effectiveness of the
/// arrangement (no NTU exists).
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor;
/// let f = crossflow_both_mixed_correction_factor(0.3_f64, 0.5).unwrap();
/// assert!(f > 0.0 && f <= 1.0);
/// ```
///
/// # See also
///
/// - Read more: [logarithmic mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
/// - [`crate::crossflow_mixed::crossflow_both_mixed_ntu`]: the NTU on the rising branch.
/// - [`crate::correction::correction_factor`]: other arrangements.
///
/// # References
///
/// - Method: `docs/methods/crossflow_both_mixed_f.md#crossflow_both_mixed_correction_factor`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
pub fn crossflow_both_mixed_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error> {
    if !(p.is_finite() && p >= T::ZERO && p <= T::ONE) {
        return Err(Error::InvalidInput {
            name: "p",
            reason: "must be finite and in [0, 1]",
        });
    }
    check_non_negative("r", r)?;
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
    let ntu_b = crossflow_both_mixed_ntu(v, cr)?;
    value(ntu_c / ntu_b)
}

#[rustfmt::skip]
#[path = "generated/crossflow_both_mixed_f.rs"]
mod forms;
pub use forms::*;
