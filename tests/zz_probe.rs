//! probe
use ricemath_ht_hx::*;
use ricemath_ht_hx::correction::correction_factor;
#[test]
fn probe() {
    for s in [1u32,2,3] { for r in [0.5f64,1.0,1.6] { let pm = shell_tube_max_p(r,s).unwrap(); println!("s{s} r{r} pm {pm} F {:?} Fbelow {:?}", shell_tube_correction_factor(pm,r,s), shell_tube_correction_factor(pm*(1.0-1e-9),r,s)); }}
    for a in [Arrangement::Counterflow, Arrangement::ParallelFlow, Arrangement::ShellTube{shell_passes:1}, Arrangement::CrossflowUnmixed, Arrangement::CrossflowCmaxMixed, Arrangement::CrossflowCminMixed, Arrangement::CrossflowBothMixed] { println!("{a:?} {:?}", rate(a,100.0,20.0,2.0,1.0,f64::MAX)); }
    let _ = correction_factor(Arrangement::Counterflow, 0.3, 0.5);
}
