//! WebAssembly module with a plain C ABI over `ricemath-ht-hx`. It has no formula and no import.
//! The host writes the arguments (f64) with `rm_hx_wasm_args`, calls `rm_hx_wasm_call` (or the f32 form, which
//! rounds each float argument to f32) and reads the results (f64). Status 0 is success; any other status is the
//! C code of a core error, or `RM_HX_WASM_BAD_CALL`. An integer argument is written as an f64 with an integer value.
mod uncertain_call;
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
pub const FUNCTION_NAMES: [&CStr; 50] = [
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
    c"crossflow_both_mixed_correction_factor",
    c"shell_f_p",
    c"shell_f_ntu1",
    c"shell_f_correction_factor",
    c"shell_j_p",
    c"shell_j_ntu1",
    c"shell_j_correction_factor",
    c"shell_x_p",
    c"shell_x_ntu1",
    c"shell_x_correction_factor",
    c"shell_j2_p",
    c"shell_j2_ntu1",
    c"shell_j2_correction_factor",
];

/// The argument names of each function, in call order, separated by spaces; the count is the argument count.
#[rustfmt::skip]
const ARG_NAMES: [&str; 50] = [
    "ntu cr", "ntu cr", "ntu cr", "effectiveness cr", "effectiveness cr", "cr", "effectiveness cr", "ntu cr", "ntu cr",
    "effectiveness cr", "effectiveness cr", "effectiveness cr", "effectiveness", "p r shell_passes", "r shell_passes",
    "arrangement shell_passes p r", "dt_a dt_b", "t_hot_in t_hot_out t_cold_in t_cold_out",
    "t_hot_in t_hot_out t_cold_in t_cold_out", "t_in t_out t_other_in t_other_out",
    "arrangement shell_passes t_hot_in t_hot_out t_cold_in t_cold_out",
    "arrangement shell_passes t_hot_in t_hot_out t_cold_in t_cold_out duty", "ntu cr shell_passes",
    "effectiveness cr shell_passes", "unit_effectiveness cr units", "effectiveness cr units",
    "unit_effectiveness cr units", "effectiveness cr units", "ntu cr", "ntu cr", "ntu",
    "t_hot_in t_cold_in c_hot c_cold ua z", "t_hot_in t_cold_in c_hot c_cold ua z",
    "arrangement shell_passes ntu cr", "arrangement shell_passes t_hot_in t_cold_in c_hot c_cold ua",
    "arrangement shell_passes effectiveness cr", "arrangement shell_passes t_hot_in t_cold_in c_hot c_cold duty",
    "p r",
    "ntu1 r",
    "p r",
    "p r",
    "ntu1 r",
    "p r",
    "p r",
    "ntu1 r",
    "p r",
    "p r",
    "ntu1 r",
    "p r",
    "p r",
];

