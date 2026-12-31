//! Heat exchanger relations for `f32` and `f64`: effectiveness-NTU, LMTD and its correction
//! factor, and rating.
//!
//! The effectiveness `eps` of a two-stream exchanger from the number of transfer units
//! `NTU = UA / Cmin` and the capacity rate ratio `Cr = Cmin / Cmax` (and the NTU from the
//! effectiveness) for counterflow, parallel flow, shell-and-tube with `N` shells (each 1
//! shell pass and 2, 4, ... tube passes), crossflow with both fluids unmixed, one fluid mixed
//! or both fluids mixed, and `Cr = 0` (a condenser or an evaporator); the log mean
//! temperature difference and the correction factor `F` of shell-and-tube exchangers; and the
//! rating of an exchanger from its inlet temperatures, capacity rates and `UA`. Every
//! function returns a value or an [`Error`]. The functions are generic over the sealed trait
//! [`Float`].
//!
//! The crate is unit-neutral: give all temperatures in one unit, and capacity rates, `UA`
//! and duty in one consistent set of units (for example W/K, W/K and W). NTU, `Cr`,
//! effectiveness, `P`, `R` and `F` have no unit.
//!
//! Every function module is written. Each public function is available on its module path,
//! for example `ricemath_ht_hx::flow::counterflow_effectiveness`. The 34 functions of the
//! release 0.1 core and the F/J/X shell extension are re-exported at the crate root, for example
//! [`counterflow_effectiveness`]. The other 17 functions (`series_*`, `*_temperatures_at`,
//! `p_and_r`, `mean_temperature_difference`, `ua_from_temperatures`, `correction_factor`,
//! `ntu`, `size_ua`, `crossflow_unmixed_effectiveness_approx`, `crossflow_both_mixed_peak`
//! `crossflow_both_mixed_ntu` and `batch::p_and_r_batch`) are only on their module path.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios
//! ([`ExactNumber`]).
//! The crate has two dependencies: `libm`, for the elementary functions, and `ricemath-core`,
//! which supplies the shared `Fraction` and measured-value types.
//!
//! ```
//! use ricemath_ht_hx::{counterflow_effectiveness, parallel_flow_effectiveness};
//! // Balanced counterflow (Cr = 1): eps = NTU / (1 + NTU).
//! assert_eq!(counterflow_effectiveness(3.0_f64, 1.0).unwrap(), 0.75);
//! // Parallel flow can not pass 1 / (1 + Cr).
//! let e = parallel_flow_effectiveness(50.0_f64, 1.0).unwrap();
//! assert!((e - 0.5).abs() < 1e-15);
//! ```
//!
//! ```
//! use ricemath_ht_hx::{
//!     Arrangement, Rating, counterflow_lmtd, counterflow_ntu, crossflow_both_mixed_effectiveness,
//!     crossflow_cmax_mixed_effectiveness, crossflow_unmixed_effectiveness, crossflow_unmixed_ntu,
//!     effectiveness, log_mean_temperature_difference, parallel_flow_ntu, rate,
//!     shell_tube_correction_factor, shell_tube_effectiveness, shell_tube_max_p, shell_tube_ntu,
//! };
//!
//! assert_eq!(counterflow_ntu(0.5_f64, 1.0), Ok(1.0));
//! assert_eq!(parallel_flow_ntu(0.0_f64, 0.5), Ok(0.0));
//! assert_eq!(shell_tube_effectiveness(0.0_f64, 0.5, 2).unwrap(), 0.0);
//! assert_eq!(shell_tube_ntu(0.0_f64, 0.5, 2).unwrap(), 0.0);
//! assert_eq!(crossflow_unmixed_effectiveness(0.0_f64, 0.5), Ok(0.0));
//! assert_eq!(crossflow_unmixed_ntu(0.0_f64, 0.5), Ok(0.0));
//! assert_eq!(crossflow_cmax_mixed_effectiveness(0.0_f64, 0.5), Ok(0.0));
//! assert_eq!(crossflow_both_mixed_effectiveness(0.0_f64, 0.0), Ok(0.0));
//! assert_eq!(log_mean_temperature_difference(7.0_f64, 7.0), Ok(7.0));
//! assert_eq!(counterflow_lmtd(100.0_f64, 80.0, 20.0, 40.0), Ok(60.0));
//! assert_eq!(shell_tube_correction_factor(0.0_f64, 2.0, 4).unwrap(), 1.0);
//! assert_eq!(shell_tube_max_p(0.0_f64, 2).unwrap(), 1.0);
//! assert_eq!(
//!     effectiveness(Arrangement::Counterflow, 1.0_f64, 1.0),
//!     Ok(0.5)
//! );
//! let rated: Rating<f64> = rate(Arrangement::Counterflow, 100.0, 20.0, 2.0, 2.0, 2.0)?;
//! assert_eq!(rated.duty, 80.0);
//! # Ok::<(), ricemath_ht_hx::Error>(())
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod arrangement;
mod error;
mod float;
mod number;
mod solve;
pub mod uncertain;
pub mod uncertain_calls;
pub mod uncertain_hx;
pub mod uncertain_part3;

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod correction;
pub mod crossflow_both_mixed_f;
pub mod crossflow_inverse;
pub mod crossflow_mixed;
pub mod crossflow_unmixed;
pub mod flow;
pub mod flow_inverse;
pub mod lmtd;
pub mod rating;
pub mod shell_f_h;
pub mod shell_j_x;
pub mod shell_tube;

