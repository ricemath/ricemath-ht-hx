//! SVERIF-2 checks: edges and properties of docs/sverif/dod.md, and the fresh oracle points.

mod common;

use ricemath_ht_hx::correction::correction_factor;
use ricemath_ht_hx::crossflow_mixed::{crossflow_both_mixed_ntu, crossflow_both_mixed_peak};
use ricemath_ht_hx::lmtd::log_mean_temperature_difference;
use ricemath_ht_hx::rating::{ntu, size_ua};
use ricemath_ht_hx::*;

fn bad_name<T>(r: &Result<T, Error>) -> Option<&'static str> {
    match r {
        Err(Error::InvalidInput { name, .. }) => Some(name),
        _ => None,
    }
}

fn is_no_value<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

#[test]
fn d3_1_non_finite_inputs_name_the_argument() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(bad_name(&counterflow_effectiveness(bad, 0.5)), Some("ntu"));
        assert_eq!(bad_name(&counterflow_effectiveness(1.0, bad)), Some("cr"));
        assert_eq!(bad_name(&counterflow_ntu(bad, 0.5)), Some("effectiveness"));
        assert_eq!(
            bad_name(&log_mean_temperature_difference(bad, 1.0)),
            Some("dt_a")
        );
        assert_eq!(
            bad_name(&log_mean_temperature_difference(1.0, bad)),
            Some("dt_b")
        );
        assert_eq!(
            bad_name(&crossflow_unmixed_effectiveness(bad, 0.5)),
            Some("ntu")
        );
        assert_eq!(bad_name(&shell_tube_effectiveness(1.0, bad, 2)), Some("cr"));
        assert_eq!(
            bad_name(&rate(Arrangement::Counterflow, bad, 0.0, 1.0, 1.0, 1.0)),
            Some("t_hot_in")
        );
    }
    assert_eq!(
        bad_name(&counterflow_effectiveness(1.0_f32, f32::NAN)),
        Some("cr")
    );
}

#[test]
fn d3_2_to_d3_4_ranges_and_argument_order() {
    assert_eq!(bad_name(&counterflow_effectiveness(-1.0, 0.5)), Some("ntu"));
    assert_eq!(counterflow_effectiveness(0.0, 0.5), Ok(0.0));
    assert_eq!(counterflow_ntu(0.0, 0.5), Ok(0.0));
    for cr in [-1e-300, 1.0 + f64::EPSILON, 2.0] {
        assert_eq!(bad_name(&counterflow_effectiveness(1.0, cr)), Some("cr"));
    }
    assert!(counterflow_effectiveness(1.0, 0.0).is_ok());
    assert!(counterflow_effectiveness(1.0, 1.0).is_ok());
    assert_eq!(bad_name(&counterflow_effectiveness(-1.0, 2.0)), Some("ntu"));
    assert_eq!(
        bad_name(&counterflow_effectiveness(f64::NAN, f64::NAN)),
        Some("ntu")
    );
}

#[test]
fn d3_5_counterflow_cr_one_is_exact_form() {
    for n in [0.5_f64, 1.0, 3.0, 1e6] {
        assert_eq!(counterflow_effectiveness(n, 1.0), Ok(n / (1.0 + n)));
    }
    let a = counterflow_effectiveness(2.0, 1.0).unwrap();
    let b = counterflow_effectiveness(2.0, 1.0 - 2f64.powi(-30)).unwrap();
    assert!((a - b).abs() < 1e-6);
}

#[test]
fn d3_7_d3_8_inverse_limits() {
    assert!(is_no_value(&counterflow_ntu(1.0, 0.5)));
    assert!(is_no_value(&parallel_flow_ntu(0.7, 0.5)));
    assert_eq!(bad_name(&counterflow_ntu(1.5, 0.5)), Some("effectiveness"));
    assert_eq!(bad_name(&counterflow_ntu(-0.1, 0.5)), Some("effectiveness"));
    assert!(is_no_value(&crossflow_unmixed_ntu(1.0, 0.5)));
}

