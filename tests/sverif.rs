//! SVERIF-2 checks: edges and properties of docs/sverif/dod.md, and the fresh oracle points.

mod common;

use ricemath_ht_hx::correction::correction_factor;
use ricemath_ht_hx::crossflow_mixed::{crossflow_both_mixed_ntu, crossflow_both_mixed_peak};
use ricemath_ht_hx::flow::{counterflow_temperatures_at, parallel_flow_temperatures_at};
use ricemath_ht_hx::lmtd::log_mean_temperature_difference;
use ricemath_ht_hx::rating::{ntu, size_ua};
use ricemath_ht_hx::*;

fn bad_name<T>(r: &Result<T, Error>) -> Option<&'static str> {
    match r {
        Err(Error::InvalidInput { name, .. }) => Some(name),
        _ => None,
    }
}

fn invalid<T>(r: &Result<T, Error>, expected: &str) {
    assert_eq!(bad_name(r), Some(expected));
}

fn is_no_value<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

#[test]
fn d3_1_non_finite_inputs_name_the_argument() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        invalid(&counterflow_effectiveness(bad, 0.5), "ntu");
        invalid(&counterflow_effectiveness(1.0, bad), "cr");
        invalid(&counterflow_ntu(bad, 0.5), "effectiveness");
        invalid(&log_mean_temperature_difference(bad, 1.0), "dt_a");
        invalid(&log_mean_temperature_difference(1.0, bad), "dt_b");
        invalid(&crossflow_unmixed_effectiveness(bad, 0.5), "ntu");
        invalid(&shell_tube_effectiveness(1.0, bad, 2), "cr");
        invalid(
            &rate(Arrangement::Counterflow, bad, 0.0, 1.0, 1.0, 1.0),
            "t_hot_in",
        );
    }
    invalid(&counterflow_effectiveness(1.0_f32, f32::NAN), "cr");
}

#[test]
fn d3_2_to_d3_4_ranges_and_argument_order() {
    invalid(&counterflow_effectiveness(-1.0, 0.5), "ntu");
    assert_eq!(counterflow_effectiveness(0.0, 0.5), Ok(0.0));
    assert_eq!(counterflow_ntu(0.0, 0.5), Ok(0.0));
    for cr in [-1e-300, 1.0 + f64::EPSILON, 2.0] {
        invalid(&counterflow_effectiveness(1.0, cr), "cr");
    }
    assert!(counterflow_effectiveness(1.0, 0.0).is_ok());
    assert!(counterflow_effectiveness(1.0, 1.0).is_ok());
    invalid(&counterflow_effectiveness(-1.0, 2.0), "ntu");
    invalid(&counterflow_effectiveness(f64::NAN, f64::NAN), "ntu");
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
    invalid(&counterflow_ntu(1.5, 0.5), "effectiveness");
    invalid(&counterflow_ntu(-0.1, 0.5), "effectiveness");
    assert!(is_no_value(&crossflow_unmixed_ntu(1.0, 0.5)));
}

#[test]
fn d3_9_crossflow_unmixed_range_end() {
    let t = std::time::Instant::now();
    assert!(crossflow_unmixed_effectiveness(1e6, 0.5).is_ok());
    assert!(t.elapsed().as_secs_f64() < 1.0);
    let next = f64::from_bits(1e6_f64.to_bits() + 1);
    invalid(&crossflow_unmixed_effectiveness(next, 0.5), "ntu");
}

#[test]
fn d3_10_shell_passes() {
    invalid(&shell_tube_effectiveness(1.0, 0.5, 0), "shell_passes");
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
    invalid(&log_mean_temperature_difference(0.0, 1.0), "dt_a");
    invalid(&log_mean_temperature_difference(1.0, -1.0), "dt_b");
}

#[test]
fn d3_16_both_mixed_in_dispatchers() {
    let a = Arrangement::CrossflowBothMixed;
    invalid(&correction_factor(a, 0.3, 0.5), "arrangement");
    invalid(&ntu(a, 0.3, 0.5), "arrangement");
}

#[test]
fn d3_17_to_d3_19_rate_and_size() {
    let a = Arrangement::Counterflow;
    invalid(&rate(a, 20.0, 100.0, 2.0, 2.0, 2.0), "t_cold_in");
    let r = rate(a, 50.0, 50.0, 2.0, 2.0, 2.0).unwrap();
    assert_eq!((r.duty, r.t_hot_out, r.t_cold_out), (0.0, 50.0, 50.0));
    assert_eq!(rate(a, 100.0, 20.0, 2.0, 2.0, 0.0).unwrap().duty, 0.0);
    invalid(&rate(a, 100.0, 20.0, 0.0, 2.0, 2.0), "c_hot");
    invalid(&rate(a, 100.0, 20.0, 2.0, 0.0, 2.0), "c_cold");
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
    assert!(
        first.contains(" numpy ") && first.contains(" scipy "),
        "{first}"
    );
}

/// The rows of one optional column (`-` is none) in f64, with the arguments and the
/// route O oracle: (function, variant, arguments, oracle, column value).
fn fresh_column(t: &common::Table, column: &str) -> Vec<(String, String, Vec<f64>, f64, f64)> {
    t.rows
        .iter()
        .filter_map(|r| {
            common::opt(&r[t.col(column)]).map(|v| {
                let a: Vec<f64> = common::args(t, r);
                (
                    r[0].clone(),
                    r[1].clone(),
                    a,
                    common::num(&r[t.col("oracle")]),
                    v,
                )
            })
        })
        .collect()
}

