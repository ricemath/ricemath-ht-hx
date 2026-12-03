//! WebAssembly module with a plain C ABI over `ricemath-ht-hx`. It has no formula and no import.
//! The host writes the arguments (f64) with `rm_hx_wasm_args`, calls `rm_hx_wasm_call` (or the f32 form,
//! which rounds each float argument to f32) and reads the results (f64). Status 0 is success; any other
//! status is the C code of a core error, or `RM_HX_WASM_BAD_CALL`. An argument that is an integer
//! (arrangement code, shell passes, units) is written as an f64 with an integer value.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_ht_hx::{self as hx, Error, Float};
use ricemath_ht_hx_capi::{Fault as CFault, RmHxErrorDetail, arrangement, fault_of};

/// Status of a call that the module refuses before the core runs.
pub const RM_HX_WASM_BAD_CALL: i32 = 100;
/// The largest argument list, in values.
pub const MAX_VALUES: usize = 16_777_216;

/// Names of the functions; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 37] = [
    c"crossflow_cmax_mixed_effectiveness",
    c"crossflow_cmin_mixed_effectiveness",
    c"crossflow_both_mixed_effectiveness",
    c"crossflow_cmax_mixed_ntu",
    c"crossflow_cmin_mixed_ntu",
    c"crossflow_both_mixed_peak",
    c"crossflow_both_mixed_ntu",
    c"crossflow_unmixed_effectiveness",
    c"crossflow_unmixed_effectiveness_approx",
    c"crossflow_unmixed_ntu",
    c"counterflow_ntu",
    c"parallel_flow_ntu",
    c"phase_change_ntu",
    c"shell_tube_correction_factor",
    c"shell_tube_max_p",
    c"correction_factor",
    c"log_mean_temperature_difference",
    c"counterflow_lmtd",
    c"parallel_flow_lmtd",
    c"p_and_r",
    c"mean_temperature_difference",
    c"ua_from_temperatures",
    c"shell_tube_effectiveness",
    c"shell_tube_ntu",
    c"series_counterflow_effectiveness",
    c"series_counterflow_unit_effectiveness",
    c"series_parallel_effectiveness",
    c"series_parallel_unit_effectiveness",
    c"counterflow_effectiveness",
    c"parallel_flow_effectiveness",
    c"phase_change_effectiveness",
    c"counterflow_temperatures_at",
    c"parallel_flow_temperatures_at",
    c"effectiveness",
    c"rate",
    c"ntu",
    c"size_ua",
];

const EC: &[&str] = &["effectiveness", "cr"];
const NC: &[&str] = &["ntu", "cr"];
const NCP: &[&str] = &["ntu", "cr", "shell_passes"];
const ECP: &[&str] = &["effectiveness", "cr", "shell_passes"];
const UCU: &[&str] = &["unit_effectiveness", "cr", "units"];
const ECU: &[&str] = &["effectiveness", "cr", "units"];
const TEMPS: [&str; 4] = ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"];
const FLOWS: &[&str] = &["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"];
const RATE: &[&str] = &[
    "arrangement",
    "shell_passes",
    "t_hot_in",
    "t_cold_in",
    "c_hot",
    "c_cold",
    "ua",
];
const SIZE: &[&str] = &[
    "arrangement",
    "shell_passes",
    "t_hot_in",
    "t_cold_in",
    "c_hot",
    "c_cold",
    "duty",
];
const MEAN: &[&str] = &[
    "arrangement",
    "shell_passes",
    "t_hot_in",
    "t_hot_out",
    "t_cold_in",
    "t_cold_out",
];
const UA: &[&str] = &[
    "arrangement",
    "shell_passes",
    "t_hot_in",
    "t_hot_out",
    "t_cold_in",
    "t_cold_out",
    "duty",
];
const ARR_NC: &[&str] = &["arrangement", "shell_passes", "ntu", "cr"];
const ARR_EC: &[&str] = &["arrangement", "shell_passes", "effectiveness", "cr"];
const ARR_PR: &[&str] = &["arrangement", "shell_passes", "p", "r"];

