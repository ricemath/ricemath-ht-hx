//! The measured-value types are the shared ones of `ricemath-core`: a shared value goes into a
//! `_u` function with no conversion, and `Measured::from_fraction` gives an exact input.
use num_core::Fraction;
use num_core::measured::Measured as SharedMeasured;
use ricemath_ht_hx::uncertain::{Measured, UncertainError};
use ricemath_ht_hx::uncertain_calls::phase_change_ntu_u;

#[test]
fn shared_value_goes_into_a_u_function() {
    let shared: SharedMeasured<f64> = SharedMeasured::new(0.5, 0.01).unwrap();
    let r = phase_change_ntu_u(shared).unwrap();
    let plain: f64 = ricemath_ht_hx::phase_change_ntu(0.5_f64).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0);
}

#[test]
fn local_path_is_the_shared_type() {
    let local: Measured<f64> = SharedMeasured::exact(1.0);
    assert_eq!(local.std_dev(), 0.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let third = Fraction::new(1, 3).unwrap();
    let m = Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    assert_eq!(m.std_dev(), 0.0);
    let r =
        phase_change_ntu_u(Measured::<f64>::from_fraction(Fraction::new(1, 2).unwrap()).unwrap())
            .unwrap();
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn shared_error_text_is_the_same_through_question_mark() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
