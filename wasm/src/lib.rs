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
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 37] = [
    c"crossflow_cmax_mixed_effectiveness", c"crossflow_cmin_mixed_effectiveness", c"crossflow_both_mixed_effectiveness",
    c"crossflow_cmax_mixed_ntu", c"crossflow_cmin_mixed_ntu", c"crossflow_both_mixed_peak", c"crossflow_both_mixed_ntu",
    c"crossflow_unmixed_effectiveness", c"crossflow_unmixed_effectiveness_approx", c"crossflow_unmixed_ntu",
    c"counterflow_ntu", c"parallel_flow_ntu", c"phase_change_ntu", c"shell_tube_correction_factor", c"shell_tube_max_p",
    c"correction_factor", c"log_mean_temperature_difference", c"counterflow_lmtd", c"parallel_flow_lmtd", c"p_and_r",
    c"mean_temperature_difference", c"ua_from_temperatures", c"shell_tube_effectiveness", c"shell_tube_ntu",
    c"series_counterflow_effectiveness", c"series_counterflow_unit_effectiveness", c"series_parallel_effectiveness",
    c"series_parallel_unit_effectiveness", c"counterflow_effectiveness", c"parallel_flow_effectiveness",
    c"phase_change_effectiveness", c"counterflow_temperatures_at", c"parallel_flow_temperatures_at", c"effectiveness",
    c"rate", c"ntu", c"size_ua",
];

#[rustfmt::skip]
mod names {
    pub(super) const EC: &[&str] = &["effectiveness", "cr"];
    pub(super) const NC: &[&str] = &["ntu", "cr"];
    pub(super) const NCP: &[&str] = &["ntu", "cr", "shell_passes"];
    pub(super) const ECP: &[&str] = &["effectiveness", "cr", "shell_passes"];
    pub(super) const UCU: &[&str] = &["unit_effectiveness", "cr", "units"];
    pub(super) const ECU: &[&str] = &["effectiveness", "cr", "units"];
    pub(super) const T4: &[&str] = &["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"];
    pub(super) const FLOWS: &[&str] = &["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"];
    pub(super) const RATE: &[&str] = &["arrangement", "shell_passes", "t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua"];
    pub(super) const SIZE: &[&str] = &["arrangement", "shell_passes", "t_hot_in", "t_cold_in", "c_hot", "c_cold", "duty"];
    pub(super) const MEAN: &[&str] = &["arrangement", "shell_passes", "t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"];
    pub(super) const UA: &[&str] = &["arrangement", "shell_passes", "t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out", "duty"];
    pub(super) const A_NC: &[&str] = &["arrangement", "shell_passes", "ntu", "cr"];
    pub(super) const A_EC: &[&str] = &["arrangement", "shell_passes", "effectiveness", "cr"];
    pub(super) const A_PR: &[&str] = &["arrangement", "shell_passes", "p", "r"];
}
use names::{A_EC, A_NC, A_PR, EC, ECP, ECU, FLOWS, MEAN, NC, NCP, RATE, SIZE, T4, UA, UCU};

