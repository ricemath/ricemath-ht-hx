#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Writes the validation report: one JSON object per public function and float type.
//!
//! Usage: `validation_report <output.json>`. The order is the module order in `src/lib.rs`,
//! then the function order in each module, with `f64` before `f32`. Keys are fixed, and
//! `worst` uses `{:.3e}`. Replay failures panic, so a written file means every row passed.
//! The helper prints one line per replay on the standard error stream.

#[path = "../tests/common/mod.rs"]
mod common;

use std::env;
use std::fs;
use std::path::Path;

use ricemath_ht_hx::{Error, Float};

/// Appends the `f64` replay, then the `f32` replay, of one function.
///
/// One macro keeps the two closures identical and the float order fixed.
macro_rules! both {
    ($lines:ident, $name:literal, |$v:tt, $a:ident| $body:expr) => {
        push::<f64>($lines, $name, |$v, $a| $body);
        push::<f32>($lines, $name, |$v, $a| $body);
    };
}

fn push<T: Float>(lines: &mut Vec<String>, name: &str, f: impl Fn(&str, &[T]) -> Result<T, Error>) {
    let ty = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let report = common::replay(name, f);
    let common::Report {
        rows,
        error_rows,
        x_rows,
        worst,
        ..
    } = report;
    lines.push(format!(
        "{{\"name\": \"{name}\", \"type\": \"{ty}\", \"rows\": {rows}, \"error_rows\": {error_rows}, \"x_rows\": {x_rows}, \"worst\": {worst:.3e}}}"
    ));
}

/// Module order of `src/lib.rs`, and within each module the source order of its functions.
fn collect(lines: &mut Vec<String>) {
    both!(lines, "shell_tube_correction_factor", |v, a| {
        ricemath_ht_hx::shell_tube_correction_factor(a[0], a[1], common::passes(v))
    });
    both!(lines, "shell_tube_max_p", |v, a| {
        ricemath_ht_hx::shell_tube_max_p(a[0], common::passes(v))
    });
    both!(lines, "crossflow_unmixed_ntu", |_, a| {
        ricemath_ht_hx::crossflow_unmixed_ntu(a[0], a[1])
    });
    both!(lines, "crossflow_cmax_mixed_effectiveness", |_, a| {
        ricemath_ht_hx::crossflow_cmax_mixed_effectiveness(a[0], a[1])
    });
    both!(lines, "crossflow_cmin_mixed_effectiveness", |_, a| {
        ricemath_ht_hx::crossflow_cmin_mixed_effectiveness(a[0], a[1])
    });
    both!(lines, "crossflow_both_mixed_effectiveness", |_, a| {
        ricemath_ht_hx::crossflow_both_mixed_effectiveness(a[0], a[1])
    });
    both!(lines, "crossflow_cmax_mixed_ntu", |_, a| {
        ricemath_ht_hx::crossflow_cmax_mixed_ntu(a[0], a[1])
    });
    both!(lines, "crossflow_cmin_mixed_ntu", |_, a| {
        ricemath_ht_hx::crossflow_cmin_mixed_ntu(a[0], a[1])
    });
    both!(lines, "crossflow_unmixed_effectiveness", |_, a| {
        ricemath_ht_hx::crossflow_unmixed_effectiveness(a[0], a[1])
    });
    both!(lines, "counterflow_effectiveness", |_, a| {
        ricemath_ht_hx::counterflow_effectiveness(a[0], a[1])
    });
    both!(lines, "parallel_flow_effectiveness", |_, a| {
        ricemath_ht_hx::parallel_flow_effectiveness(a[0], a[1])
    });
    both!(lines, "phase_change_effectiveness", |_, a| {
        ricemath_ht_hx::phase_change_effectiveness(a[0])
    });
    both!(lines, "counterflow_ntu", |_, a| {
        ricemath_ht_hx::counterflow_ntu(a[0], a[1])
    });
    both!(lines, "parallel_flow_ntu", |_, a| {
        ricemath_ht_hx::parallel_flow_ntu(a[0], a[1])
    });
    both!(lines, "phase_change_ntu", |_, a| {
        ricemath_ht_hx::phase_change_ntu(a[0])
    });
    both!(lines, "log_mean_temperature_difference", |_, a| {
        ricemath_ht_hx::log_mean_temperature_difference(a[0], a[1])
    });
    both!(lines, "counterflow_lmtd", |_, a| {
        ricemath_ht_hx::counterflow_lmtd(a[0], a[1], a[2], a[3])
    });
    both!(lines, "parallel_flow_lmtd", |_, a| {
        ricemath_ht_hx::parallel_flow_lmtd(a[0], a[1], a[2], a[3])
    });
    both!(lines, "effectiveness", |v, a| {
        ricemath_ht_hx::effectiveness(common::arrangement(v), a[0], a[1])
    });
    both!(lines, "rate", |v, a| {
        ricemath_ht_hx::rate(common::arrangement(v), a[0], a[1], a[2], a[3], a[4])
            .map(|r| common::field(v, r))
    });
    both!(lines, "shell_tube_effectiveness", |v, a| {
        ricemath_ht_hx::shell_tube_effectiveness(a[0], a[1], common::passes(v))
    });
    both!(lines, "shell_tube_ntu", |v, a| {
        ricemath_ht_hx::shell_tube_ntu(a[0], a[1], common::passes(v))
    });
}

fn write_report(path: &str, lines: &[String]) {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .unwrap_or_else(|err| panic!("mkdir {}: {err}", parent.display()));
        }
    }
    let mut text = String::from("[\n");
    for (i, line) in lines.iter().enumerate() {
        text.push_str(line);
        if i + 1 != lines.len() {
            text.push(',');
        }
        text.push('\n');
    }
    text.push_str("]\n");
    fs::write(path, text).unwrap_or_else(|err| panic!("write {path}: {err}"));
}

fn main() {
    let mut args = env::args();
    let _program = args.next();
    let path = args
        .next()
        .unwrap_or_else(|| panic!("usage: validation_report <output.json>"));
    let mut lines = Vec::new();
    collect(&mut lines);
    assert_eq!(
        lines.len(),
        44,
        "one entry for each of the 22 functions and both float types"
    );
    write_report(&path, &lines);
}
