//! Plain calls stay as they are: signatures, C declarations and result bits are pinned.
//!
//! The data file `tests/data/plain_api.txt` is written by this command, never by the test:
//!
//! ```sh
//! cargo test --offline --test plain_api_unchanged write_plain_api -- --ignored --nocapture \
//!   | sed -n '/^BEGIN-PLAIN-API$/,/^END-PLAIN-API$/p' | sed '1d;$d' > tests/data/plain_api.txt
//! ```
//!
//! Lines: `sig<TAB>name<TAB>signature` (from `src/`), `c<TAB>name<TAB>declaration` (from
//! `capi/include/ricemath_hx.h`), and `val<TAB>type<TAB>name<TAB>arrangement<TAB>count<TAB>
//! inputs<TAB>results` with all numbers as hex bits. A new function is allowed; a changed or
//! missing pinned item fails and names the function.
use core::fmt::Write as _;
use ricemath_ht_hx::{Arrangement, Float};
use ricemath_ht_hx::{batch, correction, crossflow_both_mixed_f as cbf, crossflow_inverse as cinv};
use ricemath_ht_hx::{crossflow_mixed as cm, crossflow_unmixed as cu, flow, flow_inverse as fi};
use ricemath_ht_hx::{lmtd, rating, shell_f_h as sf, shell_j_x as sj, shell_tube as st};
use std::collections::BTreeMap;
use std::fs;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Bit access for the two float types.
trait Bits: Float {
    fn bits(self) -> u64;
    fn from_bits_u64(b: u64) -> Self;
    fn name() -> &'static str;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
    fn from_bits_u64(b: u64) -> Self {
        f64::from_bits(b)
    }
    fn name() -> &'static str {
        "f64"
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
    fn from_bits_u64(b: u64) -> Self {
        f32::from_bits(u32::try_from(b).unwrap())
    }
    fn name() -> &'static str {
        "f32"
    }
}

fn arrangement(code: &str, count: u32) -> Option<Arrangement> {
    Some(match code {
        "0" => Arrangement::Counterflow,
        "1" => Arrangement::ParallelFlow,
        "2" => Arrangement::ShellTube {
            shell_passes: count,
        },
        "3" => Arrangement::CrossflowUnmixed,
        "4" => Arrangement::CrossflowCmaxMixed,
        "5" => Arrangement::CrossflowCminMixed,
        "6" => Arrangement::CrossflowBothMixed,
        _ => return None,
    })
}

fn one<T: Bits>(r: Result<T, ricemath_ht_hx::Error>) -> Vec<u64> {
    r.map_or_else(|_| Vec::new(), |v| vec![v.bits()])
}
fn two<T: Bits>(r: Result<[T; 2], ricemath_ht_hx::Error>) -> Vec<u64> {
    r.map_or_else(|_| Vec::new(), |v| vec![v[0].bits(), v[1].bits()])
}

/// Call a public scalar function by name. `None`: the name is not a scalar function here.
/// An empty vector is an error result.
fn call<T: Bits>(name: &str, arr: Option<Arrangement>, n: u32, a: &[T]) -> Option<Vec<u64>> {
    call_group_0(name, arr, n, a)
        .or_else(|| call_group_1(name, arr, n, a))
        .or_else(|| call_group_2(name, arr, n, a))
        .or_else(|| call_group_3(name, arr, n, a))
        .or_else(|| call_group_4(name, arr, n, a))
        .or_else(|| call_group_5(name, arr, n, a))
        .or_else(|| call_group_6(name, arr, n, a))
        .or_else(|| call_group_7(name, arr, n, a))
        .or_else(|| call_group_8(name, arr, n, a))
}

fn call_group_0<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f2 {
        ($f:expr) => {
            Some(one($f(x0?, x1?)))
        };
    }

    match name {
        "counterflow_effectiveness" => f2!(flow::counterflow_effectiveness),
        "parallel_flow_effectiveness" => f2!(flow::parallel_flow_effectiveness),
        "phase_change_effectiveness" => Some(one(flow::phase_change_effectiveness(x0?))),
        "counterflow_ntu" => f2!(fi::counterflow_ntu),
        "parallel_flow_ntu" => f2!(fi::parallel_flow_ntu),
        "phase_change_ntu" => Some(one(fi::phase_change_ntu(x0?))),
        _ => None,
    }
}

