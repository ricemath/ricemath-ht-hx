//! Checks the closed-form crossflow approximation against generated reference rows.

use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
use ricemath_ht_hx::flow::phase_change_effectiveness;
use ricemath_ht_hx::{Error, Float};

fn replay<T: Float>(data: &str) {
    for line in data
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function"))
    {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 10 || cols[0] != "crossflow_unmixed_effectiveness_approx" {
            continue;
        }
        if cols[4] != "-" {
            let ntu = T::from_f64(cols[2].parse().unwrap());
            let cr = T::from_f64(cols[3].parse().unwrap());
            let expected = if cols[4].ends_with(":ntu") {
                "ntu"
            } else {
                "cr"
            };
            assert!(
                matches!(crossflow_unmixed_effectiveness_approx(ntu, cr),
                Err(Error::InvalidInput { name, .. }) if name == expected),
                "{line}"
            );
            continue;
        }
        let ntu = T::from_f64(cols[2].parse().unwrap());
        let cr = T::from_f64(cols[3].parse().unwrap());
        let got = crossflow_unmixed_effectiveness_approx(ntu, cr).unwrap();
        let o: f64 = cols[5].parse().unwrap();
        let k: f64 = cols[8].parse().unwrap();
        let bound = T::from_f64(k) * T::EPSILON * T::from_f64(o.abs());
        assert!((got - T::from_f64(o)).abs() <= bound, "{line}");
        let exact: f64 = cols[9].parse().unwrap();
        assert!((got.to_f64() - exact).abs() <= 0.04, "{line}");
    }
}

#[test]
fn route_o_and_x_f64() {
    replay::<f64>(include_str!("data/crossflow_approximation.tsv"));
}

#[test]
fn route_o_and_x_f32() {
    replay::<f32>(include_str!("data/crossflow_approximation_f32.tsv"));
}

#[test]
fn route_p_limits_range_and_precision() {
    for ntu in [0.0, 1e-6, 0.01, 0.5, 2.0, 10.0, 50.0] {
        for cr in [0.0, 0.25, 0.75, 1.0] {
            let e = crossflow_unmixed_effectiveness_approx(ntu_f(ntu), cr_f(cr)).unwrap();
            assert!((0.0..=1.0).contains(&e));
            let e32 = crossflow_unmixed_effectiveness_approx(ntu_f32(ntu), cr_f32(cr)).unwrap();
            assert!((f64::from(e32) - e).abs() <= 1e-5);
        }
    }
    let e = crossflow_unmixed_effectiveness_approx(2.0_f64, 0.0).unwrap();
    assert!((e - phase_change_effectiveness(2.0).unwrap()).abs() <= 2e-15);
    assert_eq!(
        crossflow_unmixed_effectiveness_approx(0.0_f64, 0.5),
        Ok(0.0)
    );
    assert!(matches!(
        crossflow_unmixed_effectiveness_approx(-1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "ntu", .. })
    ));
}

fn ntu_f(v: f64) -> f64 {
    v
}
fn cr_f(v: f64) -> f64 {
    v
}

fn ntu_f32(v: f64) -> f32 {
    v.to_string().parse().unwrap()
}

fn cr_f32(v: f64) -> f32 {
    v.to_string().parse().unwrap()
}
