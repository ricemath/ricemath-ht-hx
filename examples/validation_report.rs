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

/// How one reference file is replayed: its files, its columns and its tolerance rule.
struct Source {
    /// The file of `f64` rows in `tests/data/`.
    file: &'static str,
    /// The file of `f32` rows, or `None` when the function has no `f32` entry.
    file32: Option<&'static str>,
    /// The argument columns, in the order of the signature.
    args: &'static [&'static str],
    /// The oracle column and the optional route X column of each output value.
    outs: &'static [(&'static str, &'static str)],
    /// The bound of a row: NaN skips the row. Arguments: is `f32`, function, `o`, `k`, `scale`.
    bound: fn(bool, &str, f64, f64, f64) -> f64,
    /// Whether route X is checked, as the test of the function does.
    use_x: bool,
}

fn machine_eps(is32: bool) -> f64 {
    if is32 {
        f64::from(f32::EPSILON)
    } else {
        f64::EPSILON
    }
}

/// The rule `k * eps * scale` of the generated files.
fn bound_scaled(is32: bool, _: &str, _: f64, k: f64, scale: f64) -> f64 {
    k * machine_eps(is32) * scale
}

/// The rule `k * eps * |o|` of the approximation test.
fn bound_o(is32: bool, _: &str, o: f64, k: f64, _: f64) -> f64 {
    k * machine_eps(is32) * o.abs()
}

/// The rule `4096 * eps * |o|` of the both-mixed F test.
fn bound_4096(is32: bool, _: &str, o: f64, _: f64, _: f64) -> f64 {
    4096.0 * machine_eps(is32) * o.abs()
}

/// Forward shell rows: `k eps |o|` in `f64`, a relative `1e-3` in `f32`, as the shell tests do.
fn bound_shell_forward(is32: bool, _: &str, o: f64, k: f64, _: f64) -> f64 {
    if is32 {
        1e-3 * o.abs().max(1e-6)
    } else {
        k * f64::EPSILON * o.abs()
    }
}

/// Rows of the `f64` inverse and correction functions of a shell: `k eps |o|`.
fn bound_shell_inverse(_: bool, _: &str, o: f64, k: f64, _: f64) -> f64 {
    k * f64::EPSILON * o.abs()
}

/// The J2 shell forward rows: `k eps |o|` in `f64`, `2e-3` relative in `f32` on the rows with `k <= 2000`.
fn bound_shell_j2(is32: bool, _: &str, o: f64, k: f64, _: f64) -> f64 {
    if !is32 {
        k * f64::EPSILON * o.abs()
    } else if k > 2000.0 {
        f64::NAN
    } else {
        2e-3 * o.abs().max(1e-2)
    }
}

fn data_text(file: &str) -> Result<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join(file);
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Gives an arrangement of a reference row: short codes of the sizing files, or the long names.
fn arrangement_of(code: &str) -> Result<ricemath_ht_hx::Arrangement, Error> {
    use ricemath_ht_hx::Arrangement as A;
    Ok(match code {
        "cf" | "Counterflow" => A::Counterflow,
        "pf" | "ParallelFlow" => A::ParallelFlow,
        "st0" => A::ShellTube { shell_passes: 0 },
        "st1" => A::ShellTube { shell_passes: 1 },
        "st2" => A::ShellTube { shell_passes: 2 },
        "st4" => A::ShellTube { shell_passes: 4 },
        "cu" | "CrossflowUnmixed" => A::CrossflowUnmixed,
        "cmaxm" | "CrossflowCmaxMixed" => A::CrossflowCmaxMixed,
        "cminm" | "CrossflowCminMixed" => A::CrossflowCminMixed,
        "both" | "CrossflowBothMixed" => A::CrossflowBothMixed,
        _ => {
            return Err(Error::InvalidInput {
                name: "arrangement",
                reason: "not an arrangement code of the reference files",
            });
        }
    })
}

/// Turns a one-value result into the list form of `push_ref`.
fn one<T: Float>(r: Result<T, Error>) -> Result<Vec<f64>, Error> {
    r.map(|y| vec![y.to_f64()])
}

/// The counts of one replayed entry.
#[derive(Default)]
struct Tally {
    rows: usize,
    error_rows: usize,
    x_rows: usize,
    worst: f64,
}