pub use arrangement::{Arrangement, Rating};
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Every public function, at the crate root. Names are unique (design point C4).
pub use correction::{
    shell_tube_correction_factor, shell_tube_correction_factor_ratio, shell_tube_max_p,
    shell_tube_max_p_ratio,
};
pub use crossflow_inverse::{crossflow_unmixed_ntu, crossflow_unmixed_ntu_ratio};
pub use crossflow_mixed::{
    crossflow_both_mixed_effectiveness, crossflow_both_mixed_effectiveness_ratio,
    crossflow_cmax_mixed_effectiveness, crossflow_cmax_mixed_effectiveness_ratio,
    crossflow_cmax_mixed_ntu, crossflow_cmax_mixed_ntu_ratio, crossflow_cmin_mixed_effectiveness,
    crossflow_cmin_mixed_effectiveness_ratio, crossflow_cmin_mixed_ntu,
    crossflow_cmin_mixed_ntu_ratio,
};
pub use crossflow_unmixed::{
    crossflow_unmixed_effectiveness, crossflow_unmixed_effectiveness_ratio,
};
pub use flow::{
    counterflow_effectiveness, counterflow_effectiveness_ratio, parallel_flow_effectiveness,
    parallel_flow_effectiveness_ratio, phase_change_effectiveness,
    phase_change_effectiveness_ratio,
};
pub use flow_inverse::{
    counterflow_ntu, counterflow_ntu_ratio, parallel_flow_ntu, parallel_flow_ntu_ratio,
    phase_change_ntu, phase_change_ntu_ratio,
};
pub use lmtd::{
    counterflow_lmtd, counterflow_lmtd_ratio, log_mean_temperature_difference,
    log_mean_temperature_difference_ratio, parallel_flow_lmtd, parallel_flow_lmtd_ratio,
};
pub use rating::{effectiveness, effectiveness_ratio, rate, rate_ratio};
pub use shell_f_h::{
    shell_f_correction_factor, shell_f_correction_factor_ratio, shell_f_ntu1, shell_f_ntu1_ratio,
    shell_f_p, shell_f_p_ratio,
};
pub use shell_j_x::{
    shell_j_correction_factor, shell_j_correction_factor_ratio, shell_j_ntu1, shell_j_ntu1_ratio,
    shell_j_p, shell_j_p_ratio, shell_j2_correction_factor, shell_j2_correction_factor_ratio,
    shell_j2_ntu1, shell_j2_ntu1_ratio, shell_j2_p, shell_j2_p_ratio, shell_x_correction_factor,
    shell_x_correction_factor_ratio, shell_x_ntu1, shell_x_ntu1_ratio, shell_x_p, shell_x_p_ratio,
};
pub use shell_tube::{
    shell_tube_effectiveness, shell_tube_effectiveness_ratio, shell_tube_ntu, shell_tube_ntu_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
