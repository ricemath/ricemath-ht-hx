//! The warning and the error that the guide on numbers with an uncertainty shows.

use ricemath_ht_hx::counterflow_effectiveness;
use ricemath_ht_hx::uncertain::Measured;
use ricemath_ht_hx::uncertain_part3::counterflow_effectiveness_u;

#[test]
fn guide_value_equals_plain_and_a_small_ntu_warns() {
    // Given a measured ntu, when called, then the value has the plain bits; near 0 it warns.
    let plain = counterflow_effectiveness(2.0_f64, 0.5).unwrap();
    let u = counterflow_effectiveness_u(
        Measured::new(2.0_f64, 0.01).unwrap(),
        Measured::exact(0.5_f64),
    );
    let u = u.unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.warning.is_none());
    let w = counterflow_effectiveness_u(
        Measured::new(0.01_f64, 0.01).unwrap(),
        Measured::exact(0.5_f64),
    );
    assert_eq!(w.unwrap().warning.unwrap().input, "ntu");
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
}