/// One file and one function: the header and the names for messages.
struct Context<'a> {
    file: &'a str,
    name: &'a str,
    src: &'a Source,
    head: Vec<&'a str>,
    is32: bool,
}

impl Context<'_> {
    fn col(&self, c: &str) -> Option<usize> {
        self.head.iter().position(|h| *h == c)
    }

    fn need(&self, c: &str) -> Result<usize, String> {
        self.col(c).ok_or(format!("{}: no column {c}", self.file))
    }
}

fn cell<'a>(c: &[&'a str], i: usize) -> Result<&'a str, String> {
    c.get(i).copied().ok_or(format!("short row at column {i}"))
}

fn number(c: &[&str], i: usize) -> Result<f64, String> {
    let t = cell(c, i)?;
    t.parse().map_err(|_| format!("bad number {t:?}"))
}

/// Checks the error text of a row that must give an error.
fn error_matches(error: &str, got: &Result<Vec<f64>, Error>) -> bool {
    match error.strip_prefix("InvalidInput:") {
        Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Replays one row; returns `false` when the rule of the source skips it.
fn replay_row<T: Float>(
    cx: &Context<'_>,
    line: &str,
    f: &impl Fn(&str, &[T]) -> Result<Vec<f64>, Error>,
    tally: &mut Tally,
) -> Result<(), String> {
    let c: Vec<&str> = line.split('\t').collect();
    if cell(&c, cx.col("function").unwrap_or(0))? != cx.name {
        return Ok(());
    }
    let variant = match cx.col("variant").or_else(|| cx.col("arrangement")) {
        Some(i) => cell(&c, i)?,
        None => "",
    };
    let error = match cx.col("error") {
        Some(i) => cell(&c, i)?,
        None => "-",
    };
    let o_first = cell(&c, cx.need(cx.src.outs.first().map_or("o", |p| p.0))?)?
        .parse::<f64>()
        .unwrap_or(0.0);
    let k = match cx.col("k") {
        Some(i) => number(&c, i).unwrap_or(f64::NAN),
        None => f64::NAN,
    };
    let scale = match cx.col("scale") {
        Some(i) => number(&c, i).unwrap_or_else(|_| o_first.abs()),
        None => o_first.abs(),
    };
    if error == "-" && (cx.src.bound)(cx.is32, cx.name, o_first, k, scale).is_nan() {
        return Ok(());
    }
    let mut a: Vec<T> = Vec::new();
    for column in cx.src.args {
        let t = cell(&c, cx.need(column)?)?;
        if t != "-" {
            a.push(T::from_f64(number(&c, cx.need(column)?)?));
        }
    }
    tally.rows += 1;
    let got = f(variant, &a);
    if error != "-" {
        tally.error_rows += 1;
        return if error_matches(error, &got) {
            Ok(())
        } else {
            Err(format!(
                "{} {}: expected {error}, got {got:?}: {line}",
                cx.file, cx.name
            ))
        };
    }
    let y = got.map_err(|e| format!("{} {}: error {e:?}: {line}", cx.file, cx.name))?;
    let mut counted_x = false;
    for (i, (oc, xc)) in cx.src.outs.iter().enumerate() {
        let got_i = y.get(i).copied().ok_or("missing output value")?;
        let o = number(&c, cx.need(oc)?)?;
        let bound = (cx.src.bound)(cx.is32, cx.name, o, k, scale);
        let unit = machine_eps(cx.is32) * scale;
        if unit > 0.0 {
            tally.worst = tally.worst.max((got_i - o).abs() / unit);
        }
        if (got_i - o).abs() > bound {
            return Err(format!(
                "{} {}: got {got_i:e}, oracle {o:e}: {line}",
                cx.file, cx.name
            ));
        }
        let x = cx
            .col(xc)
            .and_then(|j| cell(&c, j).ok()?.parse::<f64>().ok());
        if let (true, Some(x)) = (cx.src.use_x, x) {
            counted_x = true;
            if (got_i - x).abs() > bound + (x - o).abs() {
                return Err(format!("{} {}: route X: {line}", cx.file, cx.name));
            }
        }
    }
    tally.x_rows += usize::from(counted_x);
    Ok(())
}

/// Replays the rows of `name` in the file of `src` and appends one report line.
fn push_ref<T: Float>(
    lines: &mut Vec<String>,
    name: &str,
    src: &Source,
    f: impl Fn(&str, &[T]) -> Result<Vec<f64>, Error>,
) -> Result<(), String> {
    let is32 = T::MANTISSA_DIGITS != 53;
    let ty = if is32 { "f32" } else { "f64" };
    let Some(file) = (if is32 { src.file32 } else { Some(src.file) }) else {
        return Ok(());
    };
    let text = data_text(file)?;
    let mut rows_iter = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = rows_iter
        .next()
        .ok_or(format!("{file}: no header"))?
        .split('\t')
        .collect();
    let cx = Context {
        file,
        name,
        src,
        head,
        is32,
    };
    let mut tally = Tally::default();
    for line in rows_iter {
        replay_row(&cx, line, &f, &mut tally)?;
    }
    if tally.rows == 0 {
        return Err(format!("{file}: no rows of {name}"));
    }
    let Tally {
        rows,
        error_rows,
        x_rows,
        worst,
    } = tally;
    lines.push(format!(
        "{{\"name\": \"{name}\", \"type\": \"{ty}\", \"rows\": {rows}, \"error_rows\": {error_rows}, \"x_rows\": {x_rows}, \"worst\": {worst:.3e}}}"
    ));
    Ok(())
}

/// Appends the `f64` entry, then the `f32` entry when the source has `f32` rows.
macro_rules! reference {
    ($lines:ident, $name:literal, $src:expr, |$v:tt, $a:ident| $body:expr) => {
        push_ref::<f64>($lines, $name, &$src, |$v, $a| $body)?;
        push_ref::<f32>($lines, $name, &$src, |$v, $a| $body)?;
    };
}

/// Gets a whole-number fixture argument (a series count or an index).
fn count<T: Float>(args: &[T], index: usize) -> Result<u32, Error> {
    format!("{}", argument(args, index)?.to_f64())
        .parse()
        .map_err(|_| Error::InvalidInput {
            name: "args",
            reason: "fixture argument is not a count",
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

/// Entries of the functions that the first release did not report, in the order of `src/lib.rs`.
fn collect_more(lines: &mut Vec<String>) -> Result<(), String> {
    collect_more_head(lines)?;
    collect_more_flow(lines)?;
    collect_more_temperatures(lines)?;
    collect_more_shells(lines)
}

/// The correction factors and the both-mixed inverse.
fn collect_more_head(lines: &mut Vec<String>) -> Result<(), String> {
    use ricemath_ht_hx as h;
    let g = |f: &'static str, f32: bool| Source {
        file: f,
        file32: if f32 { Some(f) } else { None },
        args: &["a1", "a2"],
        outs: &[("o", "x")],
        bound: bound_scaled,
        use_x: true,
    };
    let two = |f: &'static str, f32f: &'static str| Source {
        file32: Some(f32f),
        ..g(f, false)
    };
    reference!(
        lines,
        "correction_factor",
        two("correction_any.tsv", "correction_any_f32.tsv"),
        |v, a| one(h::correction::correction_factor(
            arrangement_of(v)?,
            argument(a, 0)?,
            argument(a, 1)?
        ))
    );
    let both_f = Source {
        args: &["p", "r"],
        outs: &[("o", "")],
        bound: bound_4096,
        use_x: false,
        ..two("both_mixed_f.tsv", "both_mixed_f_f32.tsv")
    };
    reference!(
        lines,
        "crossflow_both_mixed_correction_factor",
        both_f,
        |_, a| one(
            h::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor(
                argument(a, 0)?,
                argument(a, 1)?
            )
        )
    );
    let inverse = two("both_mixed_inverse.tsv", "both_mixed_inverse_f32.tsv");
    reference!(lines, "crossflow_both_mixed_ntu", inverse, |_, a| one(
        h::crossflow_mixed::crossflow_both_mixed_ntu(argument(a, 0)?, argument(a, 1)?)
    ));
    let inverse = two("both_mixed_inverse.tsv", "both_mixed_inverse_f32.tsv");
    reference!(lines, "crossflow_both_mixed_peak", inverse, |_, a| one(
        h::crossflow_mixed::crossflow_both_mixed_peak(argument(a, 0)?).map(|p| p[0])
    ));
    collect_more_flow(lines)
}

/// The approximation and the stream temperature profiles.
fn collect_more_flow(lines: &mut Vec<String>) -> Result<(), String> {
    use ricemath_ht_hx as h;
    let two = |f: &'static str, f32f: &'static str| Source {
        file: f,
        file32: Some(f32f),
        args: &["a1", "a2"],
        outs: &[("o", "x")],
        bound: bound_scaled,
        use_x: true,
    };
    let approx = Source {
        outs: &[("o", "")],
        bound: bound_o,
        use_x: false,
        ..two(
            "crossflow_approximation.tsv",
            "crossflow_approximation_f32.tsv",
        )
    };
    reference!(
        lines,
        "crossflow_unmixed_effectiveness_approx",
        approx,
        |_, a| one(
            h::crossflow_unmixed::crossflow_unmixed_effectiveness_approx(
                argument(a, 0)?,
                argument(a, 1)?
            )
        )
    );
    let profile = Source {
        args: &["a1", "a2", "a3", "a4", "a5", "a6"],
        outs: &[("o_h", "x_h"), ("o_c", "x_c")],
        ..two("flow_profiles.tsv", "flow_profiles_f32.tsv")
    };
    reference!(lines, "counterflow_temperatures_at", profile, |_, a| {
        h::flow::counterflow_temperatures_at(
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?,
            argument(a, 3)?,
            argument(a, 4)?,
            argument(a, 5)?,
        )
        .map(|r| vec![r[0].to_f64(), r[1].to_f64()])
    });
    let profile = Source {
        args: &["a1", "a2", "a3", "a4", "a5", "a6"],
        outs: &[("o_h", "x_h"), ("o_c", "x_c")],
        ..two("flow_profiles.tsv", "flow_profiles_f32.tsv")
    };
    reference!(lines, "parallel_flow_temperatures_at", profile, |_, a| {
        h::flow::parallel_flow_temperatures_at(
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?,
            argument(a, 3)?,
            argument(a, 4)?,
            argument(a, 5)?,
        )
        .map(|r| vec![r[0].to_f64(), r[1].to_f64()])
    });
    Ok(())
}

/// The temperature-based, sizing and series functions of the second group.
fn collect_more_temperatures(lines: &mut Vec<String>) -> Result<(), String> {
    use ricemath_ht_hx as h;
    let six = |f: &'static str, f32f: &'static str| Source {
        file: f,
        file32: Some(f32f),
        args: &["a1", "a2", "a3", "a4", "a5", "a6"],
        outs: &[("o", "x")],
        bound: bound_scaled,
        use_x: true,
    };
    let diff = || six("mean_difference.tsv", "mean_difference_f32.tsv");
    reference!(lines, "mean_temperature_difference", diff(), |v, a| one(
        h::lmtd::mean_temperature_difference(
            arrangement_of(v)?,
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?,
            argument(a, 3)?,
        )
    ));
    reference!(lines, "p_and_r", diff(), |_, a| one(h::lmtd::p_and_r(
        argument(a, 0)?,
        argument(a, 1)?,
        argument(a, 2)?,
        argument(a, 3)?
    )
    .and_then(|p| {
        p.get(count(a, 5)? as usize)
            .copied()
            .ok_or(Error::InvalidInput {
                name: "args",
                reason: "index outside the pair",
            })
    })));
    reference!(lines, "ua_from_temperatures", diff(), |v, a| one(
        h::lmtd::ua_from_temperatures(
            arrangement_of(v)?,
            argument(a, 0)?,
            argument(a, 1)?,
            argument(a, 2)?,
            argument(a, 3)?,
            argument(a, 4)?,
        )
    ));
    let sizing = || six("sizing.tsv", "sizing_f32.tsv");
    reference!(lines, "ntu", sizing(), |v, a| one(h::rating::ntu(
        arrangement_of(v)?,
        argument(a, 0)?,
        argument(a, 1)?
    )));
    collect_more_sizing(lines)
}

/// Sizing and series functions.
fn collect_more_sizing(lines: &mut Vec<String>) -> Result<(), String> {
    use ricemath_ht_hx as h;
    let six = |f: &'static str, f32f: &'static str| Source {
        file: f,
        file32: Some(f32f),
        args: &["a1", "a2", "a3", "a4", "a5", "a6"],
        outs: &[("o", "x")],
        bound: bound_scaled,
        use_x: true,
    };
    let sizing = || six("sizing.tsv", "sizing_f32.tsv");
    reference!(lines, "size_ua", sizing(), |v, a| one(h::rating::size_ua(
        arrangement_of(v)?,
        argument(a, 0)?,
        argument(a, 1)?,
        argument(a, 2)?,
        argument(a, 3)?,
        argument(a, 4)?,
    )));
    let series = || Source {
        args: &["a1", "a2", "a3"],
        ..six("series_units.tsv", "series_units_f32.tsv")
    };
    reference!(
        lines,
        "series_counterflow_effectiveness",
        series(),
        |_, a| one(h::shell_tube::series_counterflow_effectiveness(
            argument(a, 0)?,
            argument(a, 1)?,
            count(a, 2)?
        ))
    );
    reference!(
        lines,
        "series_counterflow_unit_effectiveness",
        series(),
        |_, a| one(h::shell_tube::series_counterflow_unit_effectiveness(
            argument(a, 0)?,
            argument(a, 1)?,
            count(a, 2)?
        ))
    );
    reference!(
        lines,
        "series_parallel_effectiveness",
        series(),
        |_, a| one(h::shell_tube::series_parallel_effectiveness(
            argument(a, 0)?,
            argument(a, 1)?,
            count(a, 2)?
        ))
    );
    reference!(
        lines,
        "series_parallel_unit_effectiveness",
        series(),
        |_, a| one(h::shell_tube::series_parallel_unit_effectiveness(
            argument(a, 0)?,
            argument(a, 1)?,
            count(a, 2)?
        ))
    );
    Ok(())
}

/// The TEMA F, J, J2 and X shell functions.
fn collect_more_shells(lines: &mut Vec<String>) -> Result<(), String> {
    use ricemath_ht_hx as h;
    let shell = |f: &'static str, f32: bool, bound: fn(bool, &str, f64, f64, f64) -> f64| Source {
        file: f,
        file32: if f32 { Some(f) } else { None },
        args: &["a1", "a2"],
        outs: &[("o", "")],
        bound,
        use_x: false,
    };
    macro_rules! shells {
        ($file:literal, $p:ident, $ntu1:ident, $f:ident, $name_p:literal, $name_n:literal, $name_f:literal, $module:ident, $bp:expr) => {
            reference!(lines, $name_p, shell($file, true, $bp), |_, a| one(
                h::$module::$p(argument(a, 0)?, argument(a, 1)?)
            ));
            reference!(
                lines,
                $name_n,
                shell($file, false, bound_shell_inverse),
                |_, a| one(h::$module::$ntu1(argument(a, 0)?, argument(a, 1)?))
            );
            reference!(
                lines,
                $name_f,
                shell($file, false, bound_shell_inverse),
                |_, a| one(h::$module::$f(argument(a, 0)?, argument(a, 1)?))
            );
        };
    }
    shells!(
        "shell_f_h.tsv",
        shell_f_p,
        shell_f_ntu1,
        shell_f_correction_factor,
        "shell_f_p",
        "shell_f_ntu1",
        "shell_f_correction_factor",
        shell_f_h,
        bound_shell_forward
    );
    shells!(
        "shell_j_x.tsv",
        shell_j_p,
        shell_j_ntu1,
        shell_j_correction_factor,
        "shell_j_p",
        "shell_j_ntu1",
        "shell_j_correction_factor",
        shell_j_x,
        bound_shell_forward
    );
    shells!(
        "shell_j_x.tsv",
        shell_j2_p,
        shell_j2_ntu1,
        shell_j2_correction_factor,
        "shell_j2_p",
        "shell_j2_ntu1",
        "shell_j2_correction_factor",
        shell_j_x,
        bound_shell_j2
    );
    shells!(
        "shell_j_x.tsv",
        shell_x_p,
        shell_x_ntu1,
        shell_x_correction_factor,
        "shell_x_p",
        "shell_x_ntu1",
        "shell_x_correction_factor",
        shell_j_x,
        bound_shell_forward
    );
    Ok(())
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
    collect_more(&mut lines)?;
    assert_eq!(
        lines.len(),
        92,
        "one entry for each reported function and float type"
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
