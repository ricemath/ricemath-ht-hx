//! Temperature-derived P/R, corrected mean difference, and UA validation.
use ricemath_ht_hx::lmtd::{mean_temperature_difference, p_and_r, ua_from_temperatures};
use ricemath_ht_hx::{Arrangement, Error, Float, rate};

#[test]
fn equal_capacity_temperatures() {
    assert_eq!(p_and_r(20.0_f64, 40.0, 100.0, 80.0), Ok([0.25, 1.0]));
    assert_eq!(mean_temperature_difference(Arrangement::Counterflow, 100.0_f64, 80.0, 20.0, 40.0), Ok(60.0));
    assert_eq!(ua_from_temperatures(Arrangement::Counterflow, 100.0_f64, 80.0, 20.0, 40.0, 120.0), Ok(2.0));
}
