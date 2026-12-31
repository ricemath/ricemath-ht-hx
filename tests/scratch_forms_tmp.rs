use ricemath_ht_hx::*;
#[test]
fn scratch() {
    println!("F64 {:?}", counterflow_effectiveness(1.0_f64, 0.5));
    println!("F32 {:?}", counterflow_effectiveness_f32(1.0_f32, 0.5_f32));
    println!("RAT {:?}", counterflow_effectiveness_ratio(1_u32, (1_i64, 2_i64)));
    println!("U {:?}", counterflow_effectiveness_u(Measured::new(2.0_f64, 0.01).unwrap(), Measured::exact(0.5)));
}
