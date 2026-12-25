//! Each function with a section in `docs/pages/functions.md` is in the validation report or in
//! `NOT_IN_REPORT` with a reason; a name in both places is an error.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions that have no reference rows, with the reason. A function with an "open fault" is
/// listed here with the numbers; none is open now.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    ("abs", "Float trait helper: no reference rows"),
    ("exp", "Float trait helper: no reference rows"),
    ("exp_m1", "Float trait helper: no reference rows"),
    ("from_f64", "Float trait helper: no reference rows"),
    ("is_finite", "Float trait helper: no reference rows"),
    ("is_nan", "Float trait helper: no reference rows"),
    ("ln", "Float trait helper: no reference rows"),
    ("ln_1p", "Float trait helper: no reference rows"),
    ("max", "Float trait helper: no reference rows"),
    ("min", "Float trait helper: no reference rows"),
    ("sqrt", "Float trait helper: no reference rows"),
    ("to_f64", "Float trait helper: no reference rows"),
    (
        "p_and_r_batch",
        "batch form of p_and_r: checked by a property against the single call, no reference rows",
    ),
];

fn root(path: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn report_names() -> BTreeSet<String> {
    root("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"name\": \"").nth(1))
        .filter_map(|r| r.split('"').next())
        .map(str::to_string)
        .collect()
}

fn documented_names() -> BTreeSet<String> {
    root("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

/// The base function of an uncertainty companion (`_u`, `_propagate`), if the name is one.
fn base_of(name: &str) -> Option<&str> {
    name.strip_suffix("_propagate")
        .or_else(|| name.strip_suffix("_u"))
}

fn covered(name: &str, report: &BTreeSet<String>) -> bool {
    let listed = |n: &str| report.contains(n) || NOT_IN_REPORT.iter().any(|(l, _)| *l == n);
    listed(name) || base_of(name).is_some_and(listed)
}

#[test]
fn given_documented_functions_when_compared_with_report_then_each_is_reported_or_listed() {
    let report = report_names();
    let missing: Vec<String> = documented_names()
        .into_iter()
        .filter(|n| !covered(n, &report))
        .collect();
    assert!(
        missing.is_empty(),
        "documented but neither in the report nor in NOT_IN_REPORT: {missing:?}"
    );
}

#[test]
fn given_not_in_report_list_when_checked_then_no_name_is_also_reported_and_each_has_a_reason() {
    let report = report_names();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(*name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(!reason.trim().is_empty(), "{name}: no reason");
    }
}

#[test]
fn given_report_when_read_then_every_entry_is_documented_and_comes_in_f64() {
    let documented = documented_names();
    let text = root("docs/validation-report.json");
    for name in report_names() {
        assert!(
            documented.contains(&name),
            "{name}: no section in functions.md"
        );
        assert!(
            text.contains(&format!("\"name\": \"{name}\", \"type\": \"f64\"")),
            "{name}: no f64 entry"
        );
    }
}

#[test]
fn given_covered_check_when_a_name_is_unknown_then_it_is_not_covered() {
    let report = report_names();
    assert!(!covered("not_a_function", &report));
    assert!(!covered("not_a_function_u", &report));
    assert!(covered("size_ua_u", &report));
}
