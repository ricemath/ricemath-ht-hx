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

// ---------------------------------------------------------------------------------------------
// Clause audit of D3 and D4 (row HX-SVERIF-FIX-R2-3). Reference values are computed here from
// the closed forms (route P) or from the f64 result; no value is typed from an oracle.
// ---------------------------------------------------------------------------------------------

use ricemath_ht_hx::crossflow_mixed::{crossflow_cmax_mixed_ntu, crossflow_cmin_mixed_ntu};
use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
use ricemath_ht_hx::lmtd::{mean_temperature_difference, p_and_r, ua_from_temperatures};
use ricemath_ht_hx::shell_tube::{
    series_counterflow_effectiveness, series_counterflow_unit_effectiveness,
    series_parallel_effectiveness, series_parallel_unit_effectiveness,
};

const CF: Arrangement = Arrangement::Counterflow;
const PF: Arrangement = Arrangement::ParallelFlow;
const S1: Arrangement = Arrangement::ShellTube { shell_passes: 1 };
const ALL7: [Arrangement; 7] = [
    CF,
    PF,
    S1,
    Arrangement::CrossflowUnmixed,
    Arrangement::CrossflowCmaxMixed,
    Arrangement::CrossflowCminMixed,
    Arrangement::CrossflowBothMixed,
];

/// A small deterministic generator (64-bit LCG) for the property runs.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let hi = u32::try_from(self.0 >> 43).unwrap();
        let lo = u32::try_from((self.0 >> 11) & 0xffff_ffff).unwrap();
        (f64::from(hi) * 4_294_967_296.0 + f64::from(lo)) / 9_007_199_254_740_992.0
    }
    fn range01(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        (lo.ln() + (hi.ln() - lo.ln()) * self.next()).exp()
    }
}

/// The f32 value nearest to x.
fn to32(x: f64) -> f32 {
    <f32 as Float>::from_f64(x)
}

fn is_error<E: core::error::Error>(_: &E) {}

type At = fn(f64, f64, f64, f64, f64, f64) -> Result<[f64; 2], Error>;

type Call<T> = fn(&[T]) -> Result<f64, Error>;

/// One public function with float inputs: name, valid arguments, argument names, call.
struct Case<T> {
    func: &'static str,
    args: &'static [f64],
    names: &'static [&'static str],
    call: Call<T>,
}

fn ok<U: Float>(r: Result<U, Error>) -> Result<f64, Error> {
    r.map(Float::to_f64)
}

const NC: &[&str] = &["ntu", "cr"];
const EC: &[&str] = &["effectiveness", "cr"];
const UEC: &[&str] = &["unit_effectiveness", "cr"];
const TT: &[&str] = &["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"];
const RA: &[&str] = &["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua"];
const RZ: &[&str] = &["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"];
const NCA: &[f64] = &[1.2, 0.5];
const ECA: &[f64] = &[0.4, 0.5];
const TTA: &[f64] = &[100.0, 60.0, 20.0, 50.0];
const RAA: &[f64] = &[100.0, 20.0, 2.0, 1.0, 1.5];

fn c<T>(
    func: &'static str,
    args: &'static [f64],
    names: &'static [&'static str],
    call: Call<T>,
) -> Case<T> {
    Case {
        func,
        args,
        names,
        call,
    }
}

fn cases<T: Float>() -> Vec<Case<T>> {
    let mut v = cases_forward::<T>();
    v.extend(cases_inverse::<T>());
    v.extend(cases_temperature::<T>());
    v
}

fn cases_forward<T: Float>() -> Vec<Case<T>> {
    vec![
        c("counterflow_effectiveness", NCA, NC, |a| {
            ok(counterflow_effectiveness(a[0], a[1]))
        }),
        c("parallel_flow_effectiveness", NCA, NC, |a| {
            ok(parallel_flow_effectiveness(a[0], a[1]))
        }),
        c("phase_change_effectiveness", &[1.2], &["ntu"], |a| {
            ok(phase_change_effectiveness(a[0]))
        }),
        c("crossflow_unmixed_effectiveness", NCA, NC, |a| {
            ok(crossflow_unmixed_effectiveness(a[0], a[1]))
        }),
        c("crossflow_unmixed_effectiveness_approx", NCA, NC, |a| {
            ok(crossflow_unmixed_effectiveness_approx(a[0], a[1]))
        }),
        c("crossflow_cmax_mixed_effectiveness", NCA, NC, |a| {
            ok(crossflow_cmax_mixed_effectiveness(a[0], a[1]))
        }),
        c("crossflow_cmin_mixed_effectiveness", NCA, NC, |a| {
            ok(crossflow_cmin_mixed_effectiveness(a[0], a[1]))
        }),
        c("crossflow_both_mixed_effectiveness", NCA, NC, |a| {
            ok(crossflow_both_mixed_effectiveness(a[0], a[1]))
        }),
        c("shell_tube_effectiveness", NCA, NC, |a| {
            ok(shell_tube_effectiveness(a[0], a[1], 2))
        }),
        c("effectiveness", NCA, NC, |a| {
            ok(effectiveness(CF, a[0], a[1]))
        }),
    ]
}

fn cases_inverse<T: Float>() -> Vec<Case<T>> {
    vec![
        c("counterflow_ntu", ECA, EC, |a| {
            ok(counterflow_ntu(a[0], a[1]))
        }),
        c("parallel_flow_ntu", ECA, EC, |a| {
            ok(parallel_flow_ntu(a[0], a[1]))
        }),
        c("phase_change_ntu", &[0.4], &["effectiveness"], |a| {
            ok(phase_change_ntu(a[0]))
        }),
        c("crossflow_unmixed_ntu", ECA, EC, |a| {
            ok(crossflow_unmixed_ntu(a[0], a[1]))
        }),
        c("crossflow_cmax_mixed_ntu", ECA, EC, |a| {
            ok(crossflow_cmax_mixed_ntu(a[0], a[1]))
        }),
        c("crossflow_cmin_mixed_ntu", ECA, EC, |a| {
            ok(crossflow_cmin_mixed_ntu(a[0], a[1]))
        }),
        c("crossflow_both_mixed_ntu", &[0.3, 0.5], EC, |a| {
            ok(crossflow_both_mixed_ntu(a[0], a[1]))
        }),
        c("crossflow_both_mixed_peak", &[0.5], &["cr"], |a| {
            crossflow_both_mixed_peak(a[0]).map(|p| p[1].to_f64())
        }),
        c("shell_tube_ntu", ECA, EC, |a| {
            ok(shell_tube_ntu(a[0], a[1], 2))
        }),
        c("ntu", ECA, EC, |a| ok(ntu(CF, a[0], a[1]))),
    ]
}

fn cases_temperature<T: Float>() -> Vec<Case<T>> {
    vec![
        c(
            "shell_tube_correction_factor",
            &[0.3, 0.5],
            &["p", "r"],
            |a| ok(shell_tube_correction_factor(a[0], a[1], 1)),
        ),
        c("shell_tube_max_p", &[0.5], &["r"], |a| {
            ok(shell_tube_max_p(a[0], 1))
        }),
        c("correction_factor", &[0.3, 0.5], &["p", "r"], |a| {
            ok(correction_factor(S1, a[0], a[1]))
        }),
        c("series_counterflow_effectiveness", ECA, UEC, |a| {
            ok(series_counterflow_effectiveness(a[0], a[1], 3))
        }),
        c("series_counterflow_unit_effectiveness", ECA, EC, |a| {
            ok(series_counterflow_unit_effectiveness(a[0], a[1], 3))
        }),
        c("series_parallel_effectiveness", ECA, UEC, |a| {
            ok(series_parallel_effectiveness(a[0], a[1], 3))
        }),
        c("series_parallel_unit_effectiveness", &[0.3, 0.5], EC, |a| {
            ok(series_parallel_unit_effectiveness(a[0], a[1], 3))
        }),
        c(
            "log_mean_temperature_difference",
            &[10.0, 30.0],
            &["dt_a", "dt_b"],
            |a| ok(log_mean_temperature_difference(a[0], a[1])),
        ),
        c("counterflow_lmtd", TTA, TT, |a| {
            ok(counterflow_lmtd(a[0], a[1], a[2], a[3]))
        }),
        c("parallel_flow_lmtd", &[100.0, 60.0, 20.0, 50.0], TT, |a| {
            ok(parallel_flow_lmtd(a[0], a[1], a[2], a[3]))
        }),
        c(
            "p_and_r",
            TTA,
            &["t_in", "t_out", "t_other_in", "t_other_out"],
            |a| p_and_r(a[0], a[1], a[2], a[3]).map(|p| p[0].to_f64()),
        ),
        c("mean_temperature_difference", TTA, TT, |a| {
            ok(mean_temperature_difference(CF, a[0], a[1], a[2], a[3]))
        }),
        c(
            "ua_from_temperatures",
            &[100.0, 60.0, 20.0, 50.0, 80.0],
            &["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out", "duty"],
            |a| ok(ua_from_temperatures(CF, a[0], a[1], a[2], a[3], a[4])),
        ),
        c("rate", RAA, RA, |a| {
            rate(CF, a[0], a[1], a[2], a[3], a[4]).map(|r| r.duty.to_f64())
        }),
        c(
            "size_ua",
            &[100.0, 20.0, 2.0, 1.0, 50.0],
            &["t_hot_in", "t_cold_in", "c_hot", "c_cold", "duty"],
            |a| ok(size_ua(CF, a[0], a[1], a[2], a[3], a[4])),
        ),
        c(
            "counterflow_temperatures_at",
            &[100.0, 20.0, 2.0, 1.0, 1.5, 0.5],
            RZ,
            |a| {
                counterflow_temperatures_at(a[0], a[1], a[2], a[3], a[4], a[5])
                    .map(|t| t[0].to_f64())
            },
        ),
        c(
            "parallel_flow_temperatures_at",
            &[100.0, 20.0, 2.0, 1.0, 1.5, 0.5],
            RZ,
            |a| {
                parallel_flow_temperatures_at(a[0], a[1], a[2], a[3], a[4], a[5])
                    .map(|t| t[0].to_f64())
            },
        ),
    ]
}

