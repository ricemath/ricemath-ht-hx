//! Probe.
#[test]
fn probe() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::counterflow_effectiveness;
    use ricemath_ht_hx::uncertain::{Measured, UncertainError};
    use ricemath_ht_hx::uncertain_part3::counterflow_effectiveness_u;
    println!("{}", counterflow_effectiveness(2.0_f64, 0.5)?);
    let u = counterflow_effectiveness_u(Measured::new(2.0_f64, 0.01).unwrap(), Measured::exact(0.5)).unwrap();
    println!("{} | {:?}", u, u);
    let w = counterflow_effectiveness_u(Measured::new(0.01_f64, 0.01).unwrap(), Measured::exact(0.5)).unwrap();
    println!("{}", w);
    let b = Measured::new(2.0_f64, -1.0);
    println!("{:?}", b.map(|_|()).map_err(|e: UncertainError| e.to_string()));
    Ok(())
}