#[test]
fn d3_9_crossflow_unmixed_range_end() {
    let t = std::time::Instant::now();
    assert!(crossflow_unmixed_effectiveness(1e6, 0.5).is_ok());
    assert!(t.elapsed().as_secs_f64() < 1.0);
    let next = f64::from_bits(1e6_f64.to_bits() + 1);
    assert_eq!(
        bad_name(&crossflow_unmixed_effectiveness(next, 0.5)),
        Some("ntu")
    );
}

#[test]
fn d3_10_shell_passes() {
    assert_eq!(
        bad_name(&shell_tube_effectiveness(1.0, 0.5, 0)),
        Some("shell_passes")
    );
    let one = shell_tube_effectiveness(1.0, 0.5, 1).unwrap();
    assert!(one > 0.0 && one < 1.0);
    match shell_tube_effectiveness(1.0, 0.5, u32::MAX) {
        Ok(v) => assert!(v.is_finite()),
        Err(e) => assert!(matches!(e, Error::NoValue { .. })),
    }
}

#[test]
fn d3_12_lmtd_edges() {
    assert_eq!(log_mean_temperature_difference(5.0, 5.0), Ok(5.0));
    let lo = log_mean_temperature_difference(1.0, 2.0).unwrap();
    let up = log_mean_temperature_difference(1.0, f64::from_bits(2.0_f64.to_bits() + 1)).unwrap();
    assert!((lo - up).abs() < 1e-15);
    assert_eq!(
        bad_name(&log_mean_temperature_difference(0.0, 1.0)),
        Some("dt_a")
    );
    assert_eq!(
        bad_name(&log_mean_temperature_difference(1.0, -1.0)),
        Some("dt_b")
    );
}

#[test]
fn d3_16_both_mixed_in_dispatchers() {
    let a = Arrangement::CrossflowBothMixed;
    assert_eq!(
        bad_name(&correction_factor(a, 0.3, 0.5)),
        Some("arrangement")
    );
    assert_eq!(bad_name(&ntu(a, 0.3, 0.5)), Some("arrangement"));
}

#[test]
fn d3_17_to_d3_19_rate_and_size() {
    let a = Arrangement::Counterflow;
    assert_eq!(
        bad_name(&rate(a, 20.0, 100.0, 2.0, 2.0, 2.0)),
        Some("t_cold_in")
    );
    let r = rate(a, 50.0, 50.0, 2.0, 2.0, 2.0).unwrap();
    assert_eq!((r.duty, r.t_hot_out, r.t_cold_out), (0.0, 50.0, 50.0));
    assert_eq!(rate(a, 100.0, 20.0, 2.0, 2.0, 0.0).unwrap().duty, 0.0);
    assert_eq!(
        bad_name(&rate(a, 100.0, 20.0, 0.0, 2.0, 2.0)),
        Some("c_hot")
    );
    assert_eq!(
        bad_name(&rate(a, 100.0, 20.0, 2.0, 0.0, 2.0)),
        Some("c_cold")
    );
    assert!(rate(a, 100.0, 20.0, 2.0, 2.0, f64::MAX).map_or(true, |r| !r.duty.is_nan()));
    assert_eq!(size_ua(a, 50.0, 50.0, 2.0, 2.0, 0.0), Ok(0.0));
    assert!(is_no_value(&size_ua(a, 50.0, 50.0, 2.0, 2.0, 1.0)));
}

#[test]
fn d3_26_both_mixed_inverse_edges() {
    assert!(is_no_value(&crossflow_both_mixed_peak(0.0)));
    assert_eq!(crossflow_both_mixed_ntu(0.0, 0.5), Ok(0.0));
    let [_, peak] = crossflow_both_mixed_peak(0.5).unwrap();
    assert!(is_no_value(&crossflow_both_mixed_ntu(peak, 0.5)));
}

