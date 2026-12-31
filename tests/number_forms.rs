//! Generated number forms keep the plain API's native floats and validation.

use ricemath_ht_hx::{
    Error, Fraction, counterflow_effectiveness, counterflow_effectiveness_ratio,
    counterflow_ntu_ratio, effectiveness_ratio, phase_change_ntu_ratio,
    shell_f_correction_factor_ratio,
};

#[test]
fn given_mixed_exact_inputs_when_called_then_rounding_matches_plain_bits() {
    let expected = counterflow_effectiveness(2.0_f64, 1.0 / 3.0).unwrap();
    for actual in [
        counterflow_effectiveness_ratio(2_i32, (1, 3)),
        counterflow_effectiveness_ratio(2_u32, Fraction::new(1, 3).unwrap()),
        counterflow_effectiveness_ratio(2_i64, (1, 3)),
        counterflow_effectiveness_ratio(2_u64, (1, 3)),
        effectiveness_ratio(ricemath_ht_hx::Arrangement::Counterflow, 2_i32, (1, 3)),
    ] {
        assert_eq!(actual.unwrap().to_bits(), expected.to_bits());
    }
}

#[test]
fn given_exact_constant_formula_when_called_then_result_is_a_fraction() {
    let result: Fraction = shell_f_correction_factor_ratio((1, 3), 1_i32).unwrap();
    assert_eq!(result, Fraction::from_int(1));
    assert!(shell_f_correction_factor_ratio(1_i32, 1_u64).is_err());
}

#[test]
fn given_invalid_exact_inputs_when_called_then_argument_errors_are_preserved() {
    for result in [
        counterflow_effectiveness_ratio((1, 0), (1, 2)),
        counterflow_effectiveness_ratio(9_007_199_254_740_993_i64, (1, 2)),
        counterflow_effectiveness_ratio(-1_i32, (1, 2)),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "ntu", .. })
        ));
    }
    assert!(matches!(
        counterflow_effectiveness_ratio(1_i32, (1, 0)),
        Err(Error::InvalidInput { name: "cr", .. })
    ));
    assert!(matches!(
        counterflow_ntu_ratio(1_i32, 1_i32),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        phase_change_ntu_ratio(1_u64),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn given_native_float_forms_when_called_then_the_existing_types_remain() {
    let f32_result: f32 = counterflow_effectiveness(3.0_f32, 1.0_f32).unwrap();
    let f64_result: f64 = counterflow_effectiveness(3.0_f64, 1.0_f64).unwrap();
    assert_eq!(f32_result.to_bits(), 0.75_f32.to_bits());
    assert_eq!(f64_result.to_bits(), 0.75_f64.to_bits());
}
