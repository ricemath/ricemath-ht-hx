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
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`flow`] is written. Each other function module holds the description of
//! the functions that a row writes; functions are called by their module path, for example
//! `ricemath_ht_hx::flow::counterflow_effectiveness`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_ht_hx::{counterflow_effectiveness, parallel_flow_effectiveness};
//! // Balanced counterflow (Cr = 1): eps = NTU / (1 + NTU).
//! assert_eq!(counterflow_effectiveness(3.0_f64, 1.0).unwrap(), 0.75);
//! // Parallel flow can not pass 1 / (1 + Cr).
//! let e = parallel_flow_effectiveness(50.0_f64, 1.0).unwrap();
//! assert!((e - 0.5).abs() < 1e-15);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod arrangement;
mod error;
mod float;
mod solve;

pub mod correction;
pub mod crossflow_inverse;
pub mod crossflow_mixed;
pub mod crossflow_unmixed;
pub mod flow;
pub mod flow_inverse;
pub mod lmtd;
pub mod rating;
pub mod shell_tube;

pub use arrangement::{Arrangement, Rating};
pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use flow::{
    counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