/// The argument names of each function, in call order; the length is the argument count.
const ARG_NAMES: [&[&str]; 37] = [
    NC,
    NC,
    NC,
    EC,
    EC,
    &["cr"],
    EC,
    NC,
    NC,
    EC,
    EC,
    EC,
    &["effectiveness"],
    &["p", "r", "shell_passes"],
    &["r", "shell_passes"],
    ARR_PR,
    &["dt_a", "dt_b"],
    &TEMPS,
    &TEMPS,
    &TEMPS,
    MEAN,
    UA,
    NCP,
    ECP,
    UCU,
    ECU,
    UCU,
    ECU,
    NC,
    NC,
    &["ntu"],
    FLOWS,
    FLOWS,
    ARR_NC,
    RATE,
    ARR_EC,
    SIZE,
];

/// A refused or failed call.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong before the core runs (count, number or value of an integer argument).
    BadCall(&'static str),
    /// The core returned an error.
    Core(CFault),
}

struct Cursor<'a> {
    values: &'a [f64],
    next: usize,
}

impl Cursor<'_> {
    fn float<T: Float>(&mut self) -> T {
        let v = self.values.get(self.next).copied().unwrap_or(0.0);
        self.next += 1;
        T::from_f64(v)
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value is checked to be an exact u32"
    )]
    fn uint(&mut self) -> Result<u32, Fault> {
        let v = self.values.get(self.next).copied().unwrap_or(0.0);
        self.next += 1;
        let u = v as u32;
        if f64::from(u) == v {
            Ok(u)
        } else {
            Err(Fault::BadCall(
                "an integer argument is not a whole number in range",
            ))
        }
    }
    /// Reads the arrangement code and the shell passes. The core checks the code.
    fn arrangement(&mut self) -> Result<Result<hx::Arrangement, Error>, Fault> {
        let code = self.uint()?;
        let passes = self.uint()?;
        Ok(arrangement(i32::try_from(code).unwrap_or(-1), passes))
    }
}

fn one<T: Float>(r: Result<T, Error>, out: &mut Vec<f64>) -> Result<(), Error> {
    out.push(r?.to_f64());
    Ok(())
}

fn pair<T: Float>(r: Result<[T; 2], Error>, out: &mut Vec<f64>) -> Result<(), Error> {
    out.extend(r?.map(T::to_f64));
    Ok(())
}

/// Calls the functions 0 to 12 (crossflow and the inverse flows).
fn call_a<T: Float>(function: u32, c: &mut Cursor<'_>, out: &mut Vec<f64>) -> Result<(), Error> {
    match function {
        0 => one::<T>(
            hx::crossflow_cmax_mixed_effectiveness(c.float(), c.float()),
            out,
        ),
        1 => one::<T>(
            hx::crossflow_cmin_mixed_effectiveness(c.float(), c.float()),
            out,
        ),
        2 => one::<T>(
            hx::crossflow_both_mixed_effectiveness(c.float(), c.float()),
            out,
        ),
        3 => one::<T>(hx::crossflow_cmax_mixed_ntu(c.float(), c.float()), out),
        4 => one::<T>(hx::crossflow_cmin_mixed_ntu(c.float(), c.float()), out),
        5 => pair::<T>(
            hx::crossflow_mixed::crossflow_both_mixed_peak(c.float()),
            out,
        ),
        6 => one::<T>(
            hx::crossflow_mixed::crossflow_both_mixed_ntu(c.float(), c.float()),
            out,
        ),
        7 => one::<T>(
            hx::crossflow_unmixed_effectiveness(c.float(), c.float()),
            out,
        ),
        8 => one::<T>(
            hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx(c.float(), c.float()),
            out,
        ),
        9 => one::<T>(hx::crossflow_unmixed_ntu(c.float(), c.float()), out),
        10 => one::<T>(hx::counterflow_ntu(c.float(), c.float()), out),
        11 => one::<T>(hx::parallel_flow_ntu(c.float(), c.float()), out),
        _ => one::<T>(hx::phase_change_ntu(c.float()), out),
    }
}