/// D2.4, D2.5, D2.21: route X (numpy float64 textbook forms, `scipy.special.gammainc` and
/// `scipy.optimize.brentq`) agrees with the f64 result within 1e-6 relative of the scale
/// (`|oracle|` plus the root condition for an NTU row).
#[test]
fn fresh_points_route_x() {
    let t = fresh_table();
    let rows = fresh_column(&t, "route_x");
    let mut failures = Vec::new();
    let mut route_x_cancels = 0;
    for (name, variant, a, o, x) in &rows {
        let v = fresh_call(name, variant, a).unwrap();
        let bound = 1e-6 * (o.abs() + root_condition(name, variant, a, *o));
        // At Cr within 1e-9 of 1 the float64 textbook forms of counterflow and shell-and-tube
        // cancel (route X gives 0 for counterflow at NTU 3e-9). Such a row is a route X
        // fault, not a crate fault: route O checks the crate there (`fresh_points_replay`).
        let near_one = a.len() > 1 && (1.0 - a[1]).abs() <= 1e-9;
        if near_one && !common::within((x - o).abs(), bound) {
            route_x_cancels += 1;
            continue;
        }
        if !common::within((v - x).abs(), bound) {
            failures.push(format!(
                "{name} {variant} {a:?}: got {v} route X {x} bound {bound:e}"
            ));
        }
    }
    common::finish("fresh_points.tsv route X", &failures);
    assert!(
        route_x_cancels <= 4,
        "{route_x_cancels} route X rows cancel at Cr near 1"
    );
    let count = |f: &str| rows.iter().filter(|r| r.0 == f).count();
    for (f, _) in &FRESH_FUNCTIONS[..7] {
        assert!(count(f) >= 20, "{f}: {} route X rows", count(f));
    }
    assert!(count("crossflow_unmixed_ntu") >= 10);
    assert!(count("shell_tube_effectiveness") >= 20);
    let top = rows
        .iter()
        .filter(|r| r.0 == "crossflow_unmixed_effectiveness")
        .fold(0.0_f64, |m, r| m.max(r.2[0]));
    assert_eq!(top, 1e6, "D2.4: crossflow unmixed NTU up to 1e6");
}

/// D2.3: route S (the 1-2 shell matrix exponential, N shells as one linear system, and a
/// Newton root of it for the NTU) agrees with `shell_tube_effectiveness` and `shell_tube_ntu`
/// for N = 1, 2, 3, 5, 8 within the route O bound.
#[test]
fn fresh_points_route_s_shells() {
    let t = fresh_table();
    let rows = fresh_column(&t, "route_s");
    let mut failures = Vec::new();
    for (name, variant, a, _, s) in &rows {
        let v = fresh_call(name, variant, a).unwrap();
        let bound = fresh_bound::<f64>(name, variant, a, *s);
        if !common::within((v - s).abs(), bound) {
            failures.push(format!(
                "{name} {variant} {a:?}: got {v} route S {s} bound {bound:e}"
            ));
        }
    }
    common::finish("fresh_points.tsv route S", &failures);
    for f in ["shell_tube_effectiveness", "shell_tube_ntu"] {
        for n in ["1", "2", "3", "5", "8"] {
            let have = rows.iter().filter(|r| r.0 == f && r.1 == n).count();
            assert!(have >= 4, "{f} N = {n}: {have} route S rows");
        }
    }
}

/// D2.7, D2.9: the textbook both-mixed form and `(a - b) / ln(a / b)` at 120 digits agree
/// with the f64 results within the route O bound, at 20 rows per function, with the branch
/// points (NTU < 1/8; a/b within 1e-9 of 1 and at most 2).
#[test]
fn fresh_points_120_digits() {
    let t = fresh_table();
    let rows = fresh_column(&t, "oracle_120");
    let mut failures = Vec::new();
    for (name, variant, a, _, h) in &rows {
        let v = fresh_call(name, variant, a).unwrap();
        let bound = fresh_bound::<f64>(name, variant, a, *h);
        if !common::within((v - h).abs(), bound) {
            failures.push(format!(
                "{name} {variant} {a:?}: got {v} 120 digits {h} bound {bound:e}"
            ));
        }
    }
    common::finish("fresh_points.tsv 120 digits", &failures);
    for f in [
        "crossflow_both_mixed_effectiveness",
        "log_mean_temperature_difference",
        "counterflow_lmtd",
        "parallel_flow_lmtd",
    ] {
        let have = rows.iter().filter(|r| r.0 == f).count();
        assert!(have >= 20, "{f}: {have} rows at 120 digits");
    }
    let small = |r: &&(String, String, Vec<f64>, f64, f64)| {
        r.0 == "crossflow_both_mixed_effectiveness" && r.2[0] < 0.125
    };
    assert!(rows.iter().filter(small).count() >= 4);
    let ratio = |r: &&(String, String, Vec<f64>, f64, f64)| {
        r.0 == "log_mean_temperature_difference" && r.2[0] / r.2[1] - 1.0 <= 1e-9
    };
    assert!(rows.iter().filter(ratio).count() >= 3);
}

