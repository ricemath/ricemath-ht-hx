use ricemath_ht_hx::*; use ricemath_ht_hx::correction::*; use ricemath_ht_hx::crossflow_mixed::*;
#[test]
fn probe() {
    let a = Arrangement::CrossflowBothMixed;
    println!("{:?}", correction_factor(a, 0.3, 0.5));
    println!("{:?}", correction_factor(Arrangement::CrossflowUnmixed, 0.3f64, 0.5));
    println!("{:?}", correction_factor(Arrangement::Counterflow, 0.3f64, 0.5));
    println!("{:?}", crossflow_both_mixed_f::crossflow_both_mixed_correction_factor(0.3f64, 0.5));
}