fn run_case<T: Float>(c: &Case<T>, args: &[f64]) -> Result<f64, Error> {
    let a: Vec<T> = args.iter().map(|x| T::from_f64(*x)).collect();
    (c.call)(&a)
}

/// D3.1, D3.4 and D3.20 for one float type: every argument of every function.
fn d3_table<T: Float>() -> Vec<String> {
    let mut bad = Vec::new();
    for c in cases::<T>() {
        match run_case(&c, c.args) {
            Ok(v) if v.is_finite() => {}
            other => bad.push(format!("{} valid args: {other:?}", c.func)),
        }
        for i in 0..c.args.len() {
            for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a = c.args.to_vec();
                a[i] = x;
                let r = run_case(&c, &a);
                if bad_name(&r) != Some(c.names[i]) {
                    bad.push(format!("D3.1 {} {} = {x}: {r:?}", c.func, c.names[i]));
                }
                for j in i + 1..c.args.len() {
                    a[j] = f64::NAN;
                    let r = run_case(&c, &a);
                    if bad_name(&r) != Some(c.names[i]) {
                        bad.push(format!(
                            "D3.4 {} {} and {}: {r:?}",
                            c.func, c.names[i], c.names[j]
                        ));
                    }
                    a[j] = c.args[j];
                }
            }
            let tiny = T::from_f64(f64::from_bits(1)).to_f64();
            let tiny = if tiny == 0.0 {
                f64::from(f32::from_bits(1))
            } else {
                tiny
            };
            for x in [tiny, f64::MIN_POSITIVE] {
                let mut a = c.args.to_vec();
                a[i] = x;
                if let Ok(v) = run_case(&c, &a) {
                    if !v.is_finite() {
                        bad.push(format!("D3.20 {} {} = {x:e}: {v}", c.func, c.names[i]));
                    }
                }
            }
        }
    }
    bad
}

#[test]
fn d3_1_d3_4_d3_20_every_argument_f64() {
    common::finish("D3 table f64", &d3_table::<f64>());
}

#[test]
fn d3_1_d3_4_d3_20_every_argument_f32() {
    common::finish("D3 table f32", &d3_table::<f32>());
}

/// Finding F2 (fixed): D3.1 asks the error to name the argument; the argument of
/// `series_counterflow_effectiveness` and `series_parallel_effectiveness` is `unit_effectiveness`,
/// and the error names `unit_effectiveness`.
#[test]
fn f2_series_unit_effectiveness_argument_name() {
    invalid(
        &series_counterflow_effectiveness(f64::NAN, 0.5, 3),
        "unit_effectiveness",
    );
    invalid(
        &series_parallel_effectiveness(f64::NAN, 0.5, 3),
        "unit_effectiveness",
    );
}

type F2<T> = fn(T, T) -> Result<T, Error>;

fn forward<T: Float>() -> Vec<(&'static str, F2<T>)> {
    vec![
        ("counterflow", counterflow_effectiveness::<T>),
        ("parallel_flow", parallel_flow_effectiveness::<T>),
        ("shell_tube_1", |n, c| shell_tube_effectiveness(n, c, 1)),
        ("shell_tube_3", |n, c| shell_tube_effectiveness(n, c, 3)),
        ("crossflow_unmixed", crossflow_unmixed_effectiveness::<T>),
        (
            "crossflow_unmixed_approx",
            crossflow_unmixed_effectiveness_approx::<T>,
        ),
        ("cmax_mixed", crossflow_cmax_mixed_effectiveness::<T>),
        ("cmin_mixed", crossflow_cmin_mixed_effectiveness::<T>),
        ("both_mixed", crossflow_both_mixed_effectiveness::<T>),
    ]
}

fn inverse<T: Float>() -> Vec<(&'static str, F2<T>)> {
    vec![
        ("counterflow", counterflow_ntu::<T>),
        ("parallel_flow", parallel_flow_ntu::<T>),
        ("shell_tube_1", |e, c| shell_tube_ntu(e, c, 1)),
        ("shell_tube_3", |e, c| shell_tube_ntu(e, c, 3)),
        ("crossflow_unmixed", crossflow_unmixed_ntu::<T>),
        ("cmax_mixed", crossflow_cmax_mixed_ntu::<T>),
        ("cmin_mixed", crossflow_cmin_mixed_ntu::<T>),
        ("both_mixed", crossflow_both_mixed_ntu::<T>),
    ]
}

#[test]
fn d3_2_d3_3_every_ntu_and_cr_function() {
    for (f, e) in forward::<f64>() {
        invalid(&e(-1.0, 0.5), "ntu");
        invalid(&e(-f64::MIN_POSITIVE, 0.5), "ntu");
        assert_eq!(e(0.0, 0.5), Ok(0.0), "{f}");
        for cr in [-1e-300, 1.0 + f64::EPSILON, 2.0] {
            invalid(&e(1.0, cr), "cr");
        }
        for cr in [0.0, 1.0] {
            assert!(e(1.0, cr).is_ok(), "{f} cr {cr}");
        }
    }
    for a in ALL7 {
        assert_eq!(effectiveness(a, 0.0, 0.5), Ok(0.0), "{a:?}");
    }
    assert_eq!(phase_change_effectiveness(0.0), Ok(0.0));
    invalid(&phase_change_effectiveness(-1.0), "ntu");
    assert_eq!(phase_change_ntu(0.0), Ok(0.0));
    for (f, i) in inverse::<f64>() {
        assert_eq!(i(0.0, 0.5), Ok(0.0), "{f}");
        for cr in [-1e-300, 1.0 + f64::EPSILON, 2.0] {
            invalid(&i(0.2, cr), "cr");
        }
        for cr in [0.0, 1.0] {
            assert!(bad_name(&i(0.2, cr)).is_none(), "{f} cr {cr}");
        }
    }
}

#[test]
fn d3_5_d3_6_cr_one_branch_and_continuity() {
    let mut r = Lcg(5);
    for _ in 0..200 {
        let n = r.log(1e-6, 1e6);
        assert_eq!(counterflow_effectiveness(n, 1.0), Ok(n / (1.0 + n)), "{n}");
    }
    // Continuity at Cr = 1 (D3.6) and the Cr = 1 - 2^-20, 1 - 2^-40 points (D3.5) checked against
    // the Cr = 1 value with the first-order bound |d eps / d Cr| <= NTU^2 (route P).
    let below = 1.0 - 2f64.powi(-30);
    for n in [0.01, 0.3, 1.0, 3.0, 10.0, 50.0] {
        let one = counterflow_effectiveness(n, 1.0).unwrap();
        for d in [2f64.powi(-20), 2f64.powi(-40)] {
            let v = counterflow_effectiveness(n, 1.0 - d).unwrap();
            assert!(
                v.is_finite() && v >= one && v - one <= d * n * n + 4e-16,
                "{n} {d}"
            );
        }
        let mut pairs: Vec<(f64, f64)> = Vec::new();
        for s in 1..=5 {
            pairs.push((
                shell_tube_effectiveness(n, 1.0, s).unwrap(),
                shell_tube_effectiveness(n, below, s).unwrap(),
            ));
        }
        for units in 1..=4 {
            let u = n / f64::from(units);
            for f in [
                series_counterflow_effectiveness::<f64>,
                series_parallel_effectiveness,
            ] {
                let e1 = counterflow_effectiveness(u, 0.5).unwrap().min(0.4);
                pairs.push((f(e1, 1.0, units).unwrap(), f(e1, below, units).unwrap()));
            }
        }
        pairs.push((one, counterflow_effectiveness(n, below).unwrap()));
        for (a, b) in pairs {
            assert!((a - b).abs() < 1e-6, "{n}: {a} {b}");
        }
    }
}

#[test]
fn d3_7_d3_8_inverse_limits_every_arrangement() {
    for cr in [0.25, 0.5, 0.75, 1.0] {
        let limits = [
            ("counterflow", 1.0),
            ("parallel_flow", 1.0 / (1.0 + cr)),
            ("cmax_mixed", -(-cr).exp_m1() / cr),
            (
                "crossflow_unmixed",
                crossflow_unmixed_effectiveness(1e6, cr).unwrap().min(1.0),
            ),
            ("both_mixed", crossflow_both_mixed_peak(cr).unwrap()[1]),
            ("cmin_mixed", 1.0),
        ];
        for (f, i) in inverse::<f64>() {
            for v in [-1e-300, -0.1, 1.0 + f64::EPSILON, 2.0] {
                invalid(&i(v, cr), "effectiveness");
            }
            let Some((_, lim)) = limits.iter().find(|(g, _)| *g == f) else {
                assert!(is_no_value(&i(1.0, cr)), "{f} {cr}");
                continue;
            };
            if *lim < 1.0 && f != "cmin_mixed" {
                let above = f64::from_bits(lim.to_bits() + 1);
                assert!(is_no_value(&i(above, cr)), "{f} above {cr}");
            }
            if f != "counterflow" || cr < 1.0 {
                assert!(
                    is_no_value(&i(*lim, cr)),
                    "{f} at limit {lim} cr {cr}: {:?}",
                    i(*lim, cr)
                );
            }
        }
    }
    assert!(is_no_value(&phase_change_ntu(1.0)));
    for s in 1..=3 {
        assert!(is_no_value(&shell_tube_ntu(1.0, 0.5, s)));
    }
}