/// Every public function of the crate root and its modules, with the number of fresh rows
/// that docs/sverif/dod.md D2 asks for (the generator writes at least this many).
const FRESH_FUNCTIONS: [(&str, usize); 35] = [
    ("counterflow_effectiveness", 20),
    ("parallel_flow_effectiveness", 20),
    ("phase_change_effectiveness", 20),
    ("crossflow_unmixed_effectiveness", 20),
    ("crossflow_cmax_mixed_effectiveness", 20),
    ("crossflow_cmin_mixed_effectiveness", 20),
    ("crossflow_both_mixed_effectiveness", 20),
    ("crossflow_unmixed_effectiveness_approx", 220),
    ("counterflow_ntu", 20),
    ("parallel_flow_ntu", 20),
    ("phase_change_ntu", 20),
    ("crossflow_unmixed_ntu", 10),
    ("crossflow_cmax_mixed_ntu", 20),
    ("crossflow_cmin_mixed_ntu", 20),
    ("crossflow_both_mixed_peak", 20),
    ("crossflow_both_mixed_ntu", 10),
    ("shell_tube_effectiveness", 20),
    ("shell_tube_ntu", 20),
    ("shell_tube_max_p", 12),
    ("shell_tube_correction_factor", 20),
    ("series_counterflow_effectiveness", 10),
    ("series_counterflow_unit_effectiveness", 10),
    ("series_parallel_effectiveness", 10),
    ("series_parallel_unit_effectiveness", 10),
    ("log_mean_temperature_difference", 20),
    ("counterflow_lmtd", 20),
    ("parallel_flow_lmtd", 20),
    ("rate", 105),
    ("size_ua", 35),
    ("p_and_r", 20),
    ("mean_temperature_difference", 30),
    ("ua_from_temperatures", 30),
    ("correction_factor", 70),
    ("counterflow_temperatures_at", 30),
    ("parallel_flow_temperatures_at", 30),
];

/// The oracle cell of a row whose spec result is `InvalidInput` for the argument `arrangement`.
const BAD_ARRANGEMENT: &str = "InvalidInput:arrangement";

/// Calls the function of one fresh row in type `T`.
fn fresh_call<T: Float>(name: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    use ricemath_ht_hx::crossflow_mixed::{crossflow_cmax_mixed_ntu, crossflow_cmin_mixed_ntu};
    use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
    use ricemath_ht_hx::lmtd::{mean_temperature_difference, p_and_r, ua_from_temperatures};
    use ricemath_ht_hx::shell_tube::{
        series_counterflow_effectiveness, series_counterflow_unit_effectiveness,
        series_parallel_effectiveness, series_parallel_unit_effectiveness,
    };
    let n = || variant.parse::<u32>().unwrap();
    let arr = || common::arrangement(variant);
    match name {
        "counterflow_effectiveness" => counterflow_effectiveness(a[0], a[1]),
        "parallel_flow_effectiveness" => parallel_flow_effectiveness(a[0], a[1]),
        "phase_change_effectiveness" => phase_change_effectiveness(a[0]),
        "crossflow_unmixed_effectiveness" => crossflow_unmixed_effectiveness(a[0], a[1]),
        "crossflow_unmixed_effectiveness_approx" => {
            crossflow_unmixed_effectiveness_approx(a[0], a[1])
        }
        "crossflow_cmax_mixed_effectiveness" => crossflow_cmax_mixed_effectiveness(a[0], a[1]),
        "crossflow_cmin_mixed_effectiveness" => crossflow_cmin_mixed_effectiveness(a[0], a[1]),
        "crossflow_both_mixed_effectiveness" => crossflow_both_mixed_effectiveness(a[0], a[1]),
        "counterflow_ntu" => counterflow_ntu(a[0], a[1]),
        "parallel_flow_ntu" => parallel_flow_ntu(a[0], a[1]),
        "phase_change_ntu" => phase_change_ntu(a[0]),
        "crossflow_unmixed_ntu" => crossflow_unmixed_ntu(a[0], a[1]),
        "crossflow_cmax_mixed_ntu" => crossflow_cmax_mixed_ntu(a[0], a[1]),
        "crossflow_cmin_mixed_ntu" => crossflow_cmin_mixed_ntu(a[0], a[1]),
        "crossflow_both_mixed_peak" => crossflow_both_mixed_peak(a[0]).map(|p| p[n() as usize]),
        "crossflow_both_mixed_ntu" => crossflow_both_mixed_ntu(a[0], a[1]),
        "shell_tube_effectiveness" => shell_tube_effectiveness(a[0], a[1], n()),
        "shell_tube_ntu" => shell_tube_ntu(a[0], a[1], n()),
        "shell_tube_max_p" => shell_tube_max_p(a[0], n()),
        "shell_tube_correction_factor" => shell_tube_correction_factor(a[0], a[1], n()),
        "series_counterflow_effectiveness" => series_counterflow_effectiveness(a[0], a[1], n()),
        "series_counterflow_unit_effectiveness" => {
            series_counterflow_unit_effectiveness(a[0], a[1], n())
        }
        "series_parallel_effectiveness" => series_parallel_effectiveness(a[0], a[1], n()),
        "series_parallel_unit_effectiveness" => series_parallel_unit_effectiveness(a[0], a[1], n()),
        "log_mean_temperature_difference" => log_mean_temperature_difference(a[0], a[1]),
        "counterflow_lmtd" => counterflow_lmtd(a[0], a[1], a[2], a[3]),
        "parallel_flow_lmtd" => parallel_flow_lmtd(a[0], a[1], a[2], a[3]),
        "rate" => rate(arr(), a[0], a[1], a[2], a[3], a[4]).map(|r| common::field(variant, r)),
        "size_ua" => size_ua(arr(), a[0], a[1], a[2], a[3], a[4]),
        "p_and_r" => p_and_r(a[0], a[1], a[2], a[3]).map(|p| p[n() as usize]),
        "mean_temperature_difference" => mean_temperature_difference(arr(), a[0], a[1], a[2], a[3]),
        "ua_from_temperatures" => ua_from_temperatures(arr(), a[0], a[1], a[2], a[3], a[4]),
        "correction_factor" => correction_factor(arr(), a[0], a[1]),
        "counterflow_temperatures_at" | "parallel_flow_temperatures_at" => {
            let (z, field) = variant.split_once('/').unwrap();
            let z = T::from_f64(z.parse::<f64>().unwrap());
            let at = if name == "parallel_flow_temperatures_at" {
                parallel_flow_temperatures_at(a[0], a[1], a[2], a[3], a[4], z)
            } else {
                counterflow_temperatures_at(a[0], a[1], a[2], a[3], a[4], z)
            };
            at.map(|t| t[field.parse::<usize>().unwrap()])
        }
        other => panic!("no fresh call for {other}"),
    }
}