/// Calls the functions 13 to 21 (correction and LMTD).
fn call_b<T: Float>(
    function: u32,
    c: &mut Cursor<'_>,
    out: &mut Vec<f64>,
) -> Result<Result<(), Error>, Fault> {
    Ok(match function {
        13 => {
            let (p, r) = (c.float(), c.float());
            one::<T>(hx::shell_tube_correction_factor(p, r, c.uint()?), out)
        }
        14 => {
            let r = c.float();
            one::<T>(hx::shell_tube_max_p(r, c.uint()?), out)
        }
        15 => match c.arrangement()? {
            Ok(a) => one::<T>(
                hx::correction::correction_factor(a, c.float(), c.float()),
                out,
            ),
            Err(e) => Err(e),
        },
        16 => one::<T>(
            hx::log_mean_temperature_difference(c.float(), c.float()),
            out,
        ),
        17 => one::<T>(
            hx::counterflow_lmtd(c.float(), c.float(), c.float(), c.float()),
            out,
        ),
        18 => one::<T>(
            hx::parallel_flow_lmtd(c.float(), c.float(), c.float(), c.float()),
            out,
        ),
        19 => pair::<T>(
            hx::lmtd::p_and_r(c.float(), c.float(), c.float(), c.float()),
            out,
        ),
        20 => match c.arrangement()? {
            Ok(a) => one::<T>(
                hx::lmtd::mean_temperature_difference(
                    a,
                    c.float(),
                    c.float(),
                    c.float(),
                    c.float(),
                ),
                out,
            ),
            Err(e) => Err(e),
        },
        _ => match c.arrangement()? {
            Ok(a) => one::<T>(
                hx::lmtd::ua_from_temperatures(
                    a,
                    c.float(),
                    c.float(),
                    c.float(),
                    c.float(),
                    c.float(),
                ),
                out,
            ),
            Err(e) => Err(e),
        },
    })
}

/// Calls the functions 22 to 32 (shell and tube, series units, flow).
fn call_c<T: Float>(
    function: u32,
    c: &mut Cursor<'_>,
    out: &mut Vec<f64>,
) -> Result<Result<(), Error>, Fault> {
    Ok(match function {
        22 | 23 => {
            let (x, cr) = (c.float(), c.float());
            let n = c.uint()?;
            let f = if function == 22 {
                hx::shell_tube_effectiveness::<T>
            } else {
                hx::shell_tube_ntu::<T>
            };
            one::<T>(f(x, cr, n), out)
        }
        24..=27 => {
            let (x, cr) = (c.float(), c.float());
            let n = c.uint()?;
            let f = match function {
                24 => hx::shell_tube::series_counterflow_effectiveness::<T>,
                25 => hx::shell_tube::series_counterflow_unit_effectiveness::<T>,
                26 => hx::shell_tube::series_parallel_effectiveness::<T>,
                _ => hx::shell_tube::series_parallel_unit_effectiveness::<T>,
            };
            one::<T>(f(x, cr, n), out)
        }
        28 => one::<T>(hx::counterflow_effectiveness(c.float(), c.float()), out),
        29 => one::<T>(hx::parallel_flow_effectiveness(c.float(), c.float()), out),
        30 => one::<T>(hx::phase_change_effectiveness(c.float()), out),
        31 => pair::<T>(
            hx::flow::counterflow_temperatures_at(
                c.float(),
                c.float(),
                c.float(),
                c.float(),
                c.float(),
                c.float(),
            ),
            out,
        ),
        _ => pair::<T>(
            hx::flow::parallel_flow_temperatures_at(
                c.float(),
                c.float(),
                c.float(),
                c.float(),
                c.float(),
                c.float(),
            ),
            out,
        ),
    })
}

/// Calls the functions 33 to 36 (rating by arrangement).
fn call_d<T: Float>(
    function: u32,
    c: &mut Cursor<'_>,
    out: &mut Vec<f64>,
) -> Result<Result<(), Error>, Fault> {
    let a = match c.arrangement()? {
        Ok(a) => a,
        Err(e) => return Ok(Err(e)),
    };
    Ok(match function {
        33 => one::<T>(hx::effectiveness(a, c.float(), c.float()), out),
        34 => hx::rate(a, c.float(), c.float(), c.float(), c.float(), c.float()).and_then(
            |r: hx::Rating<T>| {
                out.extend([r.duty, r.t_hot_out, r.t_cold_out].map(T::to_f64));
                Ok(())
            },
        ),
        35 => one::<T>(hx::rating::ntu(a, c.float(), c.float()), out),
        _ => one::<T>(
            hx::rating::size_ua(a, c.float(), c.float(), c.float(), c.float(), c.float()),
            out,
        ),
    })
}