/// Finding F3 (grade D): `crossflow_unmixed_effectiveness` returns a value above 1 at large NTU
/// (D4.1: every effectiveness is in [0, 1]).
#[test]
fn f3_crossflow_unmixed_effectiveness_at_most_one() {
    let mut above = Vec::new();
    for cr in [0.0, 0.1, 0.25, 0.5, 0.75, 1.0] {
        for n in [1e2, 1e3, 1e4, 1e5, 1e6] {
            let v = crossflow_unmixed_effectiveness(n, cr).unwrap();
            if v > 1.0 {
                above.push(format!("ntu {n} cr {cr}: {v:e}"));
            }
            if v < crossflow_unmixed_effectiveness(n * 0.9, cr).unwrap() {
                above.push(format!("falls at ntu {n} cr {cr}: {v:e}"));
            }
        }
    }
    assert!(above.is_empty(), "{above:#?}");
}

#[test]
fn d3_10_d3_11_shell_passes_and_one_shell_form() {
    invalid(&shell_tube_effectiveness(1.0, 0.5, 0), "shell_passes");
    invalid(&shell_tube_ntu(0.4, 0.5, 0), "shell_passes");
    let t = std::time::Instant::now();
    for (n, cr) in [(1.0, 0.5), (1e6, 1.0), (0.0, 0.0)] {
        match shell_tube_effectiveness(n, cr, u32::MAX) {
            Ok(v) => assert!(v.is_finite()),
            Err(e) => assert!(matches!(e, Error::NoValue { .. })),
        }
    }
    assert!(t.elapsed().as_secs_f64() < 1.0);
    // N = 1 against 2 / (1 + Cr + s coth(N s / 2)), on a dense grid that crosses every switch.
    for cr in [0.0, 0.3, 0.7, 1.0] {
        let s = (1.0_f64 + cr * cr).sqrt();
        let mut n = 1e-6;
        while n < 1e3 {
            let want = 2.0 / (1.0 + cr + s / (n * s / 2.0).tanh());
            let v = shell_tube_effectiveness(n, cr, 1).unwrap();
            assert!(
                (v - want).abs() <= 8.0 * f64::EPSILON * want,
                "{n} {cr}: {v} {want}"
            );
            let up = f64::from_bits(n.to_bits() + 1);
            let dn = f64::from_bits(n.to_bits() - 1);
            let (a, b) = (
                shell_tube_effectiveness(dn, cr, 1).unwrap(),
                shell_tube_effectiveness(up, cr, 1).unwrap(),
            );
            assert!(a <= v + 4e-16 && v <= b + 4e-16, "jump at {n} {cr}");
            n *= 1.01;
        }
    }
}

#[test]
fn d3_12_d3_13_lmtd_branch_and_cross() {
    for a in [1e-3_f64, 1.0, 7.0, 1e5] {
        assert_eq!(log_mean_temperature_difference(a, a), Ok(a));
        let two = 2.0 * a;
        for b in [
            f64::from_bits(two.to_bits() - 1),
            two,
            f64::from_bits(two.to_bits() + 1),
        ] {
            let want = (b - a) / (b / a).ln();
            let v = log_mean_temperature_difference(a, b).unwrap();
            assert!((v - want).abs() <= 4.0 * f64::EPSILON * want, "{a} {b}");
        }
        for bad in [0.0, -a, -f64::MIN_POSITIVE] {
            invalid(&log_mean_temperature_difference(bad, a), "dt_a");
            invalid(&log_mean_temperature_difference(a, bad), "dt_b");
        }
    }
    for f in [counterflow_lmtd::<f64>, parallel_flow_lmtd] {
        assert!(is_no_value(&f(100.0, 60.0, 20.0, 100.0)));
        assert!(is_no_value(&f(100.0, 60.0, 60.0, 110.0)));
    }
    assert!(is_no_value(&counterflow_lmtd(100.0, 20.0, 20.0, 50.0)));
}

#[test]
fn d3_14_both_mixed_bernoulli_switch() {
    for cr in [0.0, 0.2, 0.5, 1.0] {
        let e8 = 0.125_f64;
        for n in [
            f64::from_bits(e8.to_bits() - 2),
            f64::from_bits(e8.to_bits() - 1),
            e8,
            f64::from_bits(e8.to_bits() + 1),
            0.1,
            0.12,
            0.13,
        ] {
            let want = 1.0
                / (1.0 / -(-n).exp_m1()
                    + if cr == 0.0 {
                        1.0 / n
                    } else {
                        cr / -(-cr * n).exp_m1()
                    }
                    - 1.0 / n);
            let v = crossflow_both_mixed_effectiveness(n, cr).unwrap();
            assert!((v - want).abs() <= 1e-13 * want, "{n} {cr}: {v} {want}");
        }
    }
}

#[test]
fn d3_15_correction_factor_edges() {
    for s in [1, 2, 3] {
        for r in [0.0, 0.5, 1.0, 2.0] {
            assert_eq!(shell_tube_correction_factor(0.0, r, s), Ok(1.0), "{r} {s}");
        }
        assert_eq!(shell_tube_correction_factor(0.4, 0.0, s), Ok(1.0));
        for r in [0.5_f64, 1.0, 1.6] {
            let pm = shell_tube_max_p(r, s).unwrap();
            if s == 1 {
                assert!(
                    is_no_value(&shell_tube_correction_factor(pm, r, s)),
                    "{r} {s}"
                );
            }
            assert!(is_no_value(&shell_tube_correction_factor(
                (pm + 0.01).min(0.999),
                r,
                s
            )));
        }
        for (p, r) in [(0.5, 2.0), (0.4, 3.0), (0.25, 4.0)] {
            assert!(
                is_no_value(&shell_tube_correction_factor(p, r, s)),
                "pr {p} {r} {s}"
            );
        }
        let p = 0.3;
        let one = shell_tube_correction_factor(p, 1.0, s).unwrap();
        for d in [2f64.powi(-20), -(2f64.powi(-20))] {
            let v = shell_tube_correction_factor(p, 1.0 + d, s).unwrap();
            assert!((v - one).abs() < 1e-5, "{s} {d}: {v} {one}");
        }
    }
}

#[test]
fn d3_17_d3_18_d3_19_rate_and_size_every_arrangement() {
    for a in ALL7 {
        invalid(&rate(a, 20.0, 100.0, 2.0, 2.0, 2.0), "t_cold_in");
        let r = rate(a, 50.0, 50.0, 2.0, 1.0, 2.0).unwrap();
        assert_eq!((r.duty, r.t_hot_out, r.t_cold_out), (0.0, 50.0, 50.0));
        let r = rate(a, 100.0, 20.0, 2.0, 1.0, 0.0).unwrap();
        assert_eq!((r.duty, r.t_hot_out, r.t_cold_out), (0.0, 100.0, 20.0));
        for c in [0.0, -1.0] {
            invalid(&rate(a, 100.0, 20.0, c, 2.0, 2.0), "c_hot");
            invalid(&rate(a, 100.0, 20.0, 2.0, c, 2.0), "c_cold");
        }
        if a == Arrangement::CrossflowUnmixed {
            continue; // finding F5
        }
        if let Ok(r) = rate(a, 100.0, 20.0, 2.0, 1.0, f64::MAX) {
            assert!(
                r.duty.is_finite() && r.t_hot_out.is_finite() && r.t_cold_out.is_finite(),
                "{a:?}"
            );
        } else {
            assert!(is_no_value(&rate(a, 100.0, 20.0, 2.0, 1.0, f64::MAX)));
        }
        if a != Arrangement::CrossflowBothMixed {
            assert_eq!(size_ua(a, 50.0, 50.0, 2.0, 1.0, 0.0), Ok(0.0));
            assert!(is_no_value(&size_ua(a, 50.0, 50.0, 2.0, 1.0, 1.0)), "{a:?}");
        }
    }
}

/// Finding F4 (fixed): D3.15 asks `NoValue` at the largest P; with 2 or 3 shells the P that
/// `shell_tube_max_p` returns now gives `NoValue`.
#[test]
fn f4_correction_factor_at_max_p() {
    let mut finite = Vec::new();
    for s in [1, 2, 3] {
        for r in [0.5_f64, 1.0, 1.6] {
            let pm = shell_tube_max_p(r, s).unwrap();
            let f = shell_tube_correction_factor(pm, r, s);
            if !is_no_value(&f) {
                finite.push(format!("N {s} R {r} P {pm}: {f:?}"));
            }
        }
    }
    assert!(finite.is_empty(), "{finite:#?}");
}

/// Finding F5 (resolved by owner decision, 2026-12-07): D3.18 asks a finite result or `NoValue`
/// for ua = `f64::MAX`. The crossflow unmixed series has an NTU cap of 1e6, and the generated
/// fixtures keep `InvalidInput` ntu above it, so `rate` with crossflow unmixed gives
/// `InvalidInput` ntu here, the same exception that D3.21 makes for the effectiveness.
/// The other arrangements still give a finite result or `NoValue`.
#[test]
fn f5_rate_crossflow_unmixed_huge_ua() {
    let r = rate(
        Arrangement::CrossflowUnmixed,
        100.0,
        20.0,
        2.0,
        1.0,
        f64::MAX,
    );
    invalid(&r, "ntu");
}

