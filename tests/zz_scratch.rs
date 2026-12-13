use ricemath_ht_hx::*;
#[test]
fn dump() {
    let mut out = String::new();
    for i in 0..=40 {
        let cr = i as f64 / 40.0;
        out += &format!("E {:x}\n", crossflow_both_mixed_effectiveness(0.125_f64, cr).unwrap().to_bits());
        out += &format!("P {:?}\n", crossflow_both_mixed_peak(cr).map(|p| (p[0].to_bits(), p[1].to_bits())).ok());
    }
    for &cr in &[0.125f64, 0.25, 0.5, 1.0] {
        for &n in &[0.125f64, 1.0] {
            out += &format!("R {:x}\n", crossflow_both_mixed_effectiveness(n, cr).unwrap().to_bits());
        }
    }
    std::fs::write("/tmp/exp/out.txt", out).unwrap();
}
