//! Native call results for language binding fixture replays; no oracle values are emitted.
use ricemath_ht_hx::Float;
use ricemath_ht_hx_wasm::{FUNCTION_NAMES, Fault, call};
use std::collections::BTreeMap;
use std::io::{self, Write};

type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;

macro_rules! fixtures {
    ($($path:literal),+ $(,)?) => { [$(($path, include_str!(concat!("../../tests/", $path)))),+] };
}

fn arrangement(tag: &str) -> Result<[f64; 2]> {
    let tag = tag.split('/').next().ok_or("empty arrangement")?;
    for prefix in ["shell_tube_", "st"] {
        if let Some(n) = tag.strip_prefix(prefix) {
            return Ok([2.0, n.parse()?]);
        }
    }
    let code = match tag {
        "counterflow" | "Counterflow" | "cf" => 0,
        "parallel_flow" | "ParallelFlow" | "pf" => 1,
        "crossflow_unmixed" | "CrossflowUnmixed" | "cu" => 3,
        "crossflow_cmax_mixed" | "CrossflowCmaxMixed" | "cmaxm" => 4,
        "crossflow_cmin_mixed" | "CrossflowCminMixed" | "cminm" => 5,
        "crossflow_both_mixed" | "CrossflowBothMixed" | "both" => 6,
        _ => return Err(format!("unknown arrangement {tag}").into()),
    };
    Ok([f64::from(code), 0.0])
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn row<T: Float>(
    name: &str,
    line: &str,
    header: &[&str],
    at: &str,
    out: &mut impl Write,
) -> Result<usize> {
    let fields: Vec<_> = line.split('\t').collect();
    if fields.len() != header.len() {
        return Err(format!("{at}: wrong column count").into());
    }
    let cols: BTreeMap<_, _> = header.iter().copied().zip(fields).collect();
    let get = |key| {
        cols.get(key)
            .copied()
            .ok_or_else(|| format!("{at}: missing {key}"))
    };
    let function = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str().ok() == Some(name))
        .ok_or("unknown function")?;
    let variant = cols
        .get("variant")
        .or_else(|| cols.get("arrangement"))
        .copied()
        .unwrap_or("-");
    let mut args = Vec::new();
    if let (Some(p), Some(r)) = (cols.get("p"), cols.get("r")) {
        args.extend([p.parse::<f64>()?, r.parse::<f64>()?]);
    }
    for i in 1..=6 {
        if let Some(value) = cols.get(format!("a{i}").as_str()).filter(|s| **s != "-") {
            args.push(value.parse::<f64>()?);
        }
    }
    // Mean-difference a5 is duty only for UA; a6 selects a P/R result, never an input.
    if name == "p_and_r" || name == "mean_temperature_difference" {
        args.truncate(4);
    } else if name == "ua_from_temperatures" {
        args.truncate(5);
    }
    if matches!(function, 13 | 14 | 22 | 23) {
        args.push(variant.parse()?);
    }
    if matches!(function, 15 | 20 | 21 | 33..=36) {
        args.splice(0..0, arrangement(variant)?);
    }
    let mut values = Vec::new();
    let (status, field, error) = match call::<T>(u32::try_from(function)?, &args, &mut values) {
        Ok(()) => (0, String::new(), "-".into()),
        Err(Fault::BadCall(reason)) => return Err(format!("{at}: BadCall: {reason}").into()),
        Err(Fault::Core(fault)) => {
            let detail = fault.detail();
            let field: String = detail
                .field
                .iter()
                .take_while(|c| **c != 0)
                .map(|c| char::from(c.to_ne_bytes()[0]))
                .collect();
            let error = match detail.code % 256 {
                1 => format!("InvalidInput:{field}"),
                2 => "NoValue".into(),
                3 => "NoConvergence".into(),
                code => return Err(format!("{at}: unknown core error {code}").into()),
            };
            (detail.code, field, error)
        }
    };
    let is_f32 = T::MANTISSA_DIGITS != 53;
    if let Some(expected) = cols.get("error") {
        if error != *expected {
            return Err(format!("{at}: expected {expected}, got {error}").into());
        }
    } else if status != 0 {
        // The shell files hold values only; an f32 call may fail where f64 does not.
        if is_f32 {
            return Ok(0);
        }
        return Err(format!("{at}: unexpected error {error}").into());
    } else if let (Some(o), Some(k)) = (cols.get("o"), cols.get("k")) {
        // Reference value at the tolerance of the Rust test: k ulps (f64), 1e-3 for the forward f32 rows.
        let (o, k): (f64, f64) = (o.parse()?, k.parse()?);
        let got = values.first().copied().ok_or("no result")?;
        if is_f32 {
            if name.ends_with("_p") && (got - o).abs() > 1e-3 * o.abs().max(1e-6) {
                return Err(format!("{at}: got {got}, reference {o}").into());
            }
        } else if (got - o).abs() > k * f64::EPSILON * o.abs() {
            return Err(format!("{at}: got {got}, reference {o}").into());
        }
    }
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    writeln!(
        out,
        "R\t{precision}\t{function}\t{at}\t{}\t{}\t{status}\t{}",
        hex(&args),
        hex(&values),
        if field.is_empty() { "-" } else { &field }
    )?;
    Ok(1)
}

fn main() -> Result<()> {
    let files = fixtures!(
        "fixtures/values.tsv",
        "fixtures/values_f32.tsv",
        "data/both_mixed_inverse.tsv",
        "data/both_mixed_inverse_f32.tsv",
        "data/correction_any.tsv",
        "data/correction_any_f32.tsv",
        "data/crossflow_approximation.tsv",
        "data/crossflow_approximation_f32.tsv",
        "data/flow_profiles.tsv",
        "data/flow_profiles_f32.tsv",
        "data/mean_difference.tsv",
        "data/mean_difference_f32.tsv",
        "data/both_mixed_f.tsv",
        "data/both_mixed_f_f32.tsv",
        "data/shell_f_h.tsv",
        "data/shell_j_x.tsv",
        "data/series_units.tsv",
        "data/series_units_f32.tsv",
        "data/sizing.tsv",
        "data/sizing_f32.tsv",
    );
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    for (file, text) in files {
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let (_, header) = lines.next().ok_or("missing header")?;
        let header: Vec<_> = header.split('\t').collect();
        for (index, line) in lines {
            let name = line.split('\t').next().ok_or("missing function")?;
            let at = format!("{file}:{}", index + 1);
            if file.contains("shell_") {
                count += row::<f64>(name, line, &header, &at, &mut out)?;
                count += row::<f32>(name, line, &header, &at, &mut out)?;
            } else if file.contains("_f32") {
                count += row::<f32>(name, line, &header, &at, &mut out)?;
            } else {
                count += row::<f64>(name, line, &header, &at, &mut out)?;
            }
                }
                row::<f32>(name, line, &header, &at, &mut out)?;
            } else {
                row::<f64>(name, line, &header, &at, &mut out)?;
            }
            count += 1;
        }
    }
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