fn call_group_1<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f2 {
        ($f:expr) => {
            Some(one($f(x0?, x1?)))
        };
    }
    macro_rules! f4 {
        ($f:expr) => {
            Some(one($f(x0?, x1?, x2?, x3?)))
        };
    }

    match name {
        "counterflow_temperatures_at" => Some(two(flow::counterflow_temperatures_at(
            x0?, x1?, x2?, x3?, x4?, x5?,
        ))),
        "parallel_flow_temperatures_at" => Some(two(flow::parallel_flow_temperatures_at(
            x0?, x1?, x2?, x3?, x4?, x5?,
        ))),
        "log_mean_temperature_difference" => f2!(lmtd::log_mean_temperature_difference),
        "counterflow_lmtd" => f4!(lmtd::counterflow_lmtd),
        "parallel_flow_lmtd" => f4!(lmtd::parallel_flow_lmtd),
        "p_and_r" => Some(two(lmtd::p_and_r(x0?, x1?, x2?, x3?))),
        _ => None,
    }
}

fn call_group_2<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f5a {
        ($f:expr) => {
            Some(one($f(arr?, x0?, x1?, x2?, x3?)))
        };
    }
    macro_rules! f6a {
        ($f:expr) => {
            Some(one($f(arr?, x0?, x1?, x2?, x3?, x4?)))
        };
    }

    match name {
        "mean_temperature_difference" => f5a!(lmtd::mean_temperature_difference),
        "ua_from_temperatures" => f6a!(lmtd::ua_from_temperatures),
        "effectiveness" => Some(one(rating::effectiveness(arr?, x0?, x1?))),
        "ntu" => Some(one(rating::ntu(arr?, x0?, x1?))),
        "rate" => Some(rating::rate(arr?, x0?, x1?, x2?, x3?, x4?).map_or_else(
            |_| Vec::new(),
            |r| vec![r.duty.bits(), r.t_hot_out.bits(), r.t_cold_out.bits()],
        )),
        "size_ua" => Some(one(rating::size_ua(arr?, x0?, x1?, x2?, x3?, x4?))),
        _ => None,
    }
}

fn call_group_3<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f2 {
        ($f:expr) => {
            Some(one($f(x0?, x1?)))
        };
    }
    macro_rules! f2n {
        ($f:expr) => {
            Some(one($f(x0?, x1?, n)))
        };
    }

    match name {
        "shell_tube_correction_factor" => f2n!(correction::shell_tube_correction_factor),
        "shell_tube_max_p" => Some(one(correction::shell_tube_max_p(x0?, n))),
        "correction_factor" => Some(one(correction::correction_factor(arr?, x0?, x1?))),
        "crossflow_both_mixed_correction_factor" => {
            f2!(cbf::crossflow_both_mixed_correction_factor)
        }
        "crossflow_unmixed_ntu" => f2!(cinv::crossflow_unmixed_ntu),
        "crossflow_cmax_mixed_effectiveness" => f2!(cm::crossflow_cmax_mixed_effectiveness),
        _ => None,
    }
}

fn call_group_4<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f2 {
        ($f:expr) => {
            Some(one($f(x0?, x1?)))
        };
    }

    match name {
        "crossflow_cmin_mixed_effectiveness" => f2!(cm::crossflow_cmin_mixed_effectiveness),
        "crossflow_both_mixed_effectiveness" => f2!(cm::crossflow_both_mixed_effectiveness),
        "crossflow_cmax_mixed_ntu" => f2!(cm::crossflow_cmax_mixed_ntu),
        "crossflow_cmin_mixed_ntu" => f2!(cm::crossflow_cmin_mixed_ntu),
        "crossflow_both_mixed_peak" => Some(two(cm::crossflow_both_mixed_peak(x0?))),
        "crossflow_both_mixed_ntu" => f2!(cm::crossflow_both_mixed_ntu),
        _ => None,
    }
}

