//! The flow arrangement of a heat exchanger, and the result of a rating.
//!
//! Design point C5 (`PLAN.md`). The rating row (`src/rating.rs`) uses both types; they are in
//! the seed so that the fixture helper of the tests can name them now.

/// The flow arrangement of a two-stream heat exchanger.
///
/// For a crossflow exchanger with one fluid mixed, the caller names the mixed stream by its
/// capacity rate: `Cmax` (the larger of the two capacity rates) or `Cmin`. When the two
/// capacity rates are equal, both give the same effectiveness.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Arrangement {
    /// Counterflow (the two streams flow in opposite directions).
    Counterflow,
    /// Parallel flow (cocurrent: the two streams flow in the same direction).
    ParallelFlow,
    /// Shell-and-tube: `shell_passes` equal shells in counterflow series, each shell with 1
    /// shell pass and an even number of tube passes (2, 4, ...).
    ShellTube {
        /// The number of shells (shell passes), at least 1.
        shell_passes: u32,
    },
    /// Crossflow, both fluids unmixed.
    CrossflowUnmixed,
    /// Crossflow, the `Cmax` stream mixed and the `Cmin` stream unmixed.
    CrossflowCmaxMixed,
    /// Crossflow, the `Cmin` stream mixed and the `Cmax` stream unmixed.
    CrossflowCminMixed,
    /// Crossflow, both fluids mixed.
    CrossflowBothMixed,
}

/// The result of a rating: the heat duty and the two outlet temperatures.
///
/// Units follow the inputs (design point C2): with capacity rates in W/K and temperatures in
/// K (or degrees Celsius), the duty is in W and the temperatures are in the unit of the inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rating<T> {
    /// The heat duty: the heat that the hot stream gives to the cold stream per unit time.
    pub duty: T,
    /// The outlet temperature of the hot stream.
    pub t_hot_out: T,
    /// The outlet temperature of the cold stream.
    pub t_cold_out: T,
}

#[cfg(test)]
mod tests {
    use super::{Arrangement, Rating};

    #[test]
    fn types() {
        assert_ne!(Arrangement::Counterflow, Arrangement::ParallelFlow);
        assert_eq!(
            Arrangement::ShellTube { shell_passes: 2 },
            Arrangement::ShellTube { shell_passes: 2 }
        );
        let r = Rating {
            duty: 1.0_f64,
            t_hot_out: 2.0,
            t_cold_out: 3.0,
        };
        assert_eq!(r.duty + r.t_hot_out, r.t_cold_out);
    }
}
