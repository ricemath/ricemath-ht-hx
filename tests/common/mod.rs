//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, args|`: `variant` is the text of
//! the column `variant` (`-`, a shell pass count, an arrangement, or `arrangement/field`;
//! [`passes`], [`arrangement`] and [`field`] turn it into the argument) and `args` holds the
//! numeric arguments `a1` .. `a5` of the row (those that are not `-`) in the order of the
//! signature. Examples: `|_, a| counterflow_effectiveness(a[0], a[1])`,
//! `|v, a| shell_tube_effectiveness(a[0], a[1], common::passes(v))`,
//! `|v, a| rate(common::arrangement(v), a[0], a[1], a[2], a[3], a[4]).map(|r| common::field(v, r))`.
//!
//! Shared helpers have direct tests so each consumer checks their parsing and bounds.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use ricemath_ht_hx::{Arrangement, Error, Float, Rating};

/// Extracts a parsed fixture value, preserving a contextual assertion on failure.
fn checked<T: Default, E: core::fmt::Display>(
    result: Result<T, E>,
    context: impl core::fmt::Display,
) -> T {
    assert!(
        result.is_ok(),
        "{context}: {}",
        result
            .as_ref()
            .err()
            .map(ToString::to_string)
            .unwrap_or_default()
    );
    result.unwrap_or_default()
}

/// Requires a fixture field before using its value; the fallback is never returned for `None`.
fn required<T>(value: Option<T>, fallback: T, context: impl core::fmt::Display) -> T {
    assert!(value.is_some(), "{context}");
    value.unwrap_or(fallback)
}