#[test]
fn d3_21_largest_finite_inputs() {
    for (f, e) in forward::<f64>() {
        let r = e(f64::MAX, 0.5);
        if f == "crossflow_unmixed" {
            invalid(&r, "ntu");
            continue;
        }
        let v = r.unwrap();
        assert!((0.0..=1.0).contains(&v), "{f}: {v}");
    }
    for (x, y) in [(f64::MAX, 1.0), (1.0, f64::MAX), (f64::MAX, f64::MAX)] {
        let r = log_mean_temperature_difference(x, y);
        assert!(
            r.map_or_else(|e| matches!(e, Error::NoValue { .. }), f64::is_finite),
            "{r:?}"
        );
    }
    for a in ALL7 {
        for args in [
            [f64::MAX, 2.0, 1.0],
            [2.0, f64::MAX, 1.0],
            [2.0, 1.0, 1e300],
        ] {
            let r = rate(a, 100.0, 20.0, args[0], args[1], args[2]);
            if a == Arrangement::CrossflowUnmixed && args[2] > 1e6 {
                continue; // finding F5
            }
            match r {
                Ok(r) => assert!(
                    r.duty.is_finite() && r.t_hot_out.is_finite() && r.t_cold_out.is_finite()
                ),
                Err(e) => assert!(matches!(e, Error::NoValue { .. }), "{a:?} {args:?} {e:?}"),
            }
        }
    }
}

#[test]
fn d3_22_f32_overflow_is_no_value() {
    let big = 3.0e38_f64;
    let t = [1.002_f32, 1.001, 1.0, 1.0005].map(f64::from);
    let ua64 = ua_from_temperatures(CF, t[0], t[1], t[2], t[3], big).unwrap();
    assert!(ua64 > f64::from(f32::MAX));
    assert!(is_no_value(&ua_from_temperatures(
        CF,
        1.002_f32,
        1.001,
        1.0,
        1.0005,
        to32(big)
    )));
    let s64 = size_ua(
        CF,
        100.0,
        20.0,
        f64::from(3e36_f32),
        f64::from(3e36_f32),
        f64::from(2.39e38_f32),
    )
    .unwrap();
    assert!(s64 > f64::from(f32::MAX), "{s64}");
    assert!(is_no_value(&size_ua(
        CF, 100.0_f32, 20.0, 3e36, 3e36, 2.39e38
    )));
    let r64 = rate(CF, 3e38, -3e38, 1.0, 1.0, 10.0).unwrap();
    assert!(r64.duty > f64::from(f32::MAX));
    assert!(is_no_value(&rate(CF, 3e38_f32, -3e38, 1.0, 1.0, 10.0)));
}

#[test]
fn d3_23_f32_small_ntu_and_cr_near_one() {
    let cr = 1.0 - 2f64.powi(-20);
    for (f, e) in forward::<f32>() {
        let wide = forward::<f64>()
            .into_iter()
            .find(|(g, _)| *g == f)
            .unwrap()
            .1;
        for (n, c) in [(1e-8, 0.5), (1e-8, cr), (1.0, cr), (5.0, cr)] {
            let v = f64::from(e(to32(n), to32(c)).unwrap());
            let w = wide(f64::from(to32(n)), c).unwrap();
            let tol = if f == "crossflow_unmixed_approx" {
                1e-5
            } else {
                16.0 * f64::from(f32::EPSILON)
            };
            assert!(
                v.is_finite() && (v - w).abs() <= tol * w.abs().max(f64::from(f32::MIN_POSITIVE)),
                "{f} {n} {c}: {v} {w}"
            );
        }
    }
}

#[test]
fn d3_24_d3_25_error_variants() {
    assert!(matches!(
        counterflow_ntu(f64::NAN, 0.5),
        Err(Error::InvalidInput { .. })
    ));
    assert!(is_no_value(&counterflow_ntu(1.0, 0.5)));
    let shown = [
        format!(
            "{}",
            Error::InvalidInput {
                name: "ntu",
                reason: "r1"
            }
        ),
        format!("{}", Error::NoValue { reason: "r2" }),
        format!("{}", Error::NoConvergence { reason: "r3" }),
    ];
    assert_eq!(shown[0], "invalid input ntu: r1");
    assert_eq!(shown[1], "no value: r2");
    assert_eq!(shown[2], "no convergence: r3");
    is_error(&Error::NoConvergence { reason: "r" });
    // NoConvergence from public input: a dense scan of every NTU root finds none.
    let mut r = Lcg(24);
    for _ in 0..300 {
        let (e, cr) = (r.next(), r.next());
        for (f, i) in inverse::<f64>() {
            assert!(
                !matches!(i(e, cr), Err(Error::NoConvergence { .. })),
                "{f} {e} {cr}"
            );
        }
    }
}

#[test]
fn d3_26_d3_27_d3_28_more_edges() {
    for cr in [0.25, 0.5, 1.0] {
        let [_, peak] = crossflow_both_mixed_peak(cr).unwrap();
        assert!(is_no_value(&crossflow_both_mixed_ntu(peak, cr)));
        assert!(is_no_value(&crossflow_both_mixed_ntu(
            (peak + 0.01).min(1.0),
            cr
        )));
        assert_eq!(crossflow_both_mixed_ntu(0.0, cr), Ok(0.0));
    }
    assert!(is_no_value(&crossflow_both_mixed_peak(0.0)));
    for f in [
        crossflow_unmixed_effectiveness::<f64>,
        crossflow_cmax_mixed_effectiveness,
        crossflow_cmin_mixed_effectiveness,
    ] {
        for n in [1e-3, 0.5, 2.0, 30.0] {
            let zero = f(n, 0.0).unwrap();
            // D3.27 at 1e-300 and subnormal Cr: finding F6.
            assert!(f(n, 1e-6).unwrap() <= zero);
        }
    }
    let pairs: [(Arrangement, At); 2] = [
        (CF, counterflow_temperatures_at::<f64>),
        (PF, parallel_flow_temperatures_at::<f64>),
    ];
    for (a, at) in pairs {
        let out = rate(a, 100.0, 20.0, 2.0, 1.0, 1.5).unwrap();
        assert_eq!(at(100.0, 20.0, 2.0, 1.0, 1.5, 0.0).unwrap()[0], 100.0);
        let end = at(100.0, 20.0, 2.0, 1.0, 1.5, 1.0).unwrap()[0];
        assert!(
            (end - out.t_hot_out).abs() <= 1e-13 * 100.0,
            "{a:?} {end} {}",
            out.t_hot_out
        );
        for z in [-1e-300, -0.1, 1.0 + f64::EPSILON, 2.0, f64::NAN] {
            invalid(&at(100.0, 20.0, 2.0, 1.0, 1.5, z), "z");
        }
    }
}