/// The documented bound of one fresh row: `k eps scale`, or an absolute 0.04 for the
/// approximation (D2.20). Rows whose result depends on differences of temperatures use the
/// largest input magnitude as the scale.
fn fresh_bound<T: Float>(name: &str, variant: &str, a: &[f64], o: f64) -> f64 {
    if name == "crossflow_unmixed_effectiveness_approx" {
        return 0.04;
    }
    let k = match name {
        "crossflow_unmixed_effectiveness" | "crossflow_unmixed_ntu" => 128.0,
        "crossflow_both_mixed_effectiveness" | "crossflow_both_mixed_ntu" => 32.0,
        _ => 16.0,
    };
    let scale = match name {
        "rate"
        | "size_ua"
        | "p_and_r"
        | "mean_temperature_difference"
        | "ua_from_temperatures"
        | "counterflow_lmtd"
        | "parallel_flow_lmtd"
        | "counterflow_temperatures_at"
        | "parallel_flow_temperatures_at" => a.iter().fold(o.abs(), |m, x| m.max(x.abs())),
        _ => o.abs() + root_condition(name, variant, a, o),
    };
    k * common::eps::<T>() * scale
}

/// The condition term of an NTU root (`spec/flow_inverse.yaml`: "the scale holds the condition
/// of the root"): `|e| / |dE/dN|` at the oracle NTU, by a central difference of the f64
/// forward function; 0 for a function that is not an NTU root.
fn root_condition(name: &str, variant: &str, a: &[f64], o: f64) -> f64 {
    let Some(stem) = name.strip_suffix("_ntu") else {
        return 0.0;
    };
    let forward = format!("{stem}_effectiveness");
    let h = 1e-6 * o.max(1e-300);
    let at = |n: f64| {
        let mut x = a.to_vec();
        x[0] = n;
        fresh_call(&forward, variant, &x).unwrap()
    };
    let slope = (at(o + h) - at(o - h)) / (2.0 * h);
    a[0].abs() / slope.abs()
}

fn fresh_table() -> common::Table {
    common::Table::read_file("../sverif/generated/fresh_points.tsv")
}

fn fresh_failures<T: Float>(t: &common::Table, oracle: &str) -> Vec<String> {
    let mut failures = Vec::new();
    for r in &t.rows {
        let a: Vec<T> = common::args(t, r);
        let wide: Vec<f64> = a.iter().map(|x| x.to_f64()).collect();
        if r[t.col(oracle)] == BAD_ARRANGEMENT {
            let got = fresh_call(&r[0], &r[1], &a);
            if bad_name(&got) != Some("arrangement") {
                failures.push(format!(
                    "{r:?}: expected InvalidInput arrangement, got {got:?}"
                ));
            }
            continue;
        }
        let o = common::num(&r[t.col(oracle)]);
        match fresh_call(&r[0], &r[1], &a) {
            Ok(v) => {
                let err = (v.to_f64() - o).abs();
                let bound = fresh_bound::<T>(&r[0], &r[1], &wide, o);
                if !common::within(err, bound) {
                    failures.push(format!(
                        "{r:?}: got {} err {err:e} bound {bound:e}",
                        v.to_f64()
                    ));
                }
            }
            Err(e) => failures.push(format!("{r:?}: {e}")),
        }
    }
    failures
}

#[test]
fn fresh_points_cover_every_function() {
    let t = fresh_table();
    for (name, need) in FRESH_FUNCTIONS {
        let have = t.rows.iter().filter(|r| r[0] == name).count();
        assert!(have >= need, "{name}: {have} fresh rows, D2 needs {need}");
    }
    let mut shells: Vec<&str> = t
        .rows
        .iter()
        .filter(|r| r[0] == "shell_tube_effectiveness")
        .map(|r| r[1].as_str())
        .collect();
    shells.dedup();
    assert_eq!(shells, ["1", "2", "3", "5", "8"]);
    for name in ["correction_factor", "size_ua"] {
        let mut tags: Vec<&str> = t
            .rows
            .iter()
            .filter(|r| r[0] == name)
            .map(|r| r[1].as_str())
            .collect();
        tags.sort_unstable();
        tags.dedup();
        assert_eq!(tags.len(), 7, "{name}: arrangements {tags:?}");
        assert!(tags.contains(&"crossflow_both_mixed"), "{name}: {tags:?}");
    }
}