fn call_group_5<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f2 {
        ($f:expr) => {
            Some(one($f(x0?, x1?)))
        };
    }

    match name {
        "crossflow_unmixed_effectiveness" => f2!(cu::crossflow_unmixed_effectiveness),
        "crossflow_unmixed_effectiveness_approx" => {
            f2!(cu::crossflow_unmixed_effectiveness_approx)
        }
        "shell_f_p" => f2!(sf::shell_f_p),
        "shell_f_ntu1" => f2!(sf::shell_f_ntu1),
        "shell_f_correction_factor" => f2!(sf::shell_f_correction_factor),
        "shell_j_p" => f2!(sj::shell_j_p),
        _ => None,
    }
}

fn call_group_6<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f2 {
        ($f:expr) => {
            Some(one($f(x0?, x1?)))
        };
    }

    match name {
        "shell_j_ntu1" => f2!(sj::shell_j_ntu1),
        "shell_j_correction_factor" => f2!(sj::shell_j_correction_factor),
        "shell_x_p" => f2!(sj::shell_x_p),
        "shell_x_ntu1" => f2!(sj::shell_x_ntu1),
        "shell_x_correction_factor" => f2!(sj::shell_x_correction_factor),
        "shell_j2_p" => f2!(sj::shell_j2_p),
        _ => None,
    }
}

fn call_group_7<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f2 {
        ($f:expr) => {
            Some(one($f(x0?, x1?)))
        };
    }
    macro_rules! f2n {
        ($f:expr) => {
            Some(one($f(x0?, x1?, n)))
        };
    }

    match name {
        "shell_j2_ntu1" => f2!(sj::shell_j2_ntu1),
        "shell_j2_correction_factor" => f2!(sj::shell_j2_correction_factor),
        "shell_tube_effectiveness" => f2n!(st::shell_tube_effectiveness),
        "shell_tube_ntu" => f2n!(st::shell_tube_ntu),
        "series_counterflow_effectiveness" => f2n!(st::series_counterflow_effectiveness),
        "series_counterflow_unit_effectiveness" => {
            f2n!(st::series_counterflow_unit_effectiveness)
        }
        _ => None,
    }
}

fn call_group_8<T: Bits>(
    name: &str,
    arr: Option<Arrangement>,
    n: u32,
    a: &[T],
) -> Option<Vec<u64>> {
    let _ = (arr, n);
    let g = |i: usize| a.get(i).copied();
    let (x0, x1, x2, x3, x4, x5) = (g(0), g(1), g(2), g(3), g(4), g(5));
    let _ = (x0, x1, x2, x3, x4, x5);
    macro_rules! f2n {
        ($f:expr) => {
            Some(one($f(x0?, x1?, n)))
        };
    }

    match name {
        "series_parallel_effectiveness" => f2n!(st::series_parallel_effectiveness),
        "series_parallel_unit_effectiveness" => f2n!(st::series_parallel_unit_effectiveness),
        _ => None,
    }
}

