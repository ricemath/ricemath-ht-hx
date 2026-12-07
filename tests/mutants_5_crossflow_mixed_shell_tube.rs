//! Boundary tests aimed at mutants of `crossflow_mixed`, `shell_tube`, `lmtd` and the
//! `f32` narrowing of `float` (row HX-MUTANTS-5).
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_peak as peak, crossflow_cmax_mixed_effectiveness as cmax,
    crossflow_cmin_mixed_effectiveness as cmin_fwd, crossflow_cmin_mixed_ntu as cmin_ntu,
};
use ricemath_ht_hx::lmtd::{log_mean_temperature_difference, p_and_r, parallel_flow_lmtd};
use ricemath_ht_hx::shell_tube::{
    series_counterflow_effectiveness, series_counterflow_unit_effectiveness,
    series_parallel_unit_effectiveness, shell_tube_effectiveness, shell_tube_ntu,
};
use ricemath_ht_hx::{Error, Float};

fn no_value<T: core::fmt::Debug>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

/// At `cr = EPSILON` the exact Cmax-mixed value for `a = 1` is `1 - EPSILON / 2`, which is
/// representable; only the `Cr = 0` form rounds it to 1.
#[test]
fn cmax_mixed_at_cr_epsilon_keeps_the_first_order_term() {
    let e = cmax(40.0_f64, f64::EPSILON).unwrap();
    assert_eq!(e, 1.0 - f64::EPSILON / 2.0);
    assert_eq!(cmax(40.0_f64, 0.0).unwrap(), 1.0);
}

/// `cr * w == 1` exactly with `cr = 0.5`: the root is where `exp(-cr NTU)` is half an ulp
/// of 1, so `NTU = 53 ln 2 / 0.5`.
#[test]
fn cmin_mixed_inverse_on_an_exact_unit_product() {
    let mut e = 1.0 - (-2.0_f64).exp();
    for _ in 0..64 {
        e = f64::from_bits(e.to_bits() - 1);
    }
    let mut found = 0;
    for _ in 0..128 {
        e = f64::from_bits(e.to_bits() + 1);
        if (-<f64 as Float>::ln_1p(-e)).to_bits() == 2.0_f64.to_bits() {
            let n = cmin_ntu(e, 0.5).unwrap();
            assert!((n - 106.0 * core::f64::consts::LN_2).abs() < 1e-12, "{n}");
            assert!(cmin_fwd(n, 0.5).unwrap() >= e);
            found += 1;
        }
    }
    assert!(found > 0, "no effectiveness with w == 2 in the scan");
}

/// The peak NTU at small `cr` (series branch of the derivative) against the 70-digit oracle.
#[test]
fn both_mixed_peak_matches_oracle_to_a_few_ulps() {
    let text = include_str!("data/both_mixed_inverse.tsv");
    let mut seen = 0;
    for line in text
        .lines()
        .filter(|l| l.starts_with("crossflow_both_mixed_peak\tntu"))
    {
        let r: Vec<&str> = line.split('\t').collect();
        let cr: f64 = r[2].parse().unwrap();
        let o: f64 = r[8].parse().unwrap();
        let [n, e] = peak(cr).unwrap();
        assert!(
            (n - o).abs() <= 8.0 * f64::EPSILON * o,
            "cr={cr} n={n} o={o}"
        );
        assert!(e > 0.0 && e < 1.0);
        seen += 1;
    }
    assert!(seen >= 7);
    let [n32, _] = peak(1e-6_f32).unwrap();
    assert!((f64::from(n32) - 30.0).abs() < 0.5);
}

/// Overflowing ratio of end differences: the log mean takes the difference of logarithms.
#[test]
fn log_mean_with_ratio_past_the_largest_float() {
    let v = log_mean_temperature_difference(1e300_f64, 1e-300).unwrap();
    let expected = 1e300 / (600.0 * core::f64::consts::LN_10);
    assert!(((v - expected) / expected).abs() < 1e-13, "{v}");
}

