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
use std::io;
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

/// Gets a fixture argument, reporting a malformed row through the replay helper.
fn argument<T: Float>(args: &[T], index: usize) -> Result<T, Error> {
    args.get(index).copied().ok_or(Error::InvalidInput {
        name: "args",
        reason: "missing fixture argument",
    })
}

/// Module order of `src/lib.rs`, and within each module the source order of its functions.
fn collect(lines: &mut Vec<String>) {
    both!(lines, "shell_tube_correction_factor", |v, a| {
        ricemath_ht_hx::shell_tube_correction_factor(
            argument(a, 0)?,
            argument(a, 1)?,
            common::passes(v),
        )
    });
    both!(lines, "shell_tube_max_p", |v, a| {
        ricemath_ht_hx::shell_tube_max_p(argument(a, 0)?, common::passes(v))
    });
    both!(lines, "crossflow_unmixed_ntu", |_, a| {
        ricemath_ht_hx::crossflow_unmixed_ntu(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "crossflow_cmax_mixed_effectiveness", |_, a| {
        ricemath_ht_hx::crossflow_cmax_mixed_effectiveness(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "crossflow_cmin_mixed_effectiveness", |_, a| {
        ricemath_ht_hx::crossflow_cmin_mixed_effectiveness(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "crossflow_both_mixed_effectiveness", |_, a| {
        ricemath_ht_hx::crossflow_both_mixed_effectiveness(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "crossflow_cmax_mixed_ntu", |_, a| {
        ricemath_ht_hx::crossflow_cmax_mixed_ntu(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "crossflow_cmin_mixed_ntu", |_, a| {
        ricemath_ht_hx::crossflow_cmin_mixed_ntu(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "crossflow_unmixed_effectiveness", |_, a| {
        ricemath_ht_hx::crossflow_unmixed_effectiveness(argument(a, 0)?, argument(a, 1)?)
    });
    collect_flow_and_rating(lines);
}

/// Continues in source order with flow, LMTD, rating and shell-and-tube functions.
fn collect_flow_and_rating(lines: &mut Vec<String>) {
    both!(lines, "counterflow_effectiveness", |_, a| {
        ricemath_ht_hx::counterflow_effectiveness(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "parallel_flow_effectiveness", |_, a| {
        ricemath_ht_hx::parallel_flow_effectiveness(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "phase_change_effectiveness", |_, a| {
        ricemath_ht_hx::phase_change_effectiveness(argument(a, 0)?)
    });
    both!(lines, "counterflow_ntu", |_, a| {
        ricemath_ht_hx::counterflow_ntu(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "parallel_flow_ntu", |_, a| {
        ricemath_ht_hx::parallel_flow_ntu(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "phase_change_ntu", |_, a| {
        ricemath_ht_hx::phase_change_ntu(argument(a, 0)?)
    });
    both!(lines, "log_mean_temperature_difference", |_, a| {
        ricemath_ht_hx::log_mean_temperature_difference(argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "counterflow_lmtd", |_, a| {
        ricemath_ht_hx::counterflow_lmtd(
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?,
            argument(a, 3)?,
        )
    });
    both!(lines, "parallel_flow_lmtd", |_, a| {
        ricemath_ht_hx::parallel_flow_lmtd(
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?,
            argument(a, 3)?,
        )
    });
    both!(lines, "effectiveness", |v, a| {
        ricemath_ht_hx::effectiveness(common::arrangement(v), argument(a, 0)?, argument(a, 1)?)
    });
    both!(lines, "rate", |v, a| {
        ricemath_ht_hx::rate(
            common::arrangement(v),
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?,
            argument(a, 3)?,
            argument(a, 4)?,
        )
        .map(|r| common::field(v, r))
    });
    both!(lines, "shell_tube_effectiveness", |v, a| {
        ricemath_ht_hx::shell_tube_effectiveness(
            argument(a, 0)?,
            argument(a, 1)?,
            common::passes(v),
        )
    });
    both!(lines, "shell_tube_ntu", |v, a| {
        ricemath_ht_hx::shell_tube_ntu(argument(a, 0)?, argument(a, 1)?, common::passes(v))
    });
}

fn write_report(path: &str, lines: &[String]) -> io::Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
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
    fs::write(path, text)
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut args = env::args();
    let _program = args.next();
    let path = args
        .next()
        .ok_or("usage: validation_report <output.json>")?;
    let mut lines = Vec::new();
    collect(&mut lines);
    assert_eq!(
        lines.len(),
        44,
        "one entry for each of the 22 functions and both float types"
    );
    write_report(&path, &lines)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_argument_lookup_returns_values_or_input_errors() {
        let args = [0.0_f64, -0.0, f64::INFINITY];
        for (index, want) in args.iter().enumerate() {
            assert_eq!(argument(&args, index).unwrap().to_bits(), want.to_bits());
        }
        assert!(matches!(
            argument(&args, args.len()),
            Err(Error::InvalidInput { name: "args", .. })
        ));
        assert!(argument::<f32>(&[], 0).is_err());
    }
}