/// Calls one function. `args` is the argument list; the results are appended to `out` (cleared first).
/// There is no formula here: each call goes to the core with the argument order of `ARG_NAMES`.
/// # Errors
/// `BadCall` for an unknown function number, a wrong argument count, a list above `MAX_VALUES` values or an
/// integer argument that is not a whole number; `Core` for an error of the core.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let index = usize::try_from(function).unwrap_or(usize::MAX);
    let Some(names) = ARG_NAMES.get(index) else {
        return Err(Fault::BadCall("unknown function number"));
    };
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many argument values"));
    }
    if args.len() != names.len() {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let mut c = Cursor {
        values: args,
        next: 0,
    };
    let result = match function {
        0..=12 => call_a::<T>(function, &mut c, out),
        13..=21 => call_b::<T>(function, &mut c, out)?,
        22..=32 => call_c::<T>(function, &mut c, out)?,
        _ => call_d::<T>(function, &mut c, out)?,
    };
    result.map_err(|e| {
        out.clear();
        Fault::Core(fault_of(&e, names))
    })
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmHxErrorDetail,
}

fn blank() -> RmHxErrorDetail {
    let mut d = fault_of(&Error::NoValue { reason: "" }, &[]).detail();
    d.code = 0;
    d
}

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: blank() });
}

fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let (code, detail) = match call::<T>(function, &s.args, &mut s.result) {
            Ok(()) => (0, blank()),
            Err(Fault::BadCall(reason)) => {
                let mut d = fault_of(&Error::NoValue { reason }, &[]).detail();
                d.code = RM_HX_WASM_BAD_CALL;
                (RM_HX_WASM_BAD_CALL, d)
            }
            Err(Fault::Core(f)) => (f.detail().code, f.detail()),
        };
        s.detail = detail;
        code
    })
}

/// Sets the argument list to `count` zeros and returns its address (0 above `MAX_VALUES`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        if n > MAX_VALUES {
            return 0;
        }
        s.args.clear();
        s.args.resize(n, 0.0);
        address(s.args.as_ptr())
    })
}

/// Calls function number `function` in f64 and returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Calls function number `function` with each float argument rounded to f32; the status is as for f64.
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

/// Returns the address of the result list (f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|s| address(s.result.as_ptr()))
}

/// Returns the number of result values.
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_result_len() -> u32 {
    STATE.with_borrow(|s| u32::try_from(s.result.len()).unwrap_or(0))
}

/// Returns the address of the error detail record of the last call (`RmHxErrorDetail` of the C library).
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|s| address(&raw const s.detail))
}

/// Returns the number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Returns the address of the nul-terminated name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_function_name(function: u32) -> u32 {
    let index = usize::try_from(function).unwrap_or(usize::MAX);
    FUNCTION_NAMES.get(index).map_or(0, |n| address(n.as_ptr()))
}

/// Returns the address of the nul-terminated name of a status (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_status_name(status: i32) -> u32 {
    if status == RM_HX_WASM_BAD_CALL {
        return address(c"bad_call".as_ptr());
    }
    address(ricemath_ht_hx_capi::rm_hx_error_kind_name(status))
}