/// A refused or failed call: `BadCall` is refused before the core runs, `Core` is an error of the core.
#[derive(Clone, Copy, Debug)]
#[rustfmt::skip]
pub enum Fault { /** Refused before the core runs. */ BadCall(&'static str), /** Error of the core. */ Core(CFault) }

#[rustfmt::skip]
struct Cursor<'a> { values: &'a [f64], next: usize }

impl Cursor<'_> {
    fn take(&mut self) -> f64 {
        self.next += 1;
        self.values.get(self.next - 1).copied().unwrap_or(0.0)
    }
    fn float<T: Float>(&mut self) -> T {
        T::from_f64(self.take())
    }
    fn uint(&mut self) -> Result<u32, Fault> {
        // A whole number in range prints as plain digits; anything else does not parse.
        format!("{}", self.take())
            .parse::<u32>()
            .map_err(|_| Fault::BadCall("an integer argument is not a whole number in range"))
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

/// Calls the core function of a number; the arguments are read in the order of `ARG_NAMES`.
#[rustfmt::skip]
fn dispatch<T: Float>(function: u32, c: &mut Cursor<'_>, out: &mut Vec<f64>) -> Result<Result<(), Error>, Fault> {
    let a = if matches!(function, 15 | 20 | 21 | 33..=36) { c.arrangement()? } else { Ok(hx::Arrangement::Counterflow) };
    let a = match a { Ok(a) => a, Err(e) => return Ok(Err(e)) };
    Ok(match function {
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
        12 => one::<T>(hx::phase_change_ntu(c.float()), out),
        13 => one::<T>(hx::shell_tube_correction_factor(c.float(), c.float(), c.uint()?), out),
        14 => one::<T>(hx::shell_tube_max_p(c.float(), c.uint()?), out),
        15 => one::<T>(hx::correction::correction_factor(a, c.float(), c.float()), out),
        16 => one::<T>(hx::log_mean_temperature_difference(c.float(), c.float()), out),
        17 => one::<T>(hx::counterflow_lmtd(c.float(), c.float(), c.float(), c.float()), out),
        18 => one::<T>(hx::parallel_flow_lmtd(c.float(), c.float(), c.float(), c.float()), out),
        19 => pair::<T>(hx::lmtd::p_and_r(c.float(), c.float(), c.float(), c.float()), out),
        20 => one::<T>(hx::lmtd::mean_temperature_difference(a, c.float(), c.float(), c.float(), c.float()), out),
        21 => one::<T>(hx::lmtd::ua_from_temperatures(a, c.float(), c.float(), c.float(), c.float(), c.float()), out),
        22 => one::<T>(hx::shell_tube_effectiveness(c.float(), c.float(), c.uint()?), out),
        23 => one::<T>(hx::shell_tube_ntu(c.float(), c.float(), c.uint()?), out),
        24 => one::<T>(hx::shell_tube::series_counterflow_effectiveness(c.float(), c.float(), c.uint()?), out),
        25 => one::<T>(hx::shell_tube::series_counterflow_unit_effectiveness(c.float(), c.float(), c.uint()?), out),
        26 => one::<T>(hx::shell_tube::series_parallel_effectiveness(c.float(), c.float(), c.uint()?), out),
        27 => one::<T>(hx::shell_tube::series_parallel_unit_effectiveness(c.float(), c.float(), c.uint()?), out),
        28 => one::<T>(hx::counterflow_effectiveness(c.float(), c.float()), out),
        29 => one::<T>(hx::parallel_flow_effectiveness(c.float(), c.float()), out),
        30 => one::<T>(hx::phase_change_effectiveness(c.float()), out),
        31 => pair::<T>(hx::flow::counterflow_temperatures_at(c.float(), c.float(), c.float(), c.float(), c.float(), c.float()), out),
        32 => pair::<T>(hx::flow::parallel_flow_temperatures_at(c.float(), c.float(), c.float(), c.float(), c.float(), c.float()), out),
        33 => one::<T>(hx::effectiveness(a, c.float(), c.float()), out),
        34 => hx::rate(a, c.float(), c.float(), c.float(), c.float(), c.float()).map(|r: hx::Rating<T>| out.extend([r.duty, r.t_hot_out, r.t_cold_out].map(T::to_f64))),
        35 => one::<T>(hx::rating::ntu(a, c.float(), c.float()), out),
        36 => one::<T>(hx::rating::size_ua(a, c.float(), c.float(), c.float(), c.float(), c.float()), out),
        37 => one::<T>(hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor(c.float(), c.float()), out),
        38 => one::<T>(hx::shell_f_p(c.float(), c.float()), out),
        39 => one::<T>(hx::shell_f_ntu1(c.float(), c.float()), out),
        40 => one::<T>(hx::shell_f_correction_factor(c.float(), c.float()), out),
        41 => one::<T>(hx::shell_j_p(c.float(), c.float()), out),
        42 => one::<T>(hx::shell_j_ntu1(c.float(), c.float()), out),
        43 => one::<T>(hx::shell_j_correction_factor(c.float(), c.float()), out),
        44 => one::<T>(hx::shell_x_p(c.float(), c.float()), out),
        45 => one::<T>(hx::shell_x_ntu1(c.float(), c.float()), out),
        46 => one::<T>(hx::shell_x_correction_factor(c.float(), c.float()), out),
        47 => one::<T>(hx::shell_j2_p(c.float(), c.float()), out),
        48 => one::<T>(hx::shell_j2_ntu1(c.float(), c.float()), out),
        49 => one::<T>(hx::shell_j2_correction_factor(c.float(), c.float()), out),
        _ => Ok(()),
    })
}

/// Calls one function. `args` is the argument list; the results go to `out` (cleared first).
/// There is no formula here: each call goes to the core with the argument order of `ARG_NAMES`.
/// # Errors
/// `BadCall` for an unknown function number, a wrong argument count, a list above `MAX_VALUES` values or an
/// integer argument that is not a whole number; `Core` for an error of the core.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let text = ARG_NAMES
        .get(index(function))
        .ok_or(Fault::BadCall("unknown function number"))?;
    let names: Vec<&str> = text.split_whitespace().collect();
    let bad = args.len() > MAX_VALUES || args.len() != names.len();
    let mut c = Cursor {
        values: args,
        next: 0,
    };
    if bad {
        return Err(Fault::BadCall("wrong argument count"));
    }
    dispatch::<T>(function, &mut c, out)?.map_err(|e| {
        out.clear();
        Fault::Core(fault_of(&e, &names))
    })
}

/// The functions whose ratio form gives an exact ratio (the others give a rounded `f64`).
const EXACT_RATIO: [u32; 1] = [40];
/// The functions that have no ratio form (see `docs/number-forms.tsv`).
const NO_RATIO: [u32; 2] = [20, 21];

/// Whole-number argument names: one `i64` in the ratio list; every other argument is two (`num`, `den`).
fn is_whole(name: &str) -> bool {
    matches!(name, "arrangement" | "shell_passes" | "units")
}

/// Reads one ratio argument as `f64`. An integer that `f64` cannot hold is an error, as in the C library.
fn ratio_real(num: i64, den: i64, name: &'static str, exact: bool) -> Result<hx::Fraction, Error> {
    let invalid = || Error::InvalidInput {
        name,
        reason: "denominator must be nonzero; integers must fit f64 without rounding",
    };
    let value = hx::Fraction::new(num.into(), den.into()).ok_or_else(invalid)?;
    if !exact && value.denom() == 1 {
        let size = value.numer().unsigned_abs();
        if 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
            return Err(invalid());
        }
    }
    Ok(value)
}