/// D2.13: `correction_factor` for `ShellTube` equals `shell_tube_correction_factor`, bit for bit,
/// at every fresh (p, r) of either function.
#[test]
fn fresh_points_shell_tube_correction_dispatch_is_bit_equal() {
    let t = fresh_table();
    let mut checked = 0;
    for r in &t.rows {
        let n: u32 = match (r[0].as_str(), r[1].strip_prefix("shell_tube_")) {
            ("correction_factor", Some(n)) => n.parse().unwrap(),
            ("shell_tube_correction_factor", _) => r[1].parse().unwrap(),
            _ => continue,
        };
        let a: Vec<f64> = common::args(&t, r);
        let arr = Arrangement::ShellTube { shell_passes: n };
        let via = correction_factor(arr, a[0], a[1]);
        let own = shell_tube_correction_factor(a[0], a[1], n);
        assert_eq!(via.map(f64::to_bits), own.map(f64::to_bits), "{r:?}");
        let a32: Vec<f32> = common::args(&t, r);
        let (p32, r32) = (a32[0], a32[1]);
        let via32 = correction_factor(arr, p32, r32);
        let own32 = shell_tube_correction_factor(p32, r32, n);
        assert_eq!(via32.map(f32::to_bits), own32.map(f32::to_bits), "{r:?}");
        checked += 1;
    }
    assert!(checked >= 30, "{checked}");
}

/// D2.19: each profile function has 5 cases at z = 0.1, 0.5, 0.9 (both streams); the replay
/// checks them against the route S integral (`mpmath.quad`) of the generator.
#[test]
fn fresh_points_profiles_cover_cases_and_z() {
    let t = fresh_table();
    for name in [
        "counterflow_temperatures_at",
        "parallel_flow_temperatures_at",
    ] {
        let rows: Vec<&Vec<String>> = t.rows.iter().filter(|r| r[0] == name).collect();
        let mut cases: Vec<String> = rows.iter().map(|r| r[2..7].join(" ")).collect();
        cases.sort_unstable();
        cases.dedup();
        assert_eq!(cases.len(), 5, "{name}");
        for z in ["0.1", "0.5", "0.9"] {
            for field in ["0", "1"] {
                let v = format!("{z}/{field}");
                assert_eq!(rows.iter().filter(|r| r[1] == v).count(), 5, "{name} {v}");
            }
        }
    }
}

/// D2.20: the 200-point grid (NTU <= 50, Cr in [0, 1]) stays within absolute 0.04 of the
/// exact series in f64 and f32.
#[test]
fn fresh_points_approximation_grid_within_0_04() {
    use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
    let t = fresh_table();
    let grid: Vec<&Vec<String>> = t
        .rows
        .iter()
        .filter(|r| r[0] == "crossflow_unmixed_effectiveness_approx" && r[1] == "grid")
        .collect();
    assert_eq!(grid.len(), 200);
    let mut worst = 0.0_f64;
    for r in &grid {
        let a: Vec<f64> = common::args(&t, r);
        assert!(
            a[0] > 0.0 && a[0] <= 50.0 && (0.0..=1.0).contains(&a[1]),
            "{r:?}"
        );
        let got = crossflow_unmixed_effectiveness_approx(a[0], a[1]).unwrap();
        let err = (got - common::num(&r[t.col("oracle")])).abs();
        let a32: Vec<f32> = common::args(&t, r);
        let got32 = crossflow_unmixed_effectiveness_approx(a32[0], a32[1]).unwrap();
        let err32 = (f64::from(got32) - common::num(&r[t.col("oracle_f32")])).abs();
        assert!(err <= 0.04 && err32 <= 0.04, "{r:?}: {err} {err32}");
        worst = worst.max(err).max(err32);
    }
    eprintln!("approximation grid: largest absolute error {worst:e}");
}

#[test]
fn fresh_points_replay() {
    let t = fresh_table();
    common::finish("fresh_points.tsv f64", &fresh_failures::<f64>(&t, "oracle"));
}

#[test]
fn fresh_points_replay_f32() {
    let t = fresh_table();
    common::finish(
        "fresh_points.tsv f32",
        &fresh_failures::<f32>(&t, "oracle_f32"),
    );
}

/// D2.15: the dispatcher equals the dedicated function, bit for bit, at the fresh inputs.
#[test]
fn fresh_points_effectiveness_dispatch_is_bit_equal() {
    let t = fresh_table();
    let tags = [
        ("counterflow_effectiveness", "counterflow"),
        ("parallel_flow_effectiveness", "parallel_flow"),
        ("crossflow_unmixed_effectiveness", "crossflow_unmixed"),
        ("crossflow_cmax_mixed_effectiveness", "crossflow_cmax_mixed"),
        ("crossflow_cmin_mixed_effectiveness", "crossflow_cmin_mixed"),
        ("crossflow_both_mixed_effectiveness", "crossflow_both_mixed"),
    ];
    let mut checked = 0;
    for r in &t.rows {
        let a: Vec<f64> = common::args(&t, r);
        if let Some((_, tag)) = tags.iter().find(|(f, _)| *f == r[0]) {
            let own = fresh_call(&r[0], "-", &a).unwrap();
            let via = effectiveness(common::arrangement(tag), a[0], a[1]).unwrap();
            assert_eq!(own.to_bits(), via.to_bits(), "{r:?}");
            checked += 1;
        } else if r[0] == "shell_tube_effectiveness" {
            let tag = format!("shell_tube_{}", r[1]);
            let own = fresh_call(&r[0], &r[1], &a).unwrap();
            let via = effectiveness(common::arrangement(&tag), a[0], a[1]).unwrap();
            assert_eq!(own.to_bits(), via.to_bits(), "{r:?}");
            checked += 1;
        }
    }
    assert!(checked >= 70, "{checked}");
}