/// One input point: arrangement code ("-" for none), the count (passes or units), the inputs.
type Point = (&'static str, u32, Vec<f64>);

/// Input points of each scalar function. These are inputs only; the results come from the
/// library when the data is written.
fn make_points(rows: &[&[f64]], with_arr: bool, with_n: bool) -> Vec<Point> {
    rows.iter()
        .enumerate()
        .map(|(i, r)| {
            let code = if with_arr {
                ["0", "2", "3"][i % 3]
            } else {
                "-"
            };
            let count = if with_arr && i % 3 == 1 {
                2
            } else if with_n {
                [1u32, 2, 3][i % 3] + 1
            } else {
                0
            };
            (code, count, r.to_vec())
        })
        .collect()
}

fn points(name: &str) -> Vec<Point> {
    let ntu_cr: &[&[f64]] = &[&[0.5, 0.5], &[1.5, 0.8], &[3.0, 0.25]];
    let eff_cr: &[&[f64]] = &[&[0.3, 0.5], &[0.6, 0.8], &[0.8, 0.25]];
    let p_r: &[&[f64]] = &[&[0.2, 0.5], &[0.3, 0.8], &[0.15, 1.5]];
    let ntu1_r: &[&[f64]] = &[&[0.5, 0.5], &[1.0, 0.8], &[2.0, 1.5]];
    let temps4: &[&[f64]] = &[
        &[400.0, 340.0, 300.0, 330.0],
        &[350.0, 320.0, 290.0, 310.0],
        &[500.0, 420.0, 310.0, 370.0],
    ];
    let rate5: &[&[f64]] = &[
        &[400.0, 300.0, 2000.0, 1500.0, 1800.0],
        &[350.0, 290.0, 1000.0, 3000.0, 2500.0],
        &[500.0, 310.0, 800.0, 800.0, 1000.0],
    ];
    let rate6: &[&[f64]] = &[
        &[400.0, 300.0, 2000.0, 1500.0, 1800.0, 0.3],
        &[350.0, 290.0, 1000.0, 3000.0, 2500.0, 0.5],
        &[500.0, 310.0, 800.0, 800.0, 1000.0, 0.9],
    ];
    let temps5: &[&[f64]] = &[
        &[400.0, 340.0, 300.0, 330.0, 50000.0],
        &[350.0, 320.0, 290.0, 310.0, 30000.0],
        &[500.0, 420.0, 310.0, 370.0, 20000.0],
    ];
    let size5: &[&[f64]] = &[
        &[400.0, 300.0, 2000.0, 1500.0, 50000.0],
        &[350.0, 290.0, 1000.0, 3000.0, 30000.0],
        &[500.0, 310.0, 800.0, 800.0, 20000.0],
    ];
    let one_in: &[&[f64]] = &[&[0.3], &[0.6], &[0.8]];
    match name {
        "phase_change_effectiveness" | "phase_change_ntu" | "crossflow_both_mixed_peak" => {
            make_points(one_in, false, false)
        }
        "counterflow_temperatures_at" | "parallel_flow_temperatures_at" => {
            make_points(rate6, false, false)
        }
        "log_mean_temperature_difference" => {
            make_points(&[&[70.0, 40.0], &[50.0, 20.0], &[30.0, 45.0]], false, false)
        }
        "counterflow_lmtd" | "parallel_flow_lmtd" | "p_and_r" => make_points(temps4, false, false),
        "mean_temperature_difference" => make_points(temps4, true, false),
        "ua_from_temperatures" => make_points(temps5, true, false),
        "effectiveness" => make_points(ntu_cr, true, false),
        "ntu" => make_points(eff_cr, true, false),
        "rate" => make_points(rate5, true, false),
        "size_ua" => make_points(size5, true, false),
        "shell_tube_max_p" => make_points(&[&[0.5], &[0.8], &[1.5]], false, true),
        "shell_tube_correction_factor" => make_points(p_r, false, true),
        "correction_factor" => make_points(p_r, true, false),
        "crossflow_both_mixed_correction_factor"
        | "shell_f_correction_factor"
        | "shell_j_correction_factor"
        | "shell_x_correction_factor"
        | "shell_j2_correction_factor"
        | "shell_f_ntu1"
        | "shell_j_ntu1"
        | "shell_x_ntu1"
        | "shell_j2_ntu1" => make_points(p_r, false, false),
        "shell_f_p" | "shell_j_p" | "shell_x_p" | "shell_j2_p" => make_points(ntu1_r, false, false),
        "shell_tube_effectiveness" => make_points(ntu_cr, false, true),

        "shell_tube_ntu"
        | "series_counterflow_effectiveness"
        | "series_counterflow_unit_effectiveness" => make_points(eff_cr, false, true),
        "series_parallel_effectiveness"
        | "series_parallel_unit_effectiveness"
        | "parallel_flow_ntu" => {
            make_points(&[&[0.2, 0.5], &[0.3, 0.8], &[0.4, 0.25]], false, true)
        }
        n if n.ends_with("_ntu") => make_points(eff_cr, false, false),
        _ => make_points(ntu_cr, false, false),
    }
}

const NAMES: &[&str] = &[
    "counterflow_effectiveness",
    "parallel_flow_effectiveness",
    "phase_change_effectiveness",
    "counterflow_ntu",
    "parallel_flow_ntu",
    "phase_change_ntu",
    "counterflow_temperatures_at",
    "parallel_flow_temperatures_at",
    "log_mean_temperature_difference",
    "counterflow_lmtd",
    "parallel_flow_lmtd",
    "p_and_r",
    "mean_temperature_difference",
    "ua_from_temperatures",
    "effectiveness",
    "ntu",
    "rate",
    "size_ua",
    "shell_tube_correction_factor",
    "shell_tube_max_p",
    "correction_factor",
    "crossflow_both_mixed_correction_factor",
    "crossflow_unmixed_ntu",
    "crossflow_cmax_mixed_effectiveness",
    "crossflow_cmin_mixed_effectiveness",
    "crossflow_both_mixed_effectiveness",
    "crossflow_cmax_mixed_ntu",
    "crossflow_cmin_mixed_ntu",
    "crossflow_both_mixed_peak",
    "crossflow_both_mixed_ntu",
    "crossflow_unmixed_effectiveness",
    "crossflow_unmixed_effectiveness_approx",
    "shell_f_p",
    "shell_f_ntu1",
    "shell_f_correction_factor",
    "shell_j_p",
    "shell_j_ntu1",
    "shell_j_correction_factor",
    "shell_x_p",
    "shell_x_ntu1",
    "shell_x_correction_factor",
    "shell_j2_p",
    "shell_j2_ntu1",
    "shell_j2_correction_factor",
    "shell_tube_effectiveness",
    "shell_tube_ntu",
    "series_counterflow_effectiveness",
    "series_counterflow_unit_effectiveness",
    "series_parallel_effectiveness",
    "series_parallel_unit_effectiveness",
];

fn hexes(v: &[u64]) -> String {
    if v.is_empty() {
        return "err".to_string();
    }
    v.iter()
        .map(|b| format!("{b:x}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Public `pub fn` signatures of `src/` (top level), by name.
fn source_signatures() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for dir in ["src", "src/batch"] {
        let mut files: Vec<_> = fs::read_dir(format!("{ROOT}/{dir}"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "rs"))
            .collect();
        files.sort();
        for path in files {
            let text = fs::read_to_string(&path).unwrap();
            let mut lines = text.lines();
            while let Some(line) = lines.next() {
                if !line.starts_with("pub fn ") {
                    continue;
                }
                let mut sig = line.to_string();
                while !sig.contains('{') {
                    sig.push(' ');
                    sig.push_str(lines.next().unwrap().trim());
                }
                let sig = sig.split('{').next().unwrap();
                let sig = sig.split_whitespace().collect::<Vec<_>>().join(" ");
                let sig = sig.replace("( ", "(").replace(", )", ")");
                let name = sig["pub fn ".len()..]
                    .split(['<', '('])
                    .next()
                    .unwrap()
                    .to_string();
                out.insert(name, sig);
            }
        }
    }
    out
}

/// The declarations of `capi/include/ricemath_hx.h`, by function name.
fn header_declarations() -> BTreeMap<String, String> {
    let text = fs::read_to_string(format!("{ROOT}/capi/include/ricemath_hx.h")).unwrap();
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if (line.starts_with("int32_t rm_hx_") || line.starts_with("const char *rm_hx_"))
            && line.ends_with(");")
        {
            let name = line
                .split('(')
                .next()
                .unwrap()
                .rsplit([' ', '*'])
                .next()
                .unwrap();
            out.insert(name.to_string(), line.to_string());
        }
    }
    out
}

fn value_lines<T: Bits>() -> Vec<String> {
    let mut lines = Vec::new();
    for name in NAMES {
        for (code, n, raw) in points(name) {
            let inputs: Vec<T> = raw.iter().map(|v| T::from_f64(*v)).collect();
            let result = call::<T>(name, arrangement(code, n), n, &inputs).unwrap();
            let ins: Vec<u64> = inputs.iter().map(|v| v.bits()).collect();
            lines.push(format!(
                "val\t{}\t{name}\t{code}\t{n}\t{}\t{}",
                T::name(),
                hexes(&ins),
                hexes(&result)
            ));
        }
    }
    lines
}

#[test]
#[ignore = "writes the data to stdout; see the command in the header"]
fn write_plain_api() {
    let mut out = String::from("BEGIN-PLAIN-API\n");
    out.push_str("# Written by the command in the header of tests/plain_api_unchanged.rs.\n");
    for (name, sig) in source_signatures() {
        writeln!(out, "sig\t{name}\t{sig}").unwrap();
    }
    for (name, decl) in header_declarations() {
        writeln!(out, "c\t{name}\t{decl}").unwrap();
    }
    for l in value_lines::<f64>().into_iter().chain(value_lines::<f32>()) {
        writeln!(out, "{l}").unwrap();
    }
    out.push_str("END-PLAIN-API\n");
    print!("{out}");
}

fn check_value<T: Bits>(f: &[&str], failures: &mut Vec<String>) {
    let (name, code, n) = (f[2], f[3], f[4].parse::<u32>().unwrap());
    let parse = |s: &str| -> Vec<u64> {
        if s == "err" {
            Vec::new()
        } else {
            s.split(',')
                .map(|h| u64::from_str_radix(h, 16).unwrap())
                .collect()
        }
    };
    let inputs: Vec<T> = parse(f[5]).into_iter().map(T::from_bits_u64).collect();
    match call::<T>(name, arrangement(code, n), n, &inputs) {
        None => failures.push(format!("{name}: function is missing or changed its inputs")),
        Some(g) if g != parse(f[6]) => failures.push(format!(
            "{name} ({}): result bits changed at inputs {}: pinned {}, got {}",
            f[1],
            f[5],
            f[6],
            hexes(&g)
        )),
        Some(_) => {}
    }
}

#[test]
fn plain_signatures_and_results_are_pinned() {
    // Given the pinned data, when a signature, a declaration or a result bit changes, then fail.
    let data = fs::read_to_string(format!("{ROOT}/tests/data/plain_api.txt")).unwrap();
    let sigs = source_signatures();
    let decls = header_declarations();
    let (mut failures, mut counts) = (Vec::new(), [0usize; 3]);
    for line in data
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "sig" => {
                counts[0] += 1;
                if sigs.get(f[1]).map(String::as_str) != Some(f[2]) {
                    failures.push(format!("{}: signature changed or function missing", f[1]));
                }
            }
            "c" => {
                counts[1] += 1;
                if decls.get(f[1]).map(String::as_str) != Some(f[2]) {
                    failures.push(format!("{}: C declaration changed or missing", f[1]));
                }
            }
            "val" => {
                counts[2] += 1;
                if f[1] == "f64" {
                    check_value::<f64>(&f, &mut failures);
                } else {
                    check_value::<f32>(&f, &mut failures);
                }
            }
            other => failures.push(format!("unknown line kind {other}")),
        }
    }
    assert!(
        failures.is_empty(),
        "plain API changed:\n{}",
        failures.join("\n")
    );
    assert!(
        counts[0] >= 50 && counts[1] >= 70 && counts[2] >= 300,
        "{counts:?}"
    );
}

#[test]
fn every_pinned_scalar_function_is_public() {
    // Given the dispatch table, when a function is not in src/, then fail.
    let sigs = source_signatures();
    for name in NAMES {
        assert!(sigs.contains_key(*name), "{name} is not a public function");
    }
    assert_ne!(batch::batch_kernel(), "");
}

/// Every ricemath library uses one libm version, so two of them can be used together.
#[test]
fn libm_version_is_exact() {
    let text = fs::read_to_string(format!("{ROOT}/Cargo.toml")).unwrap();
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .expect("Cargo.toml names libm");
    assert!(line.contains("\"=0.2.16\""), "libm must be =0.2.16: {line}");
}

// not here: error_kind: C-only helper, tested in capi/tests
// not here: error_kind_name: C-only helper, tested in capi/tests
// not here: version: C-only helper, tested in capi/tests
