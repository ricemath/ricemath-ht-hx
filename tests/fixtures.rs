#![expect(
    clippy::float_cmp,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

mod common;

use common::{Table, num, opt};
use ricemath_ht_hx::Float;

const PLAN: [&str; 22] = [
    "counterflow_effectiveness",
    "counterflow_lmtd",
    "counterflow_ntu",
    "crossflow_both_mixed_effectiveness",
    "crossflow_cmax_mixed_effectiveness",
    "crossflow_cmax_mixed_ntu",
    "crossflow_cmin_mixed_effectiveness",
    "crossflow_cmin_mixed_ntu",
    "crossflow_unmixed_effectiveness",
    "crossflow_unmixed_ntu",
    "effectiveness",
    "log_mean_temperature_difference",
    "parallel_flow_effectiveness",
    "parallel_flow_lmtd",
    "parallel_flow_ntu",
    "phase_change_effectiveness",
    "phase_change_ntu",
    "rate",
    "shell_tube_correction_factor",
    "shell_tube_effectiveness",
    "shell_tube_max_p",
    "shell_tube_ntu",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// The hard cases of `PLAN.md` have value rows in both files: Cr just below 1 (the 0/0 forms),
/// a very small and a very large NTU, the crossflow series at a large NTU, R near 1 for the
/// correction factor, and near-equal end differences for the LMTD.
#[test]
fn the_hard_cases_have_rows() {
    let near_one = 1.0 - 1.0 / 1_048_576.0;
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (f, v, a1, a2, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("a1"),
            t.col("a2"),
            t.col("o"),
        );
        let has = |function: &str, variant: &str, x1: f64, x2: f64| {
            t.rows.iter().any(|r| {
                r[f] == function
                    && r[v] == variant
                    && r[o] != "-"
                    && opt(&r[a1]).is_some_and(|z| (z - x1).abs() <= 1e-7 * x1.abs().max(1e-30))
                    && opt(&r[a2]).is_some_and(|z| (z - x2).abs() <= 1e-7 * x2.abs().max(1e-30))
            })
        };
        for function in [
            "counterflow_effectiveness",
            "crossflow_unmixed_effectiveness",
            "crossflow_both_mixed_effectiveness",
        ] {
            assert!(has(function, "-", 1e-8, near_one), "{}: {function}", t.name);
            assert!(has(function, "-", 1e4, 1.0), "{}: {function}", t.name);
        }
        for variant in ["1", "2", "4"] {
            assert!(has("shell_tube_effectiveness", variant, 1e-4, near_one));
            assert!(has("shell_tube_effectiveness", variant, 1e4, 1.0));
        }
        let near_r = t.rows.iter().filter(|r| {
            r[f] == "shell_tube_correction_factor"
                && r[o] != "-"
                && opt(&r[a2]).is_some_and(|z| z != 1.0 && (z - 1.0).abs() < 1e-5)
        });
        assert!(near_r.count() >= 40, "{}", t.name);
        assert!(has("log_mean_temperature_difference", "-", 1.0, 1.000_001));
        assert!(t.rows.iter().any(|r| r[f] == "counterflow_ntu"
            && r[o] != "-"
            && opt(&r[a2]).is_some_and(|z| z == near_one)));
    }
}