/// The argument names of each function, in call order; the length is the argument count.
#[rustfmt::skip]
const ARG_NAMES: [&[&str]; 37] = [
    NC, NC, NC, EC, EC, &["cr"], EC, NC, NC, EC, EC, EC, &["effectiveness"], &["p", "r", "shell_passes"],
    &["r", "shell_passes"], A_PR, &["dt_a", "dt_b"], T4, T4, T4, MEAN, UA, NCP, ECP, UCU, ECU, UCU, ECU, NC, NC,
    &["ntu"], FLOWS, FLOWS, A_NC, RATE, A_EC, SIZE,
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
        if f64::from(u).to_bits() == v.to_bits() {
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
#[rustfmt::skip]
fn call_a<T: Float>(function: u32, c: &mut Cursor<'_>, out: &mut Vec<f64>) -> Result<(), Error> {
    match function {
        0 => one::<T>(hx::crossflow_cmax_mixed_effectiveness(c.float(), c.float()), out),
        1 => one::<T>(hx::crossflow_cmin_mixed_effectiveness(c.float(), c.float()), out),
        2 => one::<T>(hx::crossflow_both_mixed_effectiveness(c.float(), c.float()), out),
        3 => one::<T>(hx::crossflow_cmax_mixed_ntu(c.float(), c.float()), out),
        4 => one::<T>(hx::crossflow_cmin_mixed_ntu(c.float(), c.float()), out),
        5 => pair::<T>(hx::crossflow_mixed::crossflow_both_mixed_peak(c.float()), out),
        6 => one::<T>(hx::crossflow_mixed::crossflow_both_mixed_ntu(c.float(), c.float()), out),
        7 => one::<T>(hx::crossflow_unmixed_effectiveness(c.float(), c.float()), out),
        8 => one::<T>(hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx(c.float(), c.float()), out),
        9 => one::<T>(hx::crossflow_unmixed_ntu(c.float(), c.float()), out),
        10 => one::<T>(hx::counterflow_ntu(c.float(), c.float()), out),
        11 => one::<T>(hx::parallel_flow_ntu(c.float(), c.float()), out),
        _ => one::<T>(hx::phase_change_ntu(c.float()), out),
    }
}

/// Calls the functions 13 to 21 (correction and LMTD).
#[rustfmt::skip]
fn call_b<T: Float>(function: u32, c: &mut Cursor<'_>, out: &mut Vec<f64>) -> Result<Result<(), Error>, Fault> {
    if function == 13 || function == 14 {
        let p: T = c.float();
        let r: T = if function == 13 { c.float() } else { p };
        let passes = c.uint()?;
        return Ok(one::<T>(if function == 13 { hx::shell_tube_correction_factor(p, r, passes) } else { hx::shell_tube_max_p(r, passes) }, out));
    }
    if function >= 15 && function != 16 && function != 17 && function != 18 && function != 19 {
        let a = match c.arrangement()? { Ok(a) => a, Err(e) => return Ok(Err(e)) };
        return Ok(match function {
            15 => one::<T>(hx::correction::correction_factor(a, c.float(), c.float()), out),
            20 => one::<T>(hx::lmtd::mean_temperature_difference(a, c.float(), c.float(), c.float(), c.float()), out),
            _ => one::<T>(hx::lmtd::ua_from_temperatures(a, c.float(), c.float(), c.float(), c.float(), c.float()), out),
        });
    }
    Ok(match function {
        16 => one::<T>(hx::log_mean_temperature_difference(c.float(), c.float()), out),
        17 => one::<T>(hx::counterflow_lmtd(c.float(), c.float(), c.float(), c.float()), out),
        18 => one::<T>(hx::parallel_flow_lmtd(c.float(), c.float(), c.float(), c.float()), out),
        _ => pair::<T>(hx::lmtd::p_and_r(c.float(), c.float(), c.float(), c.float()), out),
    })
}

/// Calls the functions 22 to 32 (shell and tube, series units, flow).
#[rustfmt::skip]
fn call_c<T: Float>(function: u32, c: &mut Cursor<'_>, out: &mut Vec<f64>) -> Result<Result<(), Error>, Fault> {
    if (22..=27).contains(&function) {
        let (x, cr): (T, T) = (c.float(), c.float());
        let n = c.uint()?;
        let f = match function {
            22 => hx::shell_tube_effectiveness::<T>,
            23 => hx::shell_tube_ntu::<T>,
            24 => hx::shell_tube::series_counterflow_effectiveness::<T>,
            25 => hx::shell_tube::series_counterflow_unit_effectiveness::<T>,
            26 => hx::shell_tube::series_parallel_effectiveness::<T>,
            _ => hx::shell_tube::series_parallel_unit_effectiveness::<T>,
        };
        return Ok(one::<T>(f(x, cr, n), out));
    }
    Ok(match function {
        28 => one::<T>(hx::counterflow_effectiveness(c.float(), c.float()), out),
        29 => one::<T>(hx::parallel_flow_effectiveness(c.float(), c.float()), out),
        30 => one::<T>(hx::phase_change_effectiveness(c.float()), out),
        31 => pair::<T>(hx::flow::counterflow_temperatures_at(c.float(), c.float(), c.float(), c.float(), c.float(), c.float()), out),
        _ => pair::<T>(hx::flow::parallel_flow_temperatures_at(c.float(), c.float(), c.float(), c.float(), c.float(), c.float()), out),
    })
}

/// Calls the functions 33 to 36 (rating by arrangement).
#[rustfmt::skip]
fn call_d<T: Float>(function: u32, c: &mut Cursor<'_>, out: &mut Vec<f64>) -> Result<Result<(), Error>, Fault> {
    let a = match c.arrangement()? { Ok(a) => a, Err(e) => return Ok(Err(e)) };
    Ok(match function {
        33 => one::<T>(hx::effectiveness(a, c.float(), c.float()), out),
        34 => hx::rate(a, c.float(), c.float(), c.float(), c.float(), c.float()).map(|r: hx::Rating<T>| out.extend([r.duty, r.t_hot_out, r.t_cold_out].map(T::to_f64))),
        35 => one::<T>(hx::rating::ntu(a, c.float(), c.float()), out),
        _ => one::<T>(hx::rating::size_ua(a, c.float(), c.float(), c.float(), c.float(), c.float()), out),
    })
}

/// Calls one function. `args` is the argument list; the results go to `out` (cleared first).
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
#[rustfmt::skip]
mod tests {
    use super::*;

    /// The call gives exactly the core bits (`want` is the core result called directly).
    fn chk<T: Float, const N: usize>(function: u32, args: &[f64], want: Result<[T; N], Error>) {
        let mut out = Vec::new();
        call::<T>(function, args, &mut out).unwrap();
        let want: Vec<u64> = want.unwrap().iter().map(|v| v.to_f64().to_bits()).collect();
        assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want, "function {function}");
    }

    fn one_of<T: Float>(r: Result<T, Error>) -> Result<[T; 1], Error> {
        r.map(|v| [v])
    }

    fn part_a<T: Float>() {
        let x = T::from_f64;
        let nc = [2.0, 0.5];
        chk::<T, 1>(0, &nc, one_of(hx::crossflow_cmax_mixed_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(1, &nc, one_of(hx::crossflow_cmin_mixed_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(2, &nc, one_of(hx::crossflow_both_mixed_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(3, &[0.5, 0.5], one_of(hx::crossflow_cmax_mixed_ntu(x(0.5), x(0.5))));
        chk::<T, 1>(4, &[0.5, 0.5], one_of(hx::crossflow_cmin_mixed_ntu(x(0.5), x(0.5))));
        chk::<T, 2>(5, &[0.5], hx::crossflow_mixed::crossflow_both_mixed_peak(x(0.5)));
        chk::<T, 1>(6, &[0.3, 0.5], one_of(hx::crossflow_mixed::crossflow_both_mixed_ntu(x(0.3), x(0.5))));
        chk::<T, 1>(7, &nc, one_of(hx::crossflow_unmixed_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(8, &nc, one_of(hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx(x(2.0), x(0.5))));
        chk::<T, 1>(9, &[0.5, 0.5], one_of(hx::crossflow_unmixed_ntu(x(0.5), x(0.5))));
        chk::<T, 1>(10, &[0.5, 0.5], one_of(hx::counterflow_ntu(x(0.5), x(0.5))));
        chk::<T, 1>(11, &[0.5, 0.5], one_of(hx::parallel_flow_ntu(x(0.5), x(0.5))));
        chk::<T, 1>(12, &[0.5], one_of(hx::phase_change_ntu(x(0.5))));
    }

    fn part_b<T: Float>() {
        let x = T::from_f64;
        let a = hx::Arrangement::ShellTube { shell_passes: 2 };
        let t4 = [100.0, 80.0, 20.0, 40.0];
        chk::<T, 1>(13, &[0.3, 1.5, 2.0], one_of(hx::shell_tube_correction_factor(x(0.3), x(1.5), 2)));
        chk::<T, 1>(14, &[1.5, 2.0], one_of(hx::shell_tube_max_p(x(1.5), 2)));
        chk::<T, 1>(15, &[2.0, 2.0, 0.3, 1.5], one_of(hx::correction::correction_factor(a, x(0.3), x(1.5))));
        chk::<T, 1>(16, &[60.0, 20.0], one_of(hx::log_mean_temperature_difference(x(60.0), x(20.0))));
        chk::<T, 1>(17, &t4, one_of(hx::counterflow_lmtd(x(100.0), x(80.0), x(20.0), x(40.0))));
        chk::<T, 1>(18, &t4, one_of(hx::parallel_flow_lmtd(x(100.0), x(80.0), x(20.0), x(40.0))));
        chk::<T, 2>(19, &[20.0, 40.0, 100.0, 80.0], hx::lmtd::p_and_r(x(20.0), x(40.0), x(100.0), x(80.0)));
        chk::<T, 1>(20, &[2.0, 2.0, 100.0, 80.0, 20.0, 40.0], one_of(hx::lmtd::mean_temperature_difference(a, x(100.0), x(80.0), x(20.0), x(40.0))));
        chk::<T, 1>(21, &[2.0, 2.0, 100.0, 80.0, 20.0, 40.0, 50.0], one_of(hx::lmtd::ua_from_temperatures(a, x(100.0), x(80.0), x(20.0), x(40.0), x(50.0))));
    }

    fn part_c<T: Float>() {
        let x = T::from_f64;
        let a = hx::Arrangement::ShellTube { shell_passes: 2 };
        let flows = [100.0, 20.0, 2.0, 3.0, 4.0, 0.5];
        chk::<T, 1>(22, &[2.0, 0.5, 2.0], one_of(hx::shell_tube_effectiveness(x(2.0), x(0.5), 2)));
        chk::<T, 1>(23, &[0.5, 0.5, 2.0], one_of(hx::shell_tube_ntu(x(0.5), x(0.5), 2)));
        chk::<T, 1>(24, &[0.5, 0.5, 3.0], one_of(hx::shell_tube::series_counterflow_effectiveness(x(0.5), x(0.5), 3)));
        chk::<T, 1>(25, &[0.5, 0.5, 3.0], one_of(hx::shell_tube::series_counterflow_unit_effectiveness(x(0.5), x(0.5), 3)));
        chk::<T, 1>(26, &[0.5, 0.5, 3.0], one_of(hx::shell_tube::series_parallel_effectiveness(x(0.5), x(0.5), 3)));
        chk::<T, 1>(27, &[0.5, 0.5, 3.0], one_of(hx::shell_tube::series_parallel_unit_effectiveness(x(0.5), x(0.5), 3)));
        chk::<T, 1>(28, &[2.0, 0.5], one_of(hx::counterflow_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(29, &[2.0, 0.5], one_of(hx::parallel_flow_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(30, &[2.0], one_of(hx::phase_change_effectiveness(x(2.0))));
        chk::<T, 2>(31, &flows, hx::flow::counterflow_temperatures_at(x(100.0), x(20.0), x(2.0), x(3.0), x(4.0), x(0.5)));
        chk::<T, 2>(32, &flows, hx::flow::parallel_flow_temperatures_at(x(100.0), x(20.0), x(2.0), x(3.0), x(4.0), x(0.5)));
        chk::<T, 1>(33, &[2.0, 2.0, 2.0, 0.5], one_of(hx::effectiveness(a, x(2.0), x(0.5))));
        chk::<T, 3>(34, &[2.0, 2.0, 100.0, 20.0, 2.0, 3.0, 4.0], hx::rate(a, x(100.0), x(20.0), x(2.0), x(3.0), x(4.0)).map(|r: hx::Rating<T>| [r.duty, r.t_hot_out, r.t_cold_out]));
        chk::<T, 1>(35, &[2.0, 2.0, 0.5, 0.5], one_of(hx::rating::ntu(a, x(0.5), x(0.5))));
        chk::<T, 1>(36, &[2.0, 2.0, 100.0, 20.0, 2.0, 3.0, 4.0], one_of(hx::rating::size_ua(a, x(100.0), x(20.0), x(2.0), x(3.0), x(4.0))));
    }

    #[test]
    fn every_function_gives_the_core_bits_f64() {
        part_a::<f64>();
        part_b::<f64>();
        part_c::<f64>();
    }

    #[test]
    fn every_function_gives_the_core_bits_f32() {
        part_a::<f32>();
        part_b::<f32>();
        part_c::<f32>();
    }

    #[test]
    fn core_error_gives_the_c_code_and_field() {
        for (function, args, code, field) in [
            (28_u32, vec![-1.0, 0.5], 257, "ntu"),
            (7, vec![1.0, 2.0], 513, "cr"),
            (16, vec![f64::NAN, 1.0], 257, "dt_a"),
            (22, vec![1.0, 0.5, 0.0], 769, "shell_passes"),
            (33, vec![9.0, 1.0, 1.0, 0.5], 257, "arrangement"),
        ] {
            let mut out = vec![1.0];
            let Err(Fault::Core(f)) = call::<f64>(function, &args, &mut out) else { panic!("function {function} did not fail") };
            let d = f.detail();
            assert_eq!(d.code, code, "function {function}");
            assert_eq!(out.len(), 0);
            let text: Vec<u8> = d.field.iter().take_while(|c| **c != 0).map(|c| c.to_ne_bytes()[0]).collect();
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
        assert!(matches!(call::<f64>(28, &vec![0.0; MAX_VALUES + 1], &mut out), Err(Fault::BadCall(_))));
        assert!(matches!(call::<f64>(13, &[0.3, 1.5, 1.5], &mut out), Err(Fault::BadCall(_))));
    }

    #[test]
    fn exports_run_a_call_and_report_status() {
        rm_hx_wasm_args(2);
        STATE.with_borrow_mut(|s| s.args.copy_from_slice(&[2.0, 0.5]));
        assert_eq!(rm_hx_wasm_call(28), 0);
        assert_eq!(rm_hx_wasm_result_len(), 1);
        let expected = hx::counterflow_effectiveness::<f64>(2.0, 0.5).unwrap();
        assert_eq!(STATE.with_borrow(|s| s.result[0].to_bits()), expected.to_bits());
        assert_eq!(STATE.with_borrow(|s| s.detail.code), 0);
        STATE.with_borrow_mut(|s| s.args[0] = -1.0);
        assert_eq!(rm_hx_wasm_call(28), 257);
        assert_eq!(rm_hx_wasm_result_len(), 0);
    }

    #[test]
    fn function_names_match_the_table() {
        assert_eq!(rm_hx_wasm_function_count(), 37);
        assert_eq!(FUNCTION_NAMES.len(), ARG_NAMES.len());
        assert_eq!(FUNCTION_NAMES[28].to_str().unwrap(), "counterflow_effectiveness");
        assert_eq!(rm_hx_wasm_function_name(37), 0);
    }
}