// D5 binding inventory (row HX-SVERIF-FIX-R2-4). A text check of each binding: the 37 public
// functions of spec/ and the error variants, as the binding source exposes them and as its tests
// name them or replay them from tests/fixtures/values.tsv. It changes no binding file.

type D5Binding = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

const D5_BINDINGS: [D5Binding; 9] = [
    ("c", &["capi/include/ricemath_hx.h"], &["capi/tests"]),
    (
        "wasm",
        &["wasm/src/lib.rs", "wasm/js"],
        &["wasm/tests", "wasm/examples"],
    ),
    ("go", &["go/*.go"], &["go/*_test.go"]),
    (
        "go-cgo",
        &["go/cgo/hthxcgo.go"],
        &["go/cgo/hthxcgo_test.go"],
    ),
    ("python", &["python/ricemath_ht_hx"], &["python/tests"]),
    ("perl", &["perl/lib"], &["perl/t"]),
    (
        "matlab",
        &["matlab/generated", "matlab/src"],
        &["matlab/tests"],
    ),
    ("excel", &["excel/src", "excel/generated"], &["excel/tests"]),
    ("excel-xll", &["excel-xll/src"], &["excel-xll/tests"]),
];

const D5_ERRORS: [&str; 6] = [
    "invalidinput",
    "novalue",
    "noconvergence",
    "nullpointer",
    "panic",
    "unknown",
];

fn d5_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn d5_read_dir(dir: &std::path::Path, out: &mut String) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            d5_read_dir(&p, out);
        } else if let Ok(s) = std::fs::read_to_string(&p) {
            out.push_str(&s);
            out.push('\n');
        }
    }
}

/// Text of the listed paths. `dir/*.go` reads the Go files of `dir` that are not tests;
/// `dir/*_test.go` reads only the test files of `dir`.
fn d5_text(paths: &[&str]) -> String {
    let mut out = String::new();
    for p in paths {
        if let Some((dir, pat)) = p.split_once("/*") {
            let mut files: Vec<_> = std::fs::read_dir(d5_root().join(dir))
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|f| {
                    let n = f.file_name().unwrap().to_string_lossy().into_owned();
                    let test = n.ends_with("_test.go");
                    let go = f.extension().is_some_and(|x| x == "go");
                    go && (test == (pat == "_test.go"))
                })
                .collect();
            files.sort();
            for f in files {
                out.push_str(&std::fs::read_to_string(f).unwrap());
                out.push('\n');
            }
        } else {
            let full = d5_root().join(p);
            if full.is_dir() {
                d5_read_dir(&full, &mut out);
            } else {
                out.push_str(&std::fs::read_to_string(full).unwrap());
            }
        }
    }
    out
}

/// Identifier tokens, lower case, without `_`, without a `rmhxwasm` or `rmhx` prefix and without
/// an `f32` suffix, so that `rm_hx_counterflow_ntu_f32`, `CounterflowNtuF32` and
/// `counterflow_ntu` give one token.
fn d5_tokens(text: &str) -> std::collections::BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map(|t| {
            let mut t = t.to_ascii_lowercase().replace('_', "");
            for pre in ["rmhxwasm", "rmhx"] {
                if let Some(rest) = t.strip_prefix(pre) {
                    t = rest.to_string();
                    break;
                }
            }
            if let Some(rest) = t.strip_suffix("f32") {
                t = rest.to_string();
            }
            t
        })
        .filter(|t| !t.is_empty())
        .collect()
}