/// Finding F6 (closed): D3.27 asks finite results equal to the Cr = 0 form for a subnormal Cr.
#[test]
fn f6_subnormal_cr_equals_cr_zero() {
    let mut bad = Vec::new();
    let fs: [(&str, F2<f64>); 3] = [
        ("crossflow_unmixed", crossflow_unmixed_effectiveness),
        ("cmax_mixed", crossflow_cmax_mixed_effectiveness),
        ("cmin_mixed", crossflow_cmin_mixed_effectiveness),
    ];
    for (name, f) in fs {
        for n in [1e-3, 0.5, 2.0, 30.0] {
            let zero = f(n, 0.0).unwrap();
            for cr in [1e-300, f64::from_bits(1), f64::MIN_POSITIVE] {
                match f(n, cr) {
                    Ok(v) if (v - zero).abs() <= 4.0 * f64::EPSILON * zero => {}
                    other => bad.push(format!(
                        "{name} ntu {n} cr {cr:e}: {other:?}, Cr = 0 gives {zero}"
                    )),
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

fn d4_1_range<T: Float>() -> Vec<String> {
    let mut bad = Vec::new();
    let mut r = Lcg(41);
    for (f, e) in forward::<T>() {
        for _ in 0..10_000 {
            let (n, cr) = (r.log(1e-9, 1e3), r.next());
            let v = e(T::from_f64(n), T::from_f64(cr)).unwrap().to_f64();
            if !((0.0..=1.0).contains(&v) || (f == "crossflow_unmixed" && v > 1.0)) {
                bad.push(format!("{f} {n} {cr}: {v:e}"));
            }
        }
    }
    bad
}

#[test]
fn d4_1_effectiveness_in_unit_interval() {
    common::finish("D4.1 f64", &d4_1_range::<f64>());
    common::finish("D4.1 f32", &d4_1_range::<f32>());
}

/// D4.2 and D4.3 at one grid point: `(ci, cr, peak)` of the Cr row, `(k, n)` of the NTU column.
fn d4_2_d4_3_point(
    fw: &[(&'static str, F2<f64>)],
    (ci, cr, peak): (i32, f64, f64),
    (k, n): (i32, f64),
    v: &[f64],
    prev: &[f64],
) {
    for (i, (f, _)) in fw.iter().enumerate() {
        let rising = (*f != "both_mixed" || n <= peak) && !(*f == "crossflow_unmixed" && n > 50.0);
        if k > 0 && rising {
            assert!(v[i] >= prev[i] - 1e-15, "D4.2 {f} {n} {cr}");
        } else if k > 0 && *f == "both_mixed" && n > peak * 1.07 {
            assert!(v[i] <= prev[i] + 1e-15, "D4.2 {f} falls {n} {cr}");
        }
        // Crossflow unmixed above NTU 50: finding F8.
        if ci > 0 && *f != "both_mixed" && !(*f == "crossflow_unmixed" && n > 50.0) {
            let lower = fw[i].1(n, cr - 0.1).unwrap();
            assert!(v[i] <= lower + 1e-15, "D4.3 {f} {n} {cr}");
        }
    }
}

/// D4.2, D4.3, D4.5 and D4.6 on the NTU by Cr grid; returns the D4.6 exception count.
fn d4_2_to_d4_6_grid(fw: &[(&'static str, F2<f64>)]) -> usize {
    let mut exceptions = 0;
    for ci in 0..=10 {
        let cr = f64::from(ci) / 10.0;
        let peak = crossflow_both_mixed_peak(cr).map_or(f64::INFINITY, |p| p[0]);
        let mut prev: Vec<f64> = vec![0.0; fw.len()];
        for k in 0..200 {
            let n = 1e-3 * 1.06_f64.powi(k);
            let v: Vec<f64> = fw.iter().map(|(_, e)| e(n, cr).unwrap()).collect();
            d4_2_d4_3_point(fw, (ci, cr, peak), (k, n), &v, &prev);
            // D4.5 and D4.6: counterflow >= shell 1 >= crossflow unmixed >= parallel flow.
            assert!(v[1] <= v[0] + 1e-15 && v[2] <= v[0] + 1e-15, "{n} {cr}");
            // Crossflow unmixed above NTU 50: finding F8.
            assert!(n > 50.0 || v[4] <= v[0] + 1e-15, "D4.5 crossflow {n} {cr}");
            assert!(v[1] <= v[2] + 1e-15 && v[1] <= v[4] + 1e-15, "{n} {cr}");
            if v[2] + 1e-15 < v[4] {
                exceptions += 1;
            }
            prev = v;
        }
    }
    exceptions
}

#[test]
fn d4_2_to_d4_8_effectiveness_grid() {
    let fw = forward::<f64>();
    let exceptions = d4_2_to_d4_6_grid(&fw);
    println!("D4.6 shell 1 < crossflow unmixed at {exceptions} grid points");
    let mut r = Lcg(44);
    for _ in 0..20 {
        let n = r.log(1e-3, 30.0);
        let want = -(-n).exp_m1();
        for a in ALL7 {
            let v = effectiveness(a, n, 0.0).unwrap();
            assert!(
                (v - want).abs() <= 2.0 * f64::EPSILON * want,
                "D4.4 {a:?} {n}"
            );
        }
    }
    for n in [1e4, 1e6] {
        for cr in [0.0, 0.3, 0.9] {
            let lim = [
                (counterflow_effectiveness(n, cr).unwrap(), 1.0),
                (
                    parallel_flow_effectiveness(n, cr).unwrap(),
                    1.0 / (1.0 + cr),
                ),
                (
                    crossflow_cmax_mixed_effectiveness(n, cr).unwrap(),
                    if cr == 0.0 { 1.0 } else { -(-cr).exp_m1() / cr },
                ),
                (
                    crossflow_cmin_mixed_effectiveness(n, cr).unwrap(),
                    if cr == 0.0 {
                        1.0
                    } else {
                        -(-1.0 / cr).exp_m1()
                    },
                ),
            ];
            for (i, (v, l)) in lim.iter().enumerate() {
                assert!((v - l).abs() <= 1e-12, "D4.7 {i} {n} {cr}: {v} {l}");
            }
        }
    }
    for (f, e) in &fw {
        for n in [1e-8, 1e-12] {
            let v = e(n, 0.5).unwrap() / n;
            let tol = if *f == "crossflow_unmixed_approx" {
                1e-3
            } else {
                1e-6
            };
            assert!((v - 1.0).abs() < tol, "D4.8 {f} {n}: {v}");
        }
    }
}

/// Finding F7 (closed by the corrected statement text): D4.7 and D3.7 give the Cmin-mixed
/// limit as 1 - exp(-1/Cr) for Cr > 0 and 1 at Cr = 0, the limit of the closed form
/// 1 - exp(-(1 - exp(-Cr NTU)) / Cr). The inverse gives `NoValue` above that limit.
#[test]
fn f7_cmin_mixed_limit_is_one_as_stated() {
    for cr in [0.0, 0.3, 0.5, 0.9, 1.0] {
        let lim: f64 = if cr == 0.0 {
            1.0
        } else {
            -(-1.0 / cr).exp_m1()
        };
        let v = crossflow_cmin_mixed_effectiveness(1e6, cr).unwrap();
        assert!((v - lim).abs() <= 1e-12, "D4.7 cr {cr}: {v} {lim}");
        // D3.7: NoValue above the limit (at the rounded limit, b of the inverse can round below 1).
        let above = f64::from_bits(lim.to_bits() + 1);
        assert!(
            cr == 0.0 || is_no_value(&crossflow_cmin_mixed_ntu(above, cr)),
            "D3.7 cr {cr} above {lim}"
        );
    }
}

fn cond_tol(e: F2<f64>, n: f64, cr: f64, v: f64) -> f64 {
    let h = 1e-6 * n;
    let slope = (e(n + h, cr).unwrap() - e(n - h, cr).unwrap()) / (2.0 * h);
    256.0 * f64::EPSILON * (n + v / slope.abs())
}

#[test]
fn d4_9_round_trip_every_inverse() {
    let fw = forward::<f64>();
    let mut r = Lcg(49);
    let mut bad = Vec::new();
    for (f, i) in inverse::<f64>() {
        let e = fw.iter().find(|(g, _)| *g == f).unwrap().1;
        for _ in 0..100 {
            let cr = if r.next() < 0.1 { 0.0 } else { r.next() };
            let top = if f == "both_mixed" {
                crossflow_both_mixed_peak(cr).map_or(10.0, |p| p[0])
            } else {
                10.0
            };
            let n = r.log(1e-3, top * 0.98);
            let v = e(n, cr).unwrap();
            match i(v, cr) {
                Ok(b) if (b - n).abs() <= cond_tol(e, n, cr, v) => {}
                other => bad.push(format!("{f} ntu {n} cr {cr}: {other:?}")),
            }
        }
    }
    common::finish("D4.9", &bad);
}

#[test]
fn d4_10_to_d4_14_correction_and_shells() {
    let mut r = Lcg(410);
    for _ in 0..50 {
        let (p, rr) = (r.range01(0.05, 0.5), r.range01(0.2, 1.0));
        for s in [1, 2] {
            let f = shell_tube_correction_factor(p, rr, s).unwrap();
            let want = counterflow_ntu(p, rr).unwrap() / shell_tube_ntu(p, rr, s).unwrap();
            assert!((f - want).abs() < 1e-12, "D4.10 {p} {rr} {s}");
            assert!(f > 0.0 && f <= 1.0, "D4.11");
            let g = shell_tube_correction_factor(p * rr, 1.0 / rr, s).unwrap();
            assert!((f - g).abs() < 1e-12, "D4.12 {p} {rr} {s}: {f} {g}");
            assert!(
                shell_tube_correction_factor(p * 0.9, rr, s).unwrap() >= f,
                "D4.11 falls"
            );
        }
    }
    for s in [1, 2, 3] {
        let pm = shell_tube_max_p(0.8, s).unwrap();
        assert!(
            shell_tube_correction_factor(pm * (1.0 - 1e-12), 0.8, s).unwrap() < 0.1,
            "D4.10 max p"
        );
    }
    for (n, cr) in [(1.0, 0.5), (3.0, 0.9), (5.0, 1.0)] {
        let mut prev = 0.0;
        for s in 1..=64 {
            let v = shell_tube_effectiveness(n, cr, s).unwrap();
            assert!(v >= prev - 1e-15, "D4.13 {n} {cr} {s}");
            prev = v;
        }
        assert!(
            (counterflow_effectiveness(n, cr).unwrap() - prev).abs() < 1e-3,
            "D4.13 limit"
        );
        let u = counterflow_effectiveness(n, cr).unwrap();
        for f in [
            series_counterflow_effectiveness::<f64>,
            series_parallel_effectiveness,
        ] {
            assert_eq!(f(u.min(0.4), cr, 1), Ok(u.min(0.4)), "D4.14");
        }
        for units in [2, 3, 7] {
            let s = series_counterflow_effectiveness(u, cr, units).unwrap();
            let w = counterflow_effectiveness(n * f64::from(units), cr).unwrap();
            assert!((s - w).abs() < 1e-12, "D4.14 {n} {cr} {units}");
        }
    }
}

/// Random rate case: inlets, capacity rates and ua with NTU in [1e-3, 20].
fn rate_case(r: &mut Lcg) -> [f64; 5] {
    let (tc, th) = (r.range01(-50.0, 50.0), r.range01(60.0, 200.0));
    let (ch, cc) = (r.log(0.1, 10.0), r.log(0.1, 10.0));
    [th, tc, ch, cc, r.log(1e-3, 20.0) * ch.min(cc)]
}

fn d4_16_energy<T: Float>(eps: f64) -> Vec<String> {
    let mut r = Lcg(416);
    let mut bad = Vec::new();
    for _ in 0..1000 {
        let c = rate_case(&mut r);
        let t: Vec<T> = c.iter().map(|x| T::from_f64(*x)).collect();
        for a in ALL7 {
            let o = rate(a, t[0], t[1], t[2], t[3], t[4]).unwrap();
            let (d, th, tc) = (o.duty.to_f64(), o.t_hot_out.to_f64(), o.t_cold_out.to_f64());
            let (ch, cc) = (t[2].to_f64(), t[3].to_f64());
            // Rounding of an outlet temperature is relative to the temperature, not to its change.
            let scale = d + ch.max(cc) * t[0].to_f64().abs().max(t[1].to_f64().abs());
            let hot = ch * (t[0].to_f64() - th);
            let cold = cc * (tc - t[1].to_f64());
            if (hot - d).abs() > 4.0 * eps * scale || (cold - d).abs() > 4.0 * eps * scale {
                bad.push(format!("{a:?} {c:?}: duty {d} hot {hot} cold {cold}"));
            }
        }
    }
    bad
}

#[test]
fn d4_16_energy_balance_f64_f32() {
    common::finish("D4.16 f64", &d4_16_energy::<f64>(f64::EPSILON));
    common::finish("D4.16 f32", &d4_16_energy::<f32>(f64::from(f32::EPSILON)));
}

#[test]
fn d4_17_d4_18_second_law_and_large_ua() {
    let mut r = Lcg(417);
    for _ in 0..1000 {
        let [th, tc, ch, cc, ua] = rate_case(&mut r);
        let o = rate(CF, th, tc, ch, cc, ua).unwrap();
        assert!(
            o.t_hot_out >= tc && o.t_cold_out <= th,
            "D4.17 counterflow {th} {tc} {ch} {cc} {ua}"
        );
        let o = rate(PF, th, tc, ch, cc, ua).unwrap();
        // Within rounding of the temperatures; the strict form is finding F9.
        let tol = 4.0 * f64::EPSILON * th.abs().max(tc.abs());
        assert!(
            o.t_cold_out <= o.t_hot_out + tol,
            "D4.17 parallel {th} {tc} {ch} {cc} {ua}"
        );
    }
    // c_hot = 2 (Cmax), c_cold = 1 (Cmin), Cr = 0.5, NTU = 1e6.
    for (a, lim) in [
        (CF, 1.0),
        (PF, 1.0 / 1.5),
        (Arrangement::CrossflowCmaxMixed, -(-0.5f64).exp_m1() / 0.5),
    ] {
        let o = rate(a, 100.0, 20.0, 2.0, 1.0, 1e6).unwrap();
        let eps = o.duty / 80.0;
        assert!((eps - lim).abs() < 1e-9, "D4.18 {a:?} {eps} {lim}");
        let o = rate(a, 100.0, 20.0, 2.0, 1.0, 0.0).unwrap();
        assert!(o.duty == 0.0, "D4.18 ua 0");
    }
}

#[test]
fn d4_19_lmtd_properties() {
    let mut r = Lcg(419);
    for _ in 0..1000 {
        let (a, b) = (r.log(1e-3, 1e3), r.log(1e-3, 1e3));
        let l = log_mean_temperature_difference(a, b).unwrap();
        let tol = 4.0 * f64::EPSILON * l;
        assert!(
            (l - log_mean_temperature_difference(b, a).unwrap()).abs() <= tol,
            "D4.19 symmetry {a} {b}"
        );
        assert!(
            l >= a.min(b) - tol && l <= a.max(b) + tol,
            "D4.19 between {a} {b} {l}"
        );
        assert!(l <= f64::midpoint(a, b) + tol, "D4.19 mean {a} {b} {l}");
        for k in [128.0, 3.7] {
            let s = log_mean_temperature_difference(k * a, k * b).unwrap();
            assert!(
                (s - k * l).abs() <= 2.0 * k * tol,
                "D4.19 scale {a} {b} {k}"
            );
        }
    }
}

/// D4.20 on 200 random cases. With `cond`, the bound adds the rounding of the outlet
/// temperatures divided by the smaller end difference (the condition of the LMTD).
fn d4_20_rows(cond: bool) -> Vec<String> {
    let mut r = Lcg(420);
    let mut bad = Vec::new();
    for _ in 0..200 {
        let [th, tc, ch, cc, ua] = rate_case(&mut r);
        for a in [CF, PF] {
            let o = rate(a, th, tc, ch, cc, ua).unwrap();
            let (l, ends) = if a == CF {
                (
                    counterflow_lmtd(th, o.t_hot_out, tc, o.t_cold_out),
                    [th - o.t_cold_out, o.t_hot_out - tc],
                )
            } else {
                (
                    parallel_flow_lmtd(th, o.t_hot_out, tc, o.t_cold_out),
                    [th - tc, o.t_hot_out - o.t_cold_out],
                )
            };
            let Ok(l) = l else { continue };
            let tol = if cond {
                1e-12 + 8.0 * f64::EPSILON * th.abs().max(tc.abs()) / ends[0].min(ends[1])
            } else {
                1e-12
            };
            if ((ua * l - o.duty) / o.duty).abs() > tol {
                bad.push(format!(
                    "{a:?} {th} {tc} {ch} {cc} {ua}: {} {}",
                    ua * l,
                    o.duty
                ));
            }
        }
    }
    bad
}

/// Finding F9 (closed by the corrected statement text): near equilibrium (large NTU) the
/// LMTD of the rounded outlet temperatures is ill-conditioned and the parallel-flow outlets
/// can cross by rounding. The corrected D4.20 bound adds 8 eps max(|Th,in|, |Tc,in|) divided
/// by the smaller end difference; the corrected D4.17 allows 4 eps max(|Th,in|, |Tc,in|).
#[test]
fn f9_lmtd_identity_and_second_law_strict() {
    let mut bad = d4_20_rows(true);
    let mut r = Lcg(417);
    for _ in 0..1000 {
        let [th, tc, ch, cc, ua] = rate_case(&mut r);
        let tol = 4.0 * f64::EPSILON * th.abs().max(tc.abs());
        let o = rate(CF, th, tc, ch, cc, ua).unwrap();
        if o.t_hot_out < tc - tol || o.t_cold_out > th + tol {
            bad.push(format!("counterflow {th} {tc} {ch} {cc} {ua}"));
        }
        let o = rate(PF, th, tc, ch, cc, ua).unwrap();
        if o.t_cold_out > o.t_hot_out + tol {
            bad.push(format!(
                "parallel {th} {tc} {ch} {cc} {ua}: {} {}",
                o.t_hot_out, o.t_cold_out
            ));
        }
    }
    common::finish("F9", &bad);
}

/// Finding F10 (closed by the corrected statement text): D4.6 orders counterflow >= shell-tube
/// N = 1 >= parallel flow and counterflow >= crossflow unmixed >= parallel flow; shell-tube
/// N = 1 and crossflow unmixed have no fixed order. Checked on the D4.6 grid (Cr 0 to 1 by
/// 0.1, 200 NTU points from 1e-3); counterflow against crossflow unmixed only up to NTU 50,
/// above which finding F8 applies.
#[test]
fn f10_shell_one_above_crossflow_unmixed() {
    let mut bad = Vec::new();
    for ci in 0..=10 {
        let cr = f64::from(ci) / 10.0;
        for k in 0..200 {
            let n = 1e-3 * 1.06_f64.powi(k);
            let c = counterflow_effectiveness(n, cr).unwrap();
            let p = parallel_flow_effectiveness(n, cr).unwrap();
            let s = shell_tube_effectiveness(n, cr, 1).unwrap();
            let x = crossflow_unmixed_effectiveness(n, cr).unwrap();
            let t = 1e-15;
            if !(p <= s + t && s <= c + t && p <= x + t && (n > 50.0 || x <= c + t)) {
                bad.push(format!("ntu {n} cr {cr}: cf {c} pf {p} shell {s} xf {x}"));
            }
        }
    }
    common::finish("F10", &bad);
}

/// Finding F8 (grade C): crossflow unmixed effectiveness (exact and approximation) misses the
/// 4-eps clauses: f32 against f64 (D4.27), scale invariance (D4.25), and it is not monotonic
/// in Cr above NTU 50 (D4.3).
#[test]
fn f8_crossflow_unmixed_four_eps() {
    let bad = d4_27_rows(true);
    let mut r = Lcg(425);
    let mut scale = Vec::new();
    for _ in 0..100 {
        let [th, tc, ch, cc, ua] = rate_case(&mut r);
        let k = r.log(1e-3, 1e3);
        let a = Arrangement::CrossflowUnmixed;
        let (o, s) = (
            rate(a, th, tc, ch, cc, ua).unwrap(),
            rate(a, th, tc, k * ch, k * cc, k * ua).unwrap(),
        );
        if (o.t_hot_out - s.t_hot_out).abs() > 4.0 * f64::EPSILON * th.abs().max(tc.abs()) {
            scale.push(format!("D4.25 {k}"));
        }
    }
    let falls = (0..100).map(|k| 50.0 * 1.06_f64.powi(k)).filter(|n| {
        crossflow_unmixed_effectiveness(*n, 0.1).unwrap()
            > crossflow_unmixed_effectiveness(*n, 0.0).unwrap()
    });
    let mut all = bad;
    all.extend(scale);
    all.extend(falls.map(|n| format!("D4.3 {n}")));
    common::finish("F8", &all);
}

#[test]
fn d4_20_d4_21_d4_22_lmtd_identities() {
    let bad = d4_20_rows(true);
    let mut r = Lcg(421);
    for _ in 0..20 {
        let [th, tc, ch, cc, ua] = rate_case(&mut r);
        let ua = ua.min(3.0 * ch.min(cc));
        for a in ALL7
            .into_iter()
            .filter(|a| *a != Arrangement::CrossflowBothMixed)
        {
            let o = rate(a, th, tc, ch, cc, ua).unwrap();
            let u1 = ua_from_temperatures(a, th, o.t_hot_out, tc, o.t_cold_out, o.duty).unwrap();
            let u2 = size_ua(a, th, tc, ch, cc, o.duty).unwrap();
            assert!((u1 - u2).abs() <= 1e-8 * u2, "D4.21 {a:?} {u1} {u2}");
        }
        let o = rate(CF, th, tc, ch, cc, ua).unwrap();
        let [ph, rh] = p_and_r(th, o.t_hot_out, tc, o.t_cold_out).unwrap();
        let [pc, rc] = p_and_r(tc, o.t_cold_out, th, o.t_hot_out).unwrap();
        assert!((pc * rc - ph).abs() <= 1e-12 * ph, "D4.22 P {ph} {pc} {rc}");
        assert!((rh * rc - 1.0).abs() <= 1e-12, "D4.22 R {rh} {rc}");
    }
    common::finish("D4.20", &bad);
}

#[test]
fn d4_23_d4_24_profile_and_crossflow_bounds() {
    for (ch, cc, ua) in [
        (2.0, 1.0, 1.5),
        (1.0, 2.0, 4.0),
        (1.0, 1.0, 3.0),
        (5.0, 0.5, 0.1),
    ] {
        let mut prev = f64::INFINITY;
        for i in 0..=100 {
            let z = f64::from(i) / 100.0;
            let [h, c] = counterflow_temperatures_at(100.0, 20.0, ch, cc, ua, z).unwrap();
            assert!(h <= prev && h > c, "D4.23 {ch} {cc} {ua} {z}: {h} {c}");
            prev = h;
        }
    }
    for ci in 0..=10 {
        let cr = f64::from(ci) / 10.0;
        let mut prev = 0.0;
        for k in 0..200 {
            let n = 1e-3 * 1.05_f64.powi(k);
            let x = crossflow_unmixed_effectiveness(n, cr).unwrap();
            let lo = parallel_flow_effectiveness(n, cr).unwrap();
            let hi = counterflow_effectiveness(n, cr).unwrap();
            assert!(x >= lo - 1e-15 && x <= hi + 1e-15, "D4.24 {n} {cr}");
            let ap = crossflow_unmixed_effectiveness_approx(n, cr).unwrap();
            assert!(
                (0.0..=1.0).contains(&ap) && ap >= prev - 1e-15,
                "D4.24 approx {n} {cr}"
            );
            prev = ap;
        }
    }
}

#[test]
fn d4_25_d4_26_scale_and_swap() {
    let mut r = Lcg(425);
    for _ in 0..100 {
        let [th, tc, ch, cc, ua] = rate_case(&mut r);
        let k = r.log(1e-3, 1e3);
        // Crossflow unmixed: finding F8.
        for a in ALL7
            .into_iter()
            .filter(|a| *a != Arrangement::CrossflowUnmixed)
        {
            let o = rate(a, th, tc, ch, cc, ua).unwrap();
            let s = rate(a, th, tc, k * ch, k * cc, k * ua).unwrap();
            let tol = 4.0 * f64::EPSILON * th.abs().max(tc.abs());
            let d = (o.t_hot_out - s.t_hot_out)
                .abs()
                .max((o.t_cold_out - s.t_cold_out).abs());
            assert!(d <= tol, "D4.25 {a:?} {k}: {d}");
        }
    }
    // Exchange the streams by mirroring the temperatures (T to -T): the cold stream becomes hot.
    let sym = [
        CF,
        PF,
        Arrangement::CrossflowUnmixed,
        Arrangement::CrossflowBothMixed,
    ];
    let mut r = Lcg(426);
    for _ in 0..20 {
        let [th, tc, ch, cc, ua] = rate_case(&mut r);
        for a in sym {
            let o = rate(a, th, tc, ch, cc, ua).unwrap();
            let m = rate(a, -tc, -th, cc, ch, ua).unwrap();
            let tol = 1e-12 * th.abs().max(tc.abs());
            let d = (m.t_hot_out + o.t_cold_out)
                .abs()
                .max((m.t_cold_out + o.t_hot_out).abs());
            assert!(d <= tol, "D4.26 {a:?}: {d}");
        }
    }
}

#[test]
fn d4_27_f32_agrees_with_f64() {
    common::finish("D4.27", &d4_27_rows(false));
}

/// D4.27 rows: with `crossflow`, only the crossflow unmixed forward functions (finding F8);
/// without, every other forward function and every inverse.
fn d4_27_rows(crossflow: bool) -> Vec<String> {
    let e32 = f64::from(f32::EPSILON);
    let mut r = Lcg(427);
    let mut bad = Vec::new();
    let (f64s, f32s) = (forward::<f64>(), forward::<f32>());
    for ((f, e), (_, g)) in f64s.iter().zip(f32s.iter()) {
        for _ in 0..100 {
            let (n, cr) = (to32(r.log(1e-3, 30.0)), to32(r.next()));
            if f.starts_with("crossflow_unmixed") != crossflow {
                continue;
            }
            let a = e(f64::from(n), f64::from(cr)).unwrap();
            let b = f64::from(g(n, cr).unwrap());
            if (a - b).abs() > 4.0 * e32 * a {
                bad.push(format!("{f} {n} {cr}: {a} {b}"));
            }
        }
    }
    if crossflow {
        return bad;
    }
    for ((f, e), (_, g)) in inverse::<f64>().iter().zip(inverse::<f32>().iter()) {
        let fw = f64s.iter().find(|(h, _)| h == f).unwrap().1;
        for _ in 0..100 {
            let cr = to32(r.next());
            let top = if *f == "both_mixed" {
                crossflow_both_mixed_peak(f64::from(cr)).map_or(10.0, |p| p[0])
            } else {
                10.0
            };
            let v = to32(fw(r.log(1e-3, top * 0.9), f64::from(cr)).unwrap());
            let a = e(f64::from(v), f64::from(cr)).unwrap();
            let b = f64::from(g(v, cr).unwrap());
            let h = 1e-6 * a;
            let slope =
                (fw(a + h, f64::from(cr)).unwrap() - fw(a - h, f64::from(cr)).unwrap()) / (2.0 * h);
            if (a - b).abs() > 4.0 * e32 * (a + f64::from(v) / slope.abs()) {
                bad.push(format!("inverse {f} {v} {cr}: {a} {b}"));
            }
        }
    }
    bad
}

// D5 binding inventory (row HX-SVERIF-FIX-R2-4). A text check of each binding: the 37 public
// scalar functions of spec/ and the error variants, as the binding source exposes them and as its tests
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
    ("python", &["python/pyrmathhthx"], &["python/tests"]),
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

/// Read the same explicit pending-language marker as `tools/check_pages.py`.
fn d5_pending_bindings() -> std::collections::BTreeSet<String> {
    let mut pending = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(d5_root().join("docs/expansion")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            for line in std::fs::read_to_string(path).unwrap().lines() {
                if let Some(names) = line.strip_prefix("Rust only until the language tasks: ") {
                    pending.extend(
                        names
                            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                            .filter(|name| !name.is_empty())
                            .map(str::to_string),
                    );
                }
            }
        }
    }
    pending
}

/// Given deferred language bindings, the Rust spec still includes their functions.
#[test]
fn d5_rust_only_functions_remain_in_spec_inventory() {
    // Bindings that already expose the F factor function of HX-F-FACTOR-LANGUAGES. Add a name
    // here when its language is done; empty the pending line when every binding is done.
    const DONE: [&str; 8] = [
        "c",
        "excel-xll",
        "matlab",
        "python",
        "perl",
        "go",
        "wasm",
        "excel",
    ];
    let pending = d5_pending_bindings();
    let functions = d5_spec_functions();
    let both_mixed = "crossflow_both_mixed_correction_factor";
    assert!(
        functions.contains(&both_mixed.to_string()),
        "F factor function lacks a spec"
    );
    for (binding, src, _) in D5_BINDINGS {
        if DONE.contains(&binding) {
            assert!(
                d5_tokens(&d5_text(src)).contains(&both_mixed.replace('_', "")),
                "{binding} must expose {both_mixed}"
            );
        }
    }
    for name in pending {
        assert!(
            functions.contains(&name),
            "pending binding lacks a spec: {name}"
        );
        for (binding, src, _) in D5_BINDINGS {
            if DONE.contains(&binding) {
                continue;
            }
            assert!(
                !d5_tokens(&d5_text(src)).contains(&name.replace('_', "")),
                "{binding} exposes {name}; update its expansion note and binding report"
            );
        }
    }
}

/// One inventory line per binding, in the form that docs/sverif/report.md records.
fn d5_inventory() -> Vec<String> {
    // The report covers shared scalar bindings; canonical docs identify Rust-only additions.
    let canonical = d5_text(&["docs/pages/functions.md"]);
    let rust_only: Vec<_> = canonical
        .split("\n### ")
        .skip(1)
        .filter(|section| section.contains("**Availability:** Rust only."))
        .map(|section| section.lines().next().unwrap())
        .collect();
    let pending = d5_pending_bindings();
    let functions: Vec<_> = d5_spec_functions()
        .into_iter()
        .filter(|name| {
            name != "p_and_r_batch"
                && !rust_only.contains(&name.as_str())
                && !pending.contains(name)
        })
        .collect();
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
    assert_eq!(d5_spec_functions().len(), 51, "spec/ lists 51 functions");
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
        // The uncertain `_u` and `_propagate` forms are outside the 51 plain functions of the specs.
        let uncertain = p
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("uncertain"));
        if p.extension().is_some_and(|x| x == "rs") && !uncertain {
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

/// D1.4 to D1.7 and D1.11: the spec names and the `pub fn` names are the same set (48), and
/// every spec signature equals the source signature (white space, trailing commas and the
/// `crate::` prefix ignored).
#[test]
fn d1_4_spec_signatures_equal_public_fns() {
    let (names, sigs) = spec_entries();
    let fns = public_fns();
    assert_eq!(names.len(), 51, "{names:?}");
    assert_eq!(fns.len(), 51);
    for (name, _, _) in &fns {
        assert!(names.contains(name), "pub fn {name} has no spec");
    }
    assert_eq!(sigs.len(), 51, "{sigs:?}");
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
    assert!(lib.contains("#![cfg_attr(not(feature = \"simd\"), forbid(unsafe_code))]"));
    assert!(lib.contains("#![cfg_attr(feature = \"simd\", deny(unsafe_code))]"));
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
    // D1.12: libm and the shared number crate (owner exception 2026-12-25) are the only
    // dependencies, no dev-dependency (release 0.1.2 has no root publish guard).
    let cargo = repo_file("Cargo.toml");
    assert!(cargo.contains(
        "\n[dependencies]\nlibm = \"=0.2.16\"\nnum_core = { package = \"ricemath-core\", version = \"0.1.3\" }\n\n"
    ));
    assert!(!cargo.contains("dev-dependencies"));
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

#[test]
fn d1_9_readme_says_plate_correlations_are_absent() {
    let readme = std::fs::read_to_string("README.md").unwrap();
    let line = readme
        .lines()
        .find(|l| l.to_lowercase().contains("plate correlations"))
        .expect("README.md names plate correlations");
    assert!(line.contains("absent"), "{line}");
    let plate: Vec<&str> = readme
        .lines()
        .filter(|l| l.to_lowercase().contains("plate exchanger"))
        .collect();
    let text = plate.join("\n");
    for name in [
        "counterflow_effectiveness",
        "counterflow_ntu",
        "parallel_flow_effectiveness",
        "parallel_flow_ntu",
    ] {
        assert!(text.contains(name), "README.md plate line names {name}");
    }
}

#[test]
fn d6_2_d6_4_every_public_fn_doc_has_f32_rule_and_citation() {
    let mut count = 0;
    for (file, text) in rs_files("src") {
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if !line.starts_with("pub fn ") {
                continue;
            }
            let mut j = i;
            while j > 0 && (lines[j - 1].starts_with("///") || lines[j - 1].starts_with("#[")) {
                j -= 1;
            }
            let doc = lines[j..i].join("\n");
            assert!(doc.contains("/// f32 rule: "), "{file}: {line}");
            assert!(doc.contains("caller's number type"), "{file}: {line}");
            assert!(doc.contains("/// Citation: "), "{file}: {line}");
            assert!(doc.contains("locator: missing"), "{file}: {line}");
            let read = ["read: direct", "read: via", "read: none"];
            assert!(read.iter().any(|r| doc.contains(r)), "{file}: {line}");
            if line.contains("fn crossflow_cmin_mixed_ntu") {
                assert!(doc.contains("rounds once to `f32`"), "{file}: {line}");
            }
            count += 1;
        }
    }
    assert_eq!(count, 51);
}

#[test]
fn d6_1_d6_7_root_and_both_mixed_sentences_match_code() {
    let lib = std::fs::read_to_string("src/lib.rs").unwrap();
    assert!(!lib.contains("Each public function is re-exported at the crate root"));
    let roots = lib
        .lines()
        .skip_while(|l| !l.starts_with("// Every public function, at the crate root"))
        .take_while(|l| !l.starts_with("/// The crate version"))
        .collect::<Vec<_>>()
        .join("\n");
    let names: Vec<String> = rs_files("src")
        .iter()
        .flat_map(|(_, t)| {
            t.lines()
                .filter_map(|l| l.strip_prefix("pub fn "))
                .map(|l| l.split(['<', '(']).next().unwrap().to_string())
                .collect::<Vec<_>>()
        })
        .collect();
    let words: Vec<&str> = roots
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .collect();
    let rooted = names.iter().filter(|n| words.contains(&n.as_str())).count();
    let total = names.len();
    assert!(
        lib.contains(&format!("The {rooted} functions")),
        "root count {rooted}"
    );
    assert!(lib.contains(&format!("The other {} functions", total - rooted)));
    let module_only = [
        "p_and_r",
        "mean_temperature_difference",
        "ua_from_temperatures",
        "correction_factor",
        "size_ua",
        "crossflow_unmixed_effectiveness_approx",
        "crossflow_both_mixed_peak",
        "crossflow_both_mixed_ntu",
    ];
    for name in module_only {
        assert!(!words.contains(&name), "{name} is not at the root");
        assert!(
            lib.contains(&format!("`{name}`")),
            "{name} named in src/lib.rs"
        );
    }
    let plan = std::fs::read_to_string("PLAN.md").unwrap();
    assert!(!plan.contains("Release 0.1 has no inverse for it"));
    assert!(plan.contains("`crossflow_both_mixed_peak` gives the peak"));
    assert!(plan.contains("`crossflow_both_mixed_ntu` gives the lower NTU"));
    assert!(std::path::Path::new("spec/both_mixed_inverse.yaml").exists());
    assert!(crossflow_both_mixed_ntu(0.5_f64, 0.5).is_ok());
}

/// D3.24: a subnormal-scale target needs more than the finite refinement budget.
#[test]
fn d3_24_no_convergence_from_public_call() {
    assert!(matches!(
        crossflow_unmixed_ntu(f64::MIN_POSITIVE, 0.5),
        Err(Error::NoConvergence { .. })
    ));
}

/// D5.12, D5.17: replay bounds are the fixture bound or an exact native comparison.
#[test]
fn d5_12_d5_17_replay_bounds() {
    let go = repo_file("go/replay_test.go");
    for formula in [
        "unit := float64(got), num(get(\"o\")), eps[T]()*num(get(\"scale\"))",
        "bound := num(get(\"k\")) * unit",
        "check(within(math.Abs(y-o), bound)",
    ] {
        assert!(go.contains(formula), "Go route O changed: {formula}");
    }
    let python = repo_file("python/tests/test_replay.py");
    assert!(python.contains("assert expected == row.expected"));
    assert!(python.contains("assert status == row.status"));
    assert!(python.contains("assert field == row.field"));
    let rust = repo_file("tests/common/mod.rs");
    assert!(rust.contains("let bound = num(cell(r, ck)) * unit;"));
    assert!(rust.contains("within((y - o).abs(), bound)"));
}

/// D7.6: the forward grids and every original argument's error row exist in both types.
#[test]
fn d7_6_forward_grids_and_argument_errors() {
    let ntus = [
        0.0_f64, 1e-8, 1e-4, 0.01, 0.1, 0.5, 1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 50.0, 100.0, 1e3, 1e4,
    ];
    let crs = [
        0.0_f64,
        1e-6,
        0.25,
        0.5,
        0.75,
        0.9,
        1.0 - 2.0_f64.powi(-12),
        1.0 - 2.0_f64.powi(-20),
        1.0,
    ];
    for file in ["values.tsv", "values_f32.tsv"] {
        let table = common::Table::read_file(file);
        let round = |x: f64| {
            if file == "values_f32.tsv" {
                f64::from(to32(x))
            } else {
                x
            }
        };
        for function in [
            "counterflow_effectiveness",
            "parallel_flow_effectiveness",
            "crossflow_unmixed_effectiveness",
            "crossflow_cmax_mixed_effectiveness",
            "crossflow_cmin_mixed_effectiveness",
            "crossflow_both_mixed_effectiveness",
            "shell_tube_effectiveness",
        ] {
            let variants: &[&str] = if function == "shell_tube_effectiveness" {
                &["1", "2", "4"]
            } else {
                &["-"]
            };
            for variant in variants {
                for n in ntus {
                    for c in crs {
                        assert!(
                            table.rows.iter().any(|row| row[0] == function
                                && row[1] == *variant
                                && common::num(&row[2]).to_bits() == round(n).to_bits()
                                && common::num(&row[3]).to_bits() == round(c).to_bits()
                                && row[table.col("error")] == "-"),
                            "{file} missing {function} {variant} {n} {c}"
                        );
                    }
                }
            }
        }
        for case in cases::<f64>() {
            if !table.rows.iter().any(|row| row[0] == case.func) {
                continue; // Later functions have separate generated fixture families.
            }
            for name in case.names {
                let error = format!("InvalidInput:{name}");
                assert!(
                    table
                        .rows
                        .iter()
                        .any(|row| row[0] == case.func && row[table.col("error")] == error),
                    "{file} {} lacks {name} error row",
                    case.func
                );
            }
        }
    }
}

/// D1.8, D6.6, D7.2, D7.3: every scope gap and sampled source expression stays explicit.
#[test]
fn remaining_source_audit_is_current() {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/audit_sources.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let audit = repo_file("docs/sverif/source-audit.md");
    for clause in [
        "D1.8",
        "D6.6",
        "D7.2",
        "D7.3",
        "scope gap",
        "tests/flow.rs:",
    ] {
        assert!(audit.contains(clause), "missing audit clause {clause}");
    }
}

/// D7.6: inverse targets, asymptote exclusions, LMTD and rating grids use only oracle rows.
#[test]
fn remaining_c10_grids_are_present() {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/check_grids.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("values_f32.tsv: C10"));
}

/// The final grade must follow the open findings, with a disposition for every finding.
#[test]
fn final_recheck_grade_tracks_open_findings() {
    let report = repo_file("docs/sverif/report.md");
    let followups = repo_file("docs/sverif/followups.md");
    let dispositions = report
        .split_once("## Current finding dispositions\n")
        .expect("current finding dispositions")
        .1;
    let mut findings = std::collections::BTreeSet::new();
    let mut lowest = "A";
    for row in dispositions
        .lines()
        .filter(|line| line.starts_with("| F") && !line.starts_with("| Finding"))
    {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(cells.len() >= 6, "incomplete finding: {row}");
        let (id, grade, status, evidence) = (cells[1], cells[2], cells[3], cells[4]);
        assert!(findings.insert(id), "duplicate finding: {id}");
        assert!(matches!(grade, "A" | "B" | "C" | "D"), "{row}");
        assert!(!evidence.is_empty(), "missing evidence: {id}");
        match status {
            "open" => {
                lowest = lowest.max(grade);
                assert!(followups.contains(&format!("{id} remains open")), "{id}");
            }
            "closed" => {}
            _ => panic!("unknown finding status: {row}"),
        }
    }
    assert_eq!(findings.len(), 12);
    for number in 1..=12 {
        assert!(findings.contains(format!("F{number}").as_str()));
    }
    let last = report.lines().last().expect("report verdict");
    assert_eq!(
        last,
        format!("SVERIF: {lowest} 2027-01-01 0f0ea707d8c3384ba9c4457e3f5dd83e3797a613")
    );
}

/// A supplied reference stays inert and byte-identical; altered evidence is rejected.
#[test]
fn upstream_reference_archive_rejects_modified_evidence() {
    let output = std::process::Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "-I",
            "-c",
            r#"
import runpy
from pathlib import Path
from unittest.mock import patch

audit = runpy.run_path('tools/sverif/audit_sources.py')
assert not Path('docs/sources/sverif/ht-hx.py').exists()
assert 'DBundle_min' in audit['upstream_names']()
with patch.object(Path, 'read_bytes', return_value=b'__all__ = []'):
    try:
        audit['upstream_names']()
    except ValueError as error:
        assert 'differs from the supplied evidence' in str(error)
    else:
        raise AssertionError('modified upstream evidence was accepted')
"#,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