/// Calls the ratio form of one function. `args` holds one `i64` for each whole argument and `num`, `den`
/// for each other argument. A rounded result goes to `out`; an exact result goes to `exact` as `num`, `den`.
/// # Errors
/// `BadCall` for an unknown function, a function with no ratio form or a wrong count; `Core` for an error of the core.
pub fn call_ratio(
    function: u32,
    args: &[i64],
    out: &mut Vec<f64>,
    exact: &mut Vec<i64>,
) -> Result<(), Fault> {
    out.clear();
    exact.clear();
    let text = ARG_NAMES
        .get(index(function))
        .ok_or(Fault::BadCall("unknown function number"))?;
    if NO_RATIO.contains(&function) {
        return Err(Fault::BadCall("the function has no ratio form"));
    }
    let names: Vec<&'static str> = text.split_whitespace().collect();
    let width: usize = names.iter().map(|n| if is_whole(n) { 1 } else { 2 }).sum();
    if args.len() != width || args.len() > MAX_VALUES {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let core = |e: Error| Fault::Core(fault_of(&e, &names));
    let is_exact = EXACT_RATIO.contains(&function);
    let mut plain = Vec::new();
    let mut fractions = Vec::new();
    let mut next = args.iter().copied();
    for name in &names {
        if is_whole(name) {
            // A value outside u32 is not a whole-number argument of the module: the plain call refuses it.
            plain.push(
                next.next()
                    .and_then(|v| u32::try_from(v).ok())
                    .map_or(f64::NAN, f64::from),
            );
        } else {
            let (num, den) = (next.next().unwrap_or(0), next.next().unwrap_or(0));
            let value = ratio_real(num, den, name, is_exact).map_err(core)?;
            plain.push(value.to_float::<f64>().unwrap_or(f64::NAN));
            fractions.push(value);
        }
    }
    if let (true, [p, r]) = (is_exact, fractions.as_slice()) {
        let value = hx::shell_f_correction_factor_ratio(*p, *r).map_err(core)?;
        let overflow = || {
            core(Error::NoValue {
                reason: "exact result does not fit a 64-bit ratio",
            })
        };
        exact.push(i64::try_from(value.numer()).map_err(|_| overflow())?);
        exact.push(i64::try_from(value.denom()).map_err(|_| overflow())?);
        return Ok(());
    }
    call::<f64>(function, &plain, out)
}

#[rustfmt::skip]
struct State { args: Vec<f64>, ratio_args: Vec<i64>, result: Vec<f64>, exact: Vec<i64>, detail: RmHxErrorDetail }

fn blank() -> RmHxErrorDetail {
    let mut d = fault_of(&Error::NoValue { reason: "" }, &[]).detail();
    d.code = 0;
    d
}

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), ratio_args: Vec::new(), result: Vec::new(), exact: Vec::new(), detail: blank() });
}

fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn index(n: u32) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let done = call::<T>(function, &s.args, &mut s.result);
        finish(s, done)
    })
}
fn run_ratio(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let done = call_ratio(function, &s.ratio_args, &mut s.result, &mut s.exact);
        finish(s, done)
    })
}
fn finish(s: &mut State, done: Result<(), Fault>) -> i32 {
    {
        let (code, detail) = match done {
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
    }
}

/// The exports, one per line.
#[rustfmt::skip]
mod exports {
    use super::{address, index, run, run_ratio, uncertain_call, FUNCTION_NAMES, MAX_VALUES, RM_HX_WASM_BAD_CALL, STATE};
    /// Sets the argument list to `count` zeros and returns its address (0 above `MAX_VALUES`).
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_args(count: u32) -> u32 { STATE.with_borrow_mut(|s| { if index(count) > MAX_VALUES { return 0; } s.args.clear(); s.args.resize(index(count), 0.0); address(s.args.as_ptr()) }) }
    /// Sets the ratio argument list to `count` zeros and returns its address (0 above `MAX_VALUES`).
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_args_i64(count: u32) -> u32 { STATE.with_borrow_mut(|s| { if index(count) > MAX_VALUES { return 0; } s.ratio_args.clear(); s.ratio_args.resize(index(count), 0); address(s.ratio_args.as_ptr()) }) }
    /// Calls the ratio form of function number `function` and returns the status.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_call_ratio(function: u32) -> i32 { run_ratio(function) }
    /// Returns the address of the exact result (`num`, `den` as i64), or of nothing when the result is not exact.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_exact_ptr() -> u32 { STATE.with_borrow(|s| address(s.exact.as_ptr())) }
    /// Returns the number of i64 values of the exact result (0 or 2).
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_exact_len() -> u32 { STATE.with_borrow(|s| u32::try_from(s.exact.len()).unwrap_or(0)) }
    /// Calls function number `function` in f64 and returns the status.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_call(function: u32) -> i32 { run::<f64>(function) }
    /// Calls the propagation export of function number `function` in f64 and returns the status.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_call_u(function: u32) -> i32 { uncertain_call::run64(function) }
    /// Calls the propagation export of function number `function` in f32 and returns the status.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_call_u_f32(function: u32) -> i32 { uncertain_call::run32(function) }
    /// Calls function number `function` with each float argument rounded to f32; the status is as for f64.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_call_f32(function: u32) -> i32 { run::<f32>(function) }
    /// Returns the address of the result list (f64 values).
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_result_ptr() -> u32 { STATE.with_borrow(|s| address(s.result.as_ptr())) }
    /// Returns the number of result values.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_result_len() -> u32 { STATE.with_borrow(|s| u32::try_from(s.result.len()).unwrap_or(0)) }
    /// Returns the address of the error detail record of the last call (`RmHxErrorDetail` of the C library).
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_error_ptr() -> u32 { STATE.with_borrow(|s| address(&raw const s.detail)) }
    /// Returns the number of functions.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
    /// Returns the address of the nul-terminated name of a function, or 0 for an unknown number.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_function_name(function: u32) -> u32 { FUNCTION_NAMES.get(index(function)).map_or(0, |n| address(n.as_ptr())) }
    /// Returns the address of the nul-terminated name of a status (`bad_call` for 100).
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_status_name(status: i32) -> u32 { if status == RM_HX_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(ricemath_ht_hx_capi::rm_hx_error_kind_name(status)) } }
    /// Returns the address of the nul-terminated version text.
    #[unsafe(no_mangle)] pub extern "C" fn rm_hx_wasm_version() -> u32 { address(ricemath_ht_hx_capi::rm_hx_version()) }
}
pub use exports::*;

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

    fn o<T: Float>(r: Result<T, Error>) -> Result<[T; 1], Error> {
        r.map(|v| [v])
    }

    fn every_function<T: Float>() {
        let x = T::from_f64;
        let a = hx::Arrangement::ShellTube { shell_passes: 2 };
        let (t4, fl, nc, hh) = ([100.0, 80.0, 20.0, 40.0], [100.0, 20.0, 2.0, 3.0, 4.0, 0.5], [2.0, 0.5], [0.5, 0.5]);
        let (t5, t6) = ([2.0, 2.0, 100.0, 20.0, 2.0, 3.0, 4.0], [2.0, 2.0, 100.0, 80.0, 20.0, 40.0]);
        chk::<T, 1>(0, &nc, o(hx::crossflow_cmax_mixed_effectiveness(x(2.0), x(0.5)))); chk::<T, 1>(1, &nc, o(hx::crossflow_cmin_mixed_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(2, &nc, o(hx::crossflow_both_mixed_effectiveness(x(2.0), x(0.5)))); chk::<T, 1>(3, &hh, o(hx::crossflow_cmax_mixed_ntu(x(0.5), x(0.5))));
        chk::<T, 1>(4, &hh, o(hx::crossflow_cmin_mixed_ntu(x(0.5), x(0.5)))); chk::<T, 2>(5, &[0.5], hx::crossflow_mixed::crossflow_both_mixed_peak(x(0.5)));
        chk::<T, 1>(6, &[0.3, 0.5], o(hx::crossflow_mixed::crossflow_both_mixed_ntu(x(0.3), x(0.5)))); chk::<T, 1>(7, &nc, o(hx::crossflow_unmixed_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(8, &nc, o(hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx(x(2.0), x(0.5)))); chk::<T, 1>(9, &hh, o(hx::crossflow_unmixed_ntu(x(0.5), x(0.5))));
        chk::<T, 1>(10, &hh, o(hx::counterflow_ntu(x(0.5), x(0.5)))); chk::<T, 1>(11, &hh, o(hx::parallel_flow_ntu(x(0.5), x(0.5)))); chk::<T, 1>(12, &[0.5], o(hx::phase_change_ntu(x(0.5))));
        chk::<T, 1>(13, &[0.3, 1.5, 2.0], o(hx::shell_tube_correction_factor(x(0.3), x(1.5), 2))); chk::<T, 1>(14, &[1.5, 2.0], o(hx::shell_tube_max_p(x(1.5), 2)));
        chk::<T, 1>(15, &[2.0, 2.0, 0.3, 1.5], o(hx::correction::correction_factor(a, x(0.3), x(1.5)))); chk::<T, 1>(16, &[60.0, 20.0], o(hx::log_mean_temperature_difference(x(60.0), x(20.0))));
        chk::<T, 1>(17, &t4, o(hx::counterflow_lmtd(x(100.0), x(80.0), x(20.0), x(40.0)))); chk::<T, 1>(18, &t4, o(hx::parallel_flow_lmtd(x(100.0), x(80.0), x(20.0), x(40.0))));
        chk::<T, 2>(19, &[20.0, 40.0, 100.0, 80.0], hx::lmtd::p_and_r(x(20.0), x(40.0), x(100.0), x(80.0)));
        chk::<T, 1>(20, &t6, o(hx::lmtd::mean_temperature_difference(a, x(100.0), x(80.0), x(20.0), x(40.0))));
        chk::<T, 1>(21, &[2.0, 2.0, 100.0, 80.0, 20.0, 40.0, 50.0], o(hx::lmtd::ua_from_temperatures(a, x(100.0), x(80.0), x(20.0), x(40.0), x(50.0))));
        chk::<T, 1>(22, &[2.0, 0.5, 2.0], o(hx::shell_tube_effectiveness(x(2.0), x(0.5), 2))); chk::<T, 1>(23, &[0.5, 0.5, 2.0], o(hx::shell_tube_ntu(x(0.5), x(0.5), 2)));
        chk::<T, 1>(24, &[0.5, 0.5, 3.0], o(hx::shell_tube::series_counterflow_effectiveness(x(0.5), x(0.5), 3)));
        chk::<T, 1>(25, &[0.5, 0.5, 3.0], o(hx::shell_tube::series_counterflow_unit_effectiveness(x(0.5), x(0.5), 3)));
        chk::<T, 1>(26, &[0.5, 0.5, 3.0], o(hx::shell_tube::series_parallel_effectiveness(x(0.5), x(0.5), 3)));
        chk::<T, 1>(27, &[0.5, 0.5, 3.0], o(hx::shell_tube::series_parallel_unit_effectiveness(x(0.5), x(0.5), 3)));
        chk::<T, 1>(28, &nc, o(hx::counterflow_effectiveness(x(2.0), x(0.5)))); chk::<T, 1>(29, &nc, o(hx::parallel_flow_effectiveness(x(2.0), x(0.5))));
        chk::<T, 1>(30, &[2.0], o(hx::phase_change_effectiveness(x(2.0)))); chk::<T, 1>(33, &[2.0, 2.0, 2.0, 0.5], o(hx::effectiveness(a, x(2.0), x(0.5))));
        chk::<T, 2>(31, &fl, hx::flow::counterflow_temperatures_at(x(100.0), x(20.0), x(2.0), x(3.0), x(4.0), x(0.5)));
        chk::<T, 2>(32, &fl, hx::flow::parallel_flow_temperatures_at(x(100.0), x(20.0), x(2.0), x(3.0), x(4.0), x(0.5)));
        chk::<T, 3>(34, &t5, hx::rate(a, x(100.0), x(20.0), x(2.0), x(3.0), x(4.0)).map(|r: hx::Rating<T>| [r.duty, r.t_hot_out, r.t_cold_out]));
        chk::<T, 1>(35, &[2.0, 2.0, 0.5, 0.5], o(hx::rating::ntu(a, x(0.5), x(0.5))));
        chk::<T, 1>(36, &t5, o(hx::rating::size_ua(a, x(100.0), x(20.0), x(2.0), x(3.0), x(4.0))));
        chk::<T, 1>(37, &[0.3, 0.5], o(hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor(x(0.3), x(0.5))));
        chk::<T, 1>(38, &[0.3, 0.5], o(hx::shell_f_p(x(0.3), x(0.5))));
        chk::<T, 1>(39, &[0.3, 0.5], o(hx::shell_f_ntu1(x(0.3), x(0.5))));
        chk::<T, 1>(40, &[0.3, 0.5], o(hx::shell_f_correction_factor(x(0.3), x(0.5))));
        chk::<T, 1>(41, &[0.3, 0.5], o(hx::shell_j_p(x(0.3), x(0.5))));
        chk::<T, 1>(42, &[0.3, 0.5], o(hx::shell_j_ntu1(x(0.3), x(0.5))));
        chk::<T, 1>(43, &[0.3, 0.5], o(hx::shell_j_correction_factor(x(0.3), x(0.5))));
        chk::<T, 1>(44, &[0.3, 0.5], o(hx::shell_x_p(x(0.3), x(0.5))));
        chk::<T, 1>(45, &[0.3, 0.5], o(hx::shell_x_ntu1(x(0.3), x(0.5))));
        chk::<T, 1>(46, &[0.3, 0.5], o(hx::shell_x_correction_factor(x(0.3), x(0.5))));
        chk::<T, 1>(47, &[0.3, 0.5], o(hx::shell_j2_p(x(0.3), x(0.5))));
        chk::<T, 1>(48, &[0.3, 0.5], o(hx::shell_j2_ntu1(x(0.3), x(0.5))));
        chk::<T, 1>(49, &[0.3, 0.5], o(hx::shell_j2_correction_factor(x(0.3), x(0.5))));
    }

    #[test]
    fn every_function_gives_the_core_bits_f64_and_f32() {
        every_function::<f64>();
        every_function::<f32>();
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
        for (function, count) in [(28_u32, 1_u32), (28, 3), (0, 0), (50, 2), (u32::MAX, 2)] {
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
        assert_eq!((rm_hx_wasm_function_count(), rm_hx_wasm_function_name(50)), (50, 0));
        assert_eq!(FUNCTION_NAMES.len(), ARG_NAMES.len());
    }

    #[test]
    fn ratio_call_rounds_once_refuses_big_integers_and_gives_exact_results() {
        let (mut out, mut exact) = (Vec::new(), Vec::new());
        call_ratio(28, &[2, 1, 1, 2], &mut out, &mut exact).unwrap();
        assert_eq!(out[0].to_bits(), hx::counterflow_effectiveness::<f64>(2.0, 0.5).unwrap().to_bits());
        assert!(matches!(call_ratio(28, &[(1 << 53) + 1, 1, 1, 1], &mut out, &mut exact), Err(Fault::Core(_))));
        assert!(matches!(call_ratio(28, &[1, 0, 1, 1], &mut out, &mut exact), Err(Fault::Core(_))));
        assert!(matches!(call_ratio(28, &[1, 1], &mut out, &mut exact), Err(Fault::BadCall(_))));
        assert!(matches!(call_ratio(20, &[], &mut out, &mut exact), Err(Fault::BadCall(_))));
        call_ratio(40, &[1, 2, 1, 1], &mut out, &mut exact).unwrap();
        assert_eq!((out.len(), exact.as_slice()), (0, &[1, 1][..]));
    }
}