/// Returns the address of the nul-terminated version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_wasm_version() -> u32 {
    address(ricemath_ht_hx_capi::rm_hx_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits<T: Float>(function: u32, args: &[f64]) -> Result<Vec<u64>, Fault> {
        let mut out = Vec::new();
        call::<T>(function, args, &mut out)?;
        Ok(out.iter().map(|v| v.to_bits()).collect())
    }

    fn want<T: Float>(values: &[Result<T, Error>]) -> Vec<u64> {
        values
            .iter()
            .map(|v| v.as_ref().map(|x| x.to_f64().to_bits()).unwrap_or(0))
            .collect()
    }

    macro_rules! same {
        ($t:ty, $f:expr, $n:expr, $core:expr, $args:expr) => {{
            let args: &[f64] = &$args;
            let core: Result<$t, Error> = $core;
            assert_eq!(
                bits::<$t>($f, args).ok(),
                Some(want::<$t>(&[core])),
                "function {} ({})",
                $f,
                $n
            );
        }};
    }

    macro_rules! all_functions {
        ($t:ty) => {{
            let a = hx::Arrangement::ShellTube { shell_passes: 2 };
            let x = <$t>::from_f64;
            same!(
                $t,
                0,
                "cmax",
                hx::crossflow_cmax_mixed_effectiveness(x(2.0), x(0.5)),
                [2.0, 0.5]
            );
            same!(
                $t,
                1,
                "cmin",
                hx::crossflow_cmin_mixed_effectiveness(x(2.0), x(0.5)),
                [2.0, 0.5]
            );
            same!(
                $t,
                2,
                "both",
                hx::crossflow_both_mixed_effectiveness(x(2.0), x(0.5)),
                [2.0, 0.5]
            );
            same!(
                $t,
                3,
                "cmax ntu",
                hx::crossflow_cmax_mixed_ntu(x(0.5), x(0.5)),
                [0.5, 0.5]
            );
            same!(
                $t,
                4,
                "cmin ntu",
                hx::crossflow_cmin_mixed_ntu(x(0.5), x(0.5)),
                [0.5, 0.5]
            );
            let peak = hx::crossflow_mixed::crossflow_both_mixed_peak::<$t>(x(0.5)).unwrap();
            assert_eq!(
                bits::<$t>(5, &[0.5]).ok(),
                Some(vec![peak[0].to_f64().to_bits(), peak[1].to_f64().to_bits()])
            );
            same!(
                $t,
                6,
                "both ntu",
                hx::crossflow_mixed::crossflow_both_mixed_ntu(x(0.3), x(0.5)),
                [0.3, 0.5]
            );
            same!(
                $t,
                7,
                "unmixed",
                hx::crossflow_unmixed_effectiveness(x(2.0), x(0.5)),
                [2.0, 0.5]
            );
            same!(
                $t,
                8,
                "approx",
                hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx(x(2.0), x(0.5)),
                [2.0, 0.5]
            );
            same!(
                $t,
                9,
                "unmixed ntu",
                hx::crossflow_unmixed_ntu(x(0.5), x(0.5)),
                [0.5, 0.5]
            );
            same!(
                $t,
                10,
                "counter ntu",
                hx::counterflow_ntu(x(0.5), x(0.5)),
                [0.5, 0.5]
            );
            same!(
                $t,
                11,
                "parallel ntu",
                hx::parallel_flow_ntu(x(0.5), x(0.5)),
                [0.5, 0.5]
            );
            same!($t, 12, "phase ntu", hx::phase_change_ntu(x(0.5)), [0.5]);
            same!(
                $t,
                13,
                "st factor",
                hx::shell_tube_correction_factor(x(0.3), x(1.5), 2),
                [0.3, 1.5, 2.0]
            );
            same!(
                $t,
                14,
                "st max p",
                hx::shell_tube_max_p(x(1.5), 2),
                [1.5, 2.0]
            );
            same!(
                $t,
                15,
                "factor",
                hx::correction::correction_factor(a, x(0.3), x(1.5)),
                [2.0, 2.0, 0.3, 1.5]
            );
            same!(
                $t,
                16,
                "lmtd",
                hx::log_mean_temperature_difference(x(60.0), x(20.0)),
                [60.0, 20.0]
            );
            same!(
                $t,
                17,
                "counter lmtd",
                hx::counterflow_lmtd(x(100.0), x(80.0), x(20.0), x(40.0)),
                [100.0, 80.0, 20.0, 40.0]
            );
            same!(
                $t,
                18,
                "parallel lmtd",
                hx::parallel_flow_lmtd(x(100.0), x(80.0), x(20.0), x(40.0)),
                [100.0, 80.0, 20.0, 40.0]
            );
            let pr = hx::lmtd::p_and_r::<$t>(x(20.0), x(40.0), x(100.0), x(80.0)).unwrap();
            assert_eq!(
                bits::<$t>(19, &[20.0, 40.0, 100.0, 80.0]).ok(),
                Some(vec![pr[0].to_f64().to_bits(), pr[1].to_f64().to_bits()])
            );
            same!(
                $t,
                20,
                "mean",
                hx::lmtd::mean_temperature_difference(a, x(100.0), x(80.0), x(20.0), x(40.0)),
                [2.0, 2.0, 100.0, 80.0, 20.0, 40.0]
            );
            same!(
                $t,
                21,
                "ua",
                hx::lmtd::ua_from_temperatures(a, x(100.0), x(80.0), x(20.0), x(40.0), x(50.0)),
                [2.0, 2.0, 100.0, 80.0, 20.0, 40.0, 50.0]
            );
            same!(
                $t,
                22,
                "st eff",
                hx::shell_tube_effectiveness(x(2.0), x(0.5), 2),
                [2.0, 0.5, 2.0]
            );
            same!(
                $t,
                23,
                "st ntu",
                hx::shell_tube_ntu(x(0.5), x(0.5), 2),
                [0.5, 0.5, 2.0]
            );
            same!(
                $t,
                24,
                "sc eff",
                hx::shell_tube::series_counterflow_effectiveness(x(0.5), x(0.5), 3),
                [0.5, 0.5, 3.0]
            );
            same!(
                $t,
                25,
                "sc unit",
                hx::shell_tube::series_counterflow_unit_effectiveness(x(0.5), x(0.5), 3),
                [0.5, 0.5, 3.0]
            );
            same!(
                $t,
                26,
                "sp eff",
                hx::shell_tube::series_parallel_effectiveness(x(0.5), x(0.5), 3),
                [0.5, 0.5, 3.0]
            );
            same!(
                $t,
                27,
                "sp unit",
                hx::shell_tube::series_parallel_unit_effectiveness(x(0.5), x(0.5), 3),
                [0.5, 0.5, 3.0]
            );
            same!(
                $t,
                28,
                "counter eff",
                hx::counterflow_effectiveness(x(2.0), x(0.5)),
                [2.0, 0.5]
            );
            same!(
                $t,
                29,
                "parallel eff",
                hx::parallel_flow_effectiveness(x(2.0), x(0.5)),
                [2.0, 0.5]
            );
            same!(
                $t,
                30,
                "phase eff",
                hx::phase_change_effectiveness(x(2.0)),
                [2.0]
            );
            let t = hx::flow::counterflow_temperatures_at::<$t>(
                x(100.0),
                x(20.0),
                x(2.0),
                x(3.0),
                x(4.0),
                x(0.5),
            )
            .unwrap();
            assert_eq!(
                bits::<$t>(31, &[100.0, 20.0, 2.0, 3.0, 4.0, 0.5]).ok(),
                Some(vec![t[0].to_f64().to_bits(), t[1].to_f64().to_bits()])
            );
            let t = hx::flow::parallel_flow_temperatures_at::<$t>(
                x(100.0),
                x(20.0),
                x(2.0),
                x(3.0),
                x(4.0),
                x(0.5),
            )
            .unwrap();
            assert_eq!(
                bits::<$t>(32, &[100.0, 20.0, 2.0, 3.0, 4.0, 0.5]).ok(),
                Some(vec![t[0].to_f64().to_bits(), t[1].to_f64().to_bits()])
            );
            same!(
                $t,
                33,
                "effectiveness",
                hx::effectiveness(a, x(2.0), x(0.5)),
                [2.0, 2.0, 2.0, 0.5]
            );
            let r: hx::Rating<$t> = hx::rate(a, x(100.0), x(20.0), x(2.0), x(3.0), x(4.0)).unwrap();
            assert_eq!(
                bits::<$t>(34, &[2.0, 2.0, 100.0, 20.0, 2.0, 3.0, 4.0]).ok(),
                Some(vec![
                    r.duty.to_f64().to_bits(),
                    r.t_hot_out.to_f64().to_bits(),
                    r.t_cold_out.to_f64().to_bits()
                ])
            );
            same!(
                $t,
                35,
                "ntu",
                hx::rating::ntu(a, x(0.5), x(0.5)),
                [2.0, 2.0, 0.5, 0.5]
            );
            same!(
                $t,
                36,
                "size",
                hx::rating::size_ua(a, x(100.0), x(20.0), x(2.0), x(3.0), x(4.0)),
                [2.0, 2.0, 100.0, 20.0, 2.0, 3.0, 4.0]
            );
        }};
    }

    #[test]
    fn every_function_gives_the_core_bits_f64() {
        all_functions!(f64);
    }

    #[test]
    fn every_function_gives_the_core_bits_f32() {
        all_functions!(f32);
    }

    #[test]
    fn core_error_gives_the_c_code_and_field() {
        // One core error per module group: the argument position is 1-based and shifted by 256.
        for (function, args, code, field) in [
            (28_u32, vec![-1.0, 0.5], 257, "ntu"),
            (7, vec![1.0, 2.0], 513, "cr"),
            (16, vec![f64::NAN, 1.0], 257, "dt_a"),
            (22, vec![1.0, 0.5, 0.0], 769, "shell_passes"),
            (33, vec![9.0, 1.0, 1.0, 0.5], 257, "arrangement"),
        ] {
            let mut out = vec![1.0];
            let Err(Fault::Core(f)) = call::<f64>(function, &args, &mut out) else {
                panic!("function {function} did not fail");
            };
            let d = f.detail();
            assert_eq!(d.code, code, "function {function}");
            assert!(out.is_empty());
            let text: Vec<u8> = d
                .field
                .iter()
                .take_while(|c| **c != 0)
                .map(|c| c.to_ne_bytes()[0])
                .collect();
            assert_eq!(String::from_utf8(text).unwrap(), field);
        }
    }

    #[test]
    fn wrong_count_or_number_gives_bad_call_and_no_result() {
        for (function, count) in [(28_u32, 1_u32), (28, 3), (0, 0), (37, 2), (u32::MAX, 2)] {
            rm_hx_wasm_args(count);
            STATE.with_borrow_mut(|s| s.result.push(1.0));
            assert_eq!(rm_hx_wasm_call(function), RM_HX_WASM_BAD_CALL);
            assert_eq!(rm_hx_wasm_call_f32(function), RM_HX_WASM_BAD_CALL);
            assert_eq!(rm_hx_wasm_result_len(), 0);
            assert_eq!(STATE.with_borrow(|s| s.detail.code), RM_HX_WASM_BAD_CALL);
        }
        let mut out = Vec::new();
        let too_many = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(
            call::<f64>(28, &too_many, &mut out),
            Err(Fault::BadCall(_))
        ));
        assert!(matches!(
            bits::<f64>(13, &[0.3, 1.5, 1.5]),
            Err(Fault::BadCall(_))
        ));
    }

    #[test]
    fn exports_run_a_call_and_report_status() {
        rm_hx_wasm_args(2);
        STATE.with_borrow_mut(|s| s.args.copy_from_slice(&[2.0, 0.5]));
        assert_eq!(rm_hx_wasm_call(28), 0);
        assert_eq!(rm_hx_wasm_result_len(), 1);
        let expected = hx::counterflow_effectiveness::<f64>(2.0, 0.5).unwrap();
        assert_eq!(
            STATE.with_borrow(|s| s.result[0].to_bits()),
            expected.to_bits()
        );
        assert_eq!(STATE.with_borrow(|s| s.detail.code), 0);
        STATE.with_borrow_mut(|s| s.args[0] = -1.0);
        assert_eq!(rm_hx_wasm_call(28), 257);
        assert_eq!(rm_hx_wasm_result_len(), 0);
    }

    #[test]
    fn function_names_match_the_table() {
        assert_eq!(rm_hx_wasm_function_count(), 37);
        assert_eq!(FUNCTION_NAMES.len(), ARG_NAMES.len());
        assert_eq!(
            FUNCTION_NAMES[28].to_str().unwrap(),
            "counterflow_effectiveness"
        );
        assert_eq!(rm_hx_wasm_function_name(37), 0);
    }
}