#[test]
fn d3_25_error_display_names_variant() {
    fn is_error<E: core::error::Error>(_: &E) {}
    let e = Error::NoValue { reason: "r" };
    assert_eq!(format!("{e}"), "no value: r");
    is_error(&e);
}

#[test]
fn d4_properties_grid() {
    for ci in 0..=10 {
        let cr = f64::from(ci) / 10.0;
        let mut prev = [0.0_f64; 5];
        for k in 0..200 {
            let n = 1e-3 * 1.05_f64.powi(k);
            let v = [
                counterflow_effectiveness(n, cr).unwrap(),
                parallel_flow_effectiveness(n, cr).unwrap(),
                shell_tube_effectiveness(n, cr, 1).unwrap(),
                crossflow_unmixed_effectiveness(n, cr).unwrap(),
                crossflow_cmax_mixed_effectiveness(n, cr).unwrap(),
            ];
            for (i, x) in v.iter().enumerate() {
                assert!((0.0..=1.0).contains(x));
                assert!(
                    *x >= prev[i] - 1e-15,
                    "rises: arrangement {i} n {n} cr {cr}"
                );
            }
            assert!(v[1] <= v[0] + 1e-15, "parallel <= counter at {n} {cr}");
            prev = v;
        }
    }
}

#[test]
fn d4_9_round_trip_counterflow() {
    for n in [0.1_f64, 1.0, 5.0] {
        for cr in [0.0, 0.5, 0.9] {
            let e = counterflow_effectiveness(n, cr).unwrap();
            let back = counterflow_ntu(e, cr).unwrap();
            assert!((back - n).abs() <= 1e-9 * n.max(1.0), "{n} {cr} {back}");
        }
    }
}

#[test]
fn d4_15_equal_capacity_mixed_agree() {
    for k in 1..20 {
        let n = f64::from(k) * 0.37;
        let a = crossflow_cmax_mixed_effectiveness(n, 1.0).unwrap();
        let b = crossflow_cmin_mixed_effectiveness(n, 1.0).unwrap();
        assert!((a - b).abs() < 1e-12, "{n}");
    }
}

/// Require the generated points; a missing file must fail the check.
#[test]
fn fresh_points_file_header() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("generate fresh_points.tsv first");
    let first = text.lines().next().unwrap_or("");
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(first.contains("mpmath"));
}

#[test]
fn fresh_points_replay() {
    type Call<T> = fn(T, T) -> Result<T, Error>;
    macro_rules! calls {
        ($($f:ident),+ $(,)?) => {
            [$( (stringify!($f), $f::<f64>, $f::<f32>) ),+]
        };
    }
    let functions: [(&str, Call<f64>, Call<f32>); 7] = calls!(
        counterflow_effectiveness,
        parallel_flow_effectiveness,
        crossflow_unmixed_effectiveness,
        crossflow_cmax_mixed_effectiveness,
        crossflow_cmin_mixed_effectiveness,
        crossflow_both_mixed_effectiveness,
        log_mean_temperature_difference
    );
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for (name, double, single) in functions {
        let rows: Vec<_> = table.rows.iter().filter(|r| r[0] == name).collect();
        assert!(!rows.is_empty(), "no fresh points for {name}");
        let k = match name {
            "crossflow_unmixed_effectiveness" => 128.0,
            "crossflow_both_mixed_effectiveness" => 32.0,
            _ => 16.0,
        };
        for row in rows {
            let (a, b) = (common::num(&row[1]), common::num(&row[2]));
            let o = common::num(&row[3]);
            let o32 = common::num(&row[4]);
            assert!(
                common::within(
                    (double(a, b).unwrap() - o).abs(),
                    k * common::eps::<f64>() * o.abs()
                ),
                "f64: {row:?}"
            );
            assert!(
                common::within(
                    (f64::from(single(f32::from_f64(a), f32::from_f64(b)).unwrap()) - o32).abs(),
                    k * common::eps::<f32>() * o32.abs()
                ),
                "f32: {row:?}"
            );
        }
    }
}