#[test]
fn parallel_flow_lmtd_rejects_a_nonpositive_inlet_difference() {
    // a = 0, b = 40 and a = -10, b = 40; both b are valid.
    for args in [[100.0_f64, 80.0, 100.0, 40.0], [100.0, 80.0, 110.0, 40.0]] {
        let r = parallel_flow_lmtd(args[0], args[1], args[2], args[3]);
        assert!(no_value(&r), "{args:?}: {r:?}");
    }
    // b = 0 and b < 0 with a valid.
    assert!(no_value(&parallel_flow_lmtd(100.0_f64, 50.0, 20.0, 50.0)));
    assert!(no_value(&parallel_flow_lmtd(100.0_f64, 50.0, 20.0, 60.0)));
    assert!(parallel_flow_lmtd(100.0_f64, 80.0, 20.0, 40.0).is_ok());
}

#[test]
fn p_and_r_limits_of_p() {
    // P exactly 1 is in range.
    assert_eq!(p_and_r(20.0_f64, 100.0, 100.0, 80.0), Ok([1.0, 0.25]));
    // P = -0.125 with R = 1 is out of range.
    assert!(no_value(&p_and_r(20.0_f64, 10.0, 100.0, 110.0)));
    // P = 1.25 is out of range.
    assert!(no_value(&p_and_r(20.0_f64, 120.0, 100.0, 0.0)));
}

/// One unit in series is the unit itself, bit for bit, at every `cr`.
#[test]
fn one_series_unit_returns_its_input_bits() {
    for i in 1..200 {
        let e = f64::from(i) / 401.0;
        for cr in [0.1_f64, 0.37, 0.5, 0.83, 1.0] {
            assert_eq!(
                series_counterflow_effectiveness(e, cr, 1).unwrap(),
                e,
                "{e} {cr}"
            );
            assert_eq!(
                series_counterflow_unit_effectiveness(e, cr, 1).unwrap(),
                e,
                "{e} {cr}"
            );
            if e < 1.0 / (1.0 + cr) {
                assert_eq!(
                    series_parallel_unit_effectiveness(e, cr, 1).unwrap(),
                    e,
                    "{e} {cr}"
                );
            }
        }
    }
}

/// The inverse refuses an effectiveness past the forward limit and accepts one below it.
#[test]
fn shell_tube_inverse_limit_follows_the_forward_limit() {
    for passes in [1_u32, 2, 3] {
        for cr in [0.25_f64, 0.5, 0.8, 1.0] {
            let top = shell_tube_effectiveness(200.0, cr, passes).unwrap();
            let below = shell_tube_effectiveness(5.0, cr, passes).unwrap();
            assert!(
                no_value(&shell_tube_ntu(top + 1e-9, cr, passes)),
                "{cr} {passes}"
            );
            let n = shell_tube_ntu(below, cr, passes).unwrap();
            assert!((n - 5.0).abs() < 1e-9, "{cr} {passes} {n}");
        }
    }
}

/// `f64` to `f32` narrowing: NaN stays NaN, and the sign comes from the top bit only.
#[test]
fn narrowing_to_f32_matches_ieee_rounding() {
    let nan = <f32 as Float>::from_f64(f64::NAN);
    assert!(nan.is_nan());
    // Expected values by exact arithmetic: 1 + 2^-52 is below half an f32 ulp of 1;
    // `sub(k)` is k * 2^-149 (an exact f32 subnormal); 2.5 and 3.5 ulps tie to even.
    let sub = |k: u32| f64::from(f32::from_bits(k));
    let half = sub(1) / 2.0;
    let cases = [
        (1.0_f64, 1.0_f32),
        (1.0 + f64::EPSILON, 1.0),
        (-1.0, -1.0),
        (-(1.0 + f64::EPSILON), -1.0),
        (sub(0x0020_abcd), f32::from_bits(0x0020_abcd)),
        (-sub(0x0020_abcd), -f32::from_bits(0x0020_abcd)),
        (sub(2) + half, f32::from_bits(2)),
        (sub(3) + half, f32::from_bits(4)),
        (1e39, f32::INFINITY),
        (-1e39, f32::NEG_INFINITY),
    ];
    for (x, z) in cases {
        let y = <f32 as Float>::from_f64(x);
        assert_eq!(y.to_bits(), z.to_bits(), "{x}");
    }
}