fn d5_spec_functions() -> Vec<String> {
    let mut out = Vec::new();
    let mut specs: Vec<_> = std::fs::read_dir(d5_root().join("spec"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    specs.sort();
    for s in specs {
        let text = std::fs::read_to_string(s).unwrap();
        for line in text.lines() {
            if let Some(list) = line.strip_prefix("functions: [") {
                let list = list.trim_end().trim_end_matches(']');
                out.extend(list.split(',').map(|f| f.trim().to_string()));
            }
        }
    }
    out.sort();
    out
}

fn d5_fixture_functions() -> std::collections::BTreeSet<String> {
    let text = std::fs::read_to_string(d5_root().join("tests/fixtures/values.tsv")).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .filter_map(|l| l.split('\t').next())
        .map(str::to_string)
        .collect()
}

/// One inventory line per binding, in the form that docs/sverif/report.md records.
fn d5_inventory() -> Vec<String> {
    let functions = d5_spec_functions();
    let fixture = d5_fixture_functions();
    let mut lines = Vec::new();
    for (binding, src, tests) in D5_BINDINGS {
        let src_tok = d5_tokens(&d5_text(src));
        let test_text = d5_text(tests);
        let test_tok = d5_tokens(&test_text);
        let replays = test_text.contains("values.tsv") || test_text.contains("fixture");
        let key = |f: &str| f.replace('_', "");
        let not_exposed: Vec<&str> = functions
            .iter()
            .filter(|f| !src_tok.contains(&key(f)))
            .map(String::as_str)
            .collect();
        let untested: Vec<&str> = functions
            .iter()
            .filter(|f| {
                let named = test_tok.contains(&key(f));
                let replayed = replays && fixture.contains(f.as_str()) && src_tok.contains(&key(f));
                !(named || replayed)
            })
            .map(String::as_str)
            .collect();
        let has =
            |tok: &std::collections::BTreeSet<String>, e: &str| tok.iter().any(|t| t.contains(e));
        let err_src: Vec<&str> = D5_ERRORS
            .iter()
            .copied()
            .filter(|e| has(&src_tok, e))
            .collect();
        let err_untested: Vec<&str> = err_src
            .iter()
            .copied()
            .filter(|e| !has(&test_tok, e))
            .collect();
        lines.push(format!(
            "D5-inventory {binding}: exposed {}/{}; not exposed: [{}]; untested functions: [{}]; error variants exposed: [{}]; untested error variants: [{}]",
            functions.len() - not_exposed.len(),
            functions.len(),
            not_exposed.join(", "),
            untested.join(", "),
            err_src.join(", "),
            err_untested.join(", "),
        ));
    }
    lines
}

/// D5.1 to D5.20: the report records the inventory of every binding, as this test computes it.
#[test]
fn d5_binding_inventory_matches_report() {
    assert_eq!(d5_spec_functions().len(), 37, "spec/ lists 37 functions");
    let report = std::fs::read_to_string(d5_root().join("docs/sverif/report.md")).unwrap();
    let mut missing = Vec::new();
    for line in d5_inventory() {
        println!("{line}");
        if !report.contains(&line) {
            missing.push(line);
        }
    }
    assert!(
        missing.is_empty(),
        "report.md lacks the inventory lines:\n{}",
        missing.join("\n")
    );
}

// ---- D1, D6, D7: scope, documentation and test meaning (source text checks) ----

fn repo_file(rel: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn rs_files(dir: &str) -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&root) else {
        return out;
    };
    let mut paths: Vec<_> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.extension().is_some_and(|x| x == "rs") {
            let text = std::fs::read_to_string(&p).unwrap();
            out.push((p.file_name().unwrap().to_string_lossy().into_owned(), text));
        }
    }
    out
}

/// Removes all white space, trailing commas before `)` and the `crate::` path prefix.
fn normalize_signature(s: &str) -> String {
    let compact: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    compact.replace(",)", ")").replace("crate::", "")
}

/// The `pub fn` lines of src/*.rs: name, module file and the signature up to the body brace.
fn public_fns() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for (file, text) in rs_files("src") {
        let mut rest = text.as_str();
        while let Some(i) = rest.find("\npub fn ") {
            let tail = &rest[i + 1..];
            let end = tail.find('{').unwrap();
            let sig = tail[..end].trim().to_string();
            let name: String = sig["pub fn ".len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            out.push((name, file.clone(), sig));
            rest = &tail[end..];
        }
    }
    out
}

/// The `functions` names and the `signatures` entries of every spec/*.yaml.
fn spec_entries() -> (Vec<String>, Vec<String>) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    let mut names = Vec::new();
    let mut sigs = Vec::new();
    let mut paths: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    paths.sort();
    for p in paths {
        let text = std::fs::read_to_string(&p).unwrap();
        let mut in_block = false;
        for line in text.lines() {
            if let Some(list) = line.strip_prefix("functions:") {
                let list = list.trim().trim_start_matches('[').trim_end_matches(']');
                names.extend(list.split(',').map(|s| s.trim().to_string()));
                in_block = false;
            } else if let Some(sig) = line.strip_prefix("signatures:") {
                let sig = sig.trim();
                if sig == "|" {
                    in_block = true;
                } else {
                    let sig = sig.trim_matches('"');
                    sigs.extend(sig.split("; pub fn").enumerate().map(|(k, s)| {
                        if k == 0 {
                            s.trim().to_string()
                        } else {
                            format!("pub fn {}", s.trim())
                        }
                    }));
                }
            } else if in_block && line.starts_with("  ") {
                if line.trim().starts_with("pub fn") {
                    sigs.push(line.trim().to_string());
                }
            } else {
                in_block = false;
            }
        }
    }
    (names, sigs)
}

/// D1.1: the 22 functions of the PLAN.md scope are `pub fn` and are re-exported at the root.
#[test]
fn d1_1_scope_functions_are_root_reexports() {
    let lib = normalize_signature(&repo_file("src/lib.rs"));
    let fns: Vec<String> = public_fns().into_iter().map(|f| f.0).collect();
    let scope = [
        "counterflow_effectiveness",
        "parallel_flow_effectiveness",
        "phase_change_effectiveness",
        "counterflow_ntu",
        "parallel_flow_ntu",
        "phase_change_ntu",
        "shell_tube_effectiveness",
        "shell_tube_ntu",
        "crossflow_unmixed_effectiveness",
        "crossflow_unmixed_ntu",
        "crossflow_cmax_mixed_effectiveness",
        "crossflow_cmin_mixed_effectiveness",
        "crossflow_both_mixed_effectiveness",
        "crossflow_cmax_mixed_ntu",
        "crossflow_cmin_mixed_ntu",
        "log_mean_temperature_difference",
        "counterflow_lmtd",
        "parallel_flow_lmtd",
        "shell_tube_correction_factor",
        "shell_tube_max_p",
        "effectiveness",
        "rate",
    ];
    for name in scope {
        assert!(fns.iter().any(|f| f == name), "no pub fn {name}");
        let listed = [",", "{", "::"].iter().any(|pre| {
            [",", "}", ";"]
                .iter()
                .any(|post| lib.contains(&format!("{pre}{name}{post}")))
        });
        assert!(listed, "{name} is not re-exported at the root");
    }
}