/// Gets a field only after checking the row bounds.
fn cell(row: &[String], index: usize) -> &str {
    required(
        row.get(index).map(String::as_str),
        "",
        format_args!("fixture column {index} outside row of length {}", row.len()),
    )
}

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = checked(fs::read_to_string(&path), path.display());
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> =
            required(lines.next(), "", format_args!("{name}: no column line"))
                .split('\t')
                .map(str::to_string)
                .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        required(
            self.columns.iter().position(|c| c == column),
            0,
            format_args!("{}: no column {column}", self.name),
        )
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    checked(field.parse(), format_args!("bad number {field:?}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The shell pass count of the column `variant` (`1`, `2`, `4`; `0` in an error row).
pub(crate) fn passes(variant: &str) -> u32 {
    checked(
        variant.parse(),
        format_args!("not a shell pass count: {variant}"),
    )
}

/// The arrangement of the column `variant` (`counterflow`, `parallel_flow`, `shell_tube_<N>`,
/// `crossflow_unmixed`, `crossflow_cmax_mixed`, `crossflow_cmin_mixed`,
/// `crossflow_both_mixed`; a text after `/` is the field of [`Rating`] and is ignored here).
pub(crate) fn arrangement(variant: &str) -> Arrangement {
    let tag = variant.split('/').next().unwrap_or(variant);
    if let Some(n) = tag.strip_prefix("shell_tube_") {
        return Arrangement::ShellTube {
            shell_passes: passes(n),
        };
    }
    let parsed = match tag {
        "counterflow" => Some(Arrangement::Counterflow),
        "parallel_flow" => Some(Arrangement::ParallelFlow),
        "crossflow_unmixed" => Some(Arrangement::CrossflowUnmixed),
        "crossflow_cmax_mixed" => Some(Arrangement::CrossflowCmaxMixed),
        "crossflow_cmin_mixed" => Some(Arrangement::CrossflowCminMixed),
        "crossflow_both_mixed" => Some(Arrangement::CrossflowBothMixed),
        _ => None,
    };
    required(
        parsed,
        Arrangement::Counterflow,
        format_args!("not an arrangement: {tag}"),
    )
}

/// The field of a [`Rating`] that the column `variant` names after `/` (`duty`,
/// `t_hot_out`, `t_cold_out`).
pub(crate) fn field<T: Float>(variant: &str, rating: Rating<T>) -> T {
    let tag = variant.split('/').nth(1);
    let value = match tag {
        Some("duty") => Some(rating.duty),
        Some("t_hot_out") => Some(rating.t_hot_out),
        Some("t_cold_out") => Some(rating.t_cold_out),
        _ => None,
    };
    required(
        value,
        rating.duty,
        format_args!("not a rating field: {tag:?} in {variant}"),
    )
}

/// The numeric arguments of a row, in the order of the signature: `a1` .. `a5` (each one
/// only when its field is not `-`), rounded to `T` (exact: the f32 file holds f32 values).
pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> Vec<T> {
    ["a1", "a2", "a3", "a4", "a5"]
        .iter()
        .filter_map(|c| opt(cell(r, t.col(c))).map(T::from_f64))
        .collect()
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub error_rows: usize,
    /// The rows with a route X value.
    pub x_rows: usize,
    /// The steps of the monotonic check.
    pub mono_steps: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub worst: f64,
}

/// Replays every row of `function` through `f(variant, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
///   exactly `o`).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up`): over the rows of one variant and one capacity ratio
///   (`a2`) in the order of the file (rising NTU), no step down larger than
///   `2 * k * eps * scale` (the larger bound of the two rows).
pub(crate) fn replay<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let (cf, cv, ca2) = (t.col("function"), t.col("variant"), t.col("a2"));
    let (ce, co, cs, ck, cx, cm) = (
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
        t.col("mono"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<(String, String), (f64, f64)> = HashMap::new();
    for r in t.rows.iter().filter(|r| cell(r, cf) == function) {
        report.rows += 1;
        let a = args::<T>(&t, r);
        let at = format!(
            "{} {function} variant={} args={:?}",
            t.name,
            cell(r, cv),
            a.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
        );
        let got = f(cell(r, cv), &a);
        let error = cell(r, ce);
        if error != "-" {
            report.error_rows += 1;
            let ok = match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let o = num(cell(r, co));
        let y = match got {
            Ok(y) => y.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
                continue;
            }
        };
        let unit = eps::<T>() * num(cell(r, cs));
        let bound = num(cell(r, ck)) * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        if !within((y - o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                (y - o).abs()
            ));
        }
        if let Some(x) = opt(cell(r, cx)) {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, numpy {x:e}"));
            }
        }
        if cell(r, cm) == "up" {
            let key = (cell(r, cv).to_string(), cell(r, ca2).to_string());
            if let Some(&(py, pb)) = last.get(&key) {
                report.mono_steps += 1;
                if !within(py - y, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not rising: {py:e} then {y:e}"));
                }
            }
            last.insert(key, (y, bound));
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    checked(
        writeln!(io::stderr(), "{} {function}: {report:?}", t.name),
        "failed printing to stderr",
    );
    report
}

/// `|a - b| <= k * eps * |b|` in the type `T` (a helper for the route P tests).
#[cfg(test)]
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_fixture_values_preserve_values_and_reject_errors() {
        assert_eq!(checked::<u32, &str>(Ok(7), "parse"), 7);
        assert!(std::panic::catch_unwind(|| checked::<u32, _>(Err("bad"), "parse")).is_err());
        assert_eq!(required(Some(7), 0, "missing"), 7);
        assert!(std::panic::catch_unwind(|| required::<u32>(None, 0, "missing")).is_err());
    }

    #[test]
    fn malformed_fields_panic_instead_of_returning_fallbacks() {
        assert!(std::panic::catch_unwind(|| num("bad number")).is_err());
        assert!(std::panic::catch_unwind(|| passes("-1")).is_err());
        assert!(std::panic::catch_unwind(|| arrangement("unknown")).is_err());
        let rating = Rating {
            duty: 1.0_f64,
            t_hot_out: 2.0,
            t_cold_out: 3.0,
        };
        for tag in ["counterflow", "counterflow/unknown"] {
            assert!(std::panic::catch_unwind(|| field(tag, rating)).is_err());
        }
        let row = vec!["value".to_string()];
        assert_eq!(cell(&row, 0), "value");
        assert!(std::panic::catch_unwind(|| cell(&row, 1)).is_err());
        assert!(std::panic::catch_unwind(|| cell(&[], 0)).is_err());
        let table = Table {
            name: "test".to_string(),
            columns: vec!["a1".to_string()],
            rows: Vec::new(),
        };
        assert_eq!(table.col("a1"), 0);
        assert!(std::panic::catch_unwind(|| table.col("missing")).is_err());
    }

    #[test]
    fn variant_helpers_select_arrangements_and_rating_fields() {
        assert_eq!(passes("4"), 4);
        for (tag, want) in [
            ("counterflow", Arrangement::Counterflow),
            ("parallel_flow", Arrangement::ParallelFlow),
            ("shell_tube_2", Arrangement::ShellTube { shell_passes: 2 }),
            ("crossflow_unmixed", Arrangement::CrossflowUnmixed),
            ("crossflow_cmax_mixed", Arrangement::CrossflowCmaxMixed),
            ("crossflow_cmin_mixed", Arrangement::CrossflowCminMixed),
            ("crossflow_both_mixed", Arrangement::CrossflowBothMixed),
        ] {
            assert_eq!(arrangement(tag), want);
        }
        let rating = Rating {
            duty: 1.0_f64,
            t_hot_out: 2.0,
            t_cold_out: 3.0,
        };
        for (tag, want) in [("duty", 1.0_f64), ("t_hot_out", 2.0), ("t_cold_out", 3.0)] {
            assert_eq!(
                field(&format!("counterflow/{tag}"), rating).to_bits(),
                want.to_bits()
            );
        }
    }

    #[test]
    fn relative_bounds_include_the_boundary_and_reject_nan() {
        assert!(close(1.0_f64 + f64::EPSILON, 1.0, 1.0));
        assert!(!close(1.0_f64 + 2.0 * f64::EPSILON, 1.0, 1.0));
        assert!(close(1.0_f32 + f32::EPSILON, 1.0, 1.0));
        assert!(!close(f64::NAN, 1.0, 1.0));
    }

    #[test]
    #[should_panic(expected = "no rows of missing_function")]
    fn replay_rejects_a_missing_function() {
        replay::<f64, _>("missing_function", |_, _| Ok(0.0));
    }
}