/// D1.4 to D1.7 and D1.11: the spec names and the `pub fn` names are the same set (37), and
/// every spec signature equals the source signature (white space, trailing commas and the
/// `crate::` prefix ignored).
#[test]
fn d1_4_spec_signatures_equal_public_fns() {
    let (names, sigs) = spec_entries();
    let fns = public_fns();
    assert_eq!(names.len(), 37, "{names:?}");
    assert_eq!(fns.len(), 37);
    for (name, _, _) in &fns {
        assert!(names.contains(name), "pub fn {name} has no spec");
    }
    assert_eq!(sigs.len(), 37, "{sigs:?}");
    let mut differ = Vec::new();
    for sig in &sigs {
        let name: String = sig["pub fn ".len()..]
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let (_, _, src) = fns.iter().find(|f| f.0 == name).expect("spec fn in src");
        if normalize_signature(sig) != normalize_signature(src) {
            differ.push(format!("spec `{sig}` / src `{src}`"));
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
}

/// D1.2, D1.3, D1.12, D1.13, D1.14: exported types, sealed `Float`, dependencies, unsafe ban,
/// version item.
#[test]
fn d1_types_dependencies_and_version() {
    let lib = repo_file("src/lib.rs");
    assert!(lib.contains("pub use arrangement::{Arrangement, Rating};"));
    assert!(lib.contains("pub use error::Error;"));
    assert!(lib.contains("pub use float::Float;"));
    assert!(lib.contains("#![forbid(unsafe_code)]"));
    assert!(lib.contains("#![cfg_attr(not(feature = \"std\"), no_std)]"));
    assert!(lib.contains("/// The crate version, from `Cargo.toml`."));
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    // D1.2: seven arrangements, the rating fields, the three error variants.
    let all = [
        Arrangement::Counterflow,
        Arrangement::ParallelFlow,
        Arrangement::ShellTube { shell_passes: 1 },
        Arrangement::CrossflowUnmixed,
        Arrangement::CrossflowCmaxMixed,
        Arrangement::CrossflowCminMixed,
        Arrangement::CrossflowBothMixed,
    ];
    assert_eq!(all.len(), 7);
    let r: Rating<f32> = rate(Arrangement::Counterflow, 100.0_f32, 20.0, 2.0, 2.0, 2.0).unwrap();
    let _ = (r.duty, r.t_hot_out, r.t_cold_out);
    let arr = repo_file("src/arrangement.rs");
    let err = repo_file("src/error.rs");
    assert!(arr.contains("#[non_exhaustive]"));
    assert!(err.contains("#[non_exhaustive]"));
    for v in ["InvalidInput", "NoValue", "NoConvergence"] {
        assert!(err.contains(v), "{v}");
    }
    // D1.3: sealed trait with the listed constants.
    let float = repo_file("src/float.rs");
    assert!(float.contains("Sealed"), "Float is not sealed");
    for c in [
        "ZERO",
        "ONE",
        "TWO",
        "HALF",
        "PI",
        "NAN",
        "EPSILON",
        "MAX",
        "MIN_POSITIVE",
        "MANTISSA_DIGITS",
    ] {
        assert!(float.contains(&format!("const {c}")), "{c}");
    }
    // D1.12: libm is the only dependency, no dev-dependency, publish = false.
    let cargo = repo_file("Cargo.toml");
    assert!(cargo.contains("\n[dependencies]\nlibm = \"0.2\"\n\n"));
    assert!(!cargo.contains("dev-dependencies"));
    assert!(cargo.contains("\npublish = false\n"));
}

/// D1.10, D6.9, D7.4: no `todo!`/`unimplemented!`, no machine path, no ignore attribute without a reason.
#[test]
fn d1_10_d6_9_d7_4_source_hygiene() {
    let todo = concat!("todo", "!(");
    let unimpl = concat!("unimplemented", "!(");
    for dir in ["src", "capi/src", "wasm/src"] {
        for (file, text) in rs_files(dir) {
            assert!(
                !text.contains(todo) && !text.contains(unimpl),
                "{dir}/{file}"
            );
            for bad in [concat!("/ho", "me/"), concat!("/da", "ta/")] {
                assert!(!text.contains(bad), "{dir}/{file} names a machine path");
            }
        }
    }
    let bare = concat!("#[ig", "nore]");
    for (file, text) in rs_files("tests") {
        assert!(
            !text.contains(bare),
            "tests/{file}: an ignore attribute without a reason"
        );
    }
}

/// D6.1, D6.3, D6.5: every `pub fn` has a rustdoc with an example and an error section.
#[test]
fn d6_every_public_fn_has_example_and_errors() {
    for (file, text) in rs_files("src") {
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if !line.starts_with("pub fn ") {
                continue;
            }
            let mut doc = Vec::new();
            let mut j = i;
            while j > 0 && (lines[j - 1].starts_with("///") || lines[j - 1].starts_with("#[")) {
                j -= 1;
                doc.push(lines[j]);
            }
            let doc = doc.join("\n");
            assert!(doc.contains("# Examples"), "{file}: {line}");
            assert!(doc.contains("# Errors"), "{file}: {line}");
            assert!(doc.contains("```"), "{file}: {line}");
        }
    }
}
