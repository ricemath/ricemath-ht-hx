//! Calls of the `_propagate` exports of the C library through the module. The host writes
//! `[corr_flag, whole numbers..., values (N), std_devs (N), corr (N * N, only when corr_flag is 1)]`;
//! the result is `[values (M), std_devs (M), notes (M), gradient (M * N, row-major)]`.
//! A note is the C note: kind + 256 * (position + 1). There is no formula here.
use super::{Cursor, RM_HX_WASM_BAD_CALL, STATE, blank};
use ricemath_ht_hx::{Error, Float};
use ricemath_ht_hx_capi::{RmHxErrorDetail, fault_of, uncertain as uc};

/// The pointers of one call.
struct Ptrs<T> {
    ints: [u32; 2],
    v: *const T,
    s: *const T,
    c: *const T,
    ov: *mut T,
    os: *mut T,
    on: *mut i32,
    og: *mut T,
    d: *mut RmHxErrorDetail,
}

/// Pointer-call signature of one `_propagate` export family: function number and the pointers.
type Call<T> = unsafe fn(u32, &Ptrs<T>) -> i32;

macro_rules! invoke {
    (plain, $f:path, $p:ident) => {
        $f($p.v, $p.s, $p.c, $p.ov, $p.os, $p.on, $p.og, $p.d)
    };
    (tail, $f:path, $p:ident) => {
        $f(
            $p.v, $p.s, $p.c, $p.ints[0], $p.ov, $p.os, $p.on, $p.og, $p.d,
        )
    };
    (arr, $f:path, $p:ident) => {
        $f(
            i32::try_from($p.ints[0]).unwrap_or(-1),
            $p.ints[1],
            $p.v,
            $p.s,
            $p.c,
            $p.ov,
            $p.os,
            $p.on,
            $p.og,
            $p.d,
        )
    };
}
macro_rules! count {
    (plain) => {
        0
    };
    (tail) => {
        1
    };
    (arr) => {
        2
    };
}

macro_rules! table {
    ($($num:literal, $kind:ident, $n:literal, $m:literal, $f64:ident, $f32:ident;)*) => {
        /// Whole-number count, input count N and output count M of a function number.
        fn shape(function: u32) -> Option<(usize, usize, usize)> {
            match function { $($num => Some((count!($kind), $n, $m)),)* _ => None }
        }
        /// Calls the f64 export of a function number.
        unsafe fn call64(function: u32, p: &Ptrs<f64>) -> i32 {
            // SAFETY: the pointers come from `run_u`, which sizes them from `shape`.
            unsafe { match function { $($num => invoke!($kind, uc::$f64, p),)* _ => -1 } }
        }
        /// Calls the f32 export of a function number.
        unsafe fn call32(function: u32, p: &Ptrs<f32>) -> i32 {
            // SAFETY: the pointers come from `run_u`, which sizes them from `shape`.
            unsafe { match function { $($num => invoke!($kind, uc::$f32, p),)* _ => -1 } }
        }
    };
}
#[rustfmt::skip]
table! {
    0, plain, 2, 1, rm_hx_crossflow_cmax_mixed_effectiveness_propagate, rm_hx_crossflow_cmax_mixed_effectiveness_propagate_f32;
    1, plain, 2, 1, rm_hx_crossflow_cmin_mixed_effectiveness_propagate, rm_hx_crossflow_cmin_mixed_effectiveness_propagate_f32;
    2, plain, 2, 1, rm_hx_crossflow_both_mixed_effectiveness_propagate, rm_hx_crossflow_both_mixed_effectiveness_propagate_f32;
    3, plain, 2, 1, rm_hx_crossflow_cmax_mixed_ntu_propagate, rm_hx_crossflow_cmax_mixed_ntu_propagate_f32;
    4, plain, 2, 1, rm_hx_crossflow_cmin_mixed_ntu_propagate, rm_hx_crossflow_cmin_mixed_ntu_propagate_f32;
    5, plain, 1, 2, rm_hx_crossflow_both_mixed_peak_propagate, rm_hx_crossflow_both_mixed_peak_propagate_f32;
    6, plain, 2, 1, rm_hx_crossflow_both_mixed_ntu_propagate, rm_hx_crossflow_both_mixed_ntu_propagate_f32;
    7, plain, 2, 1, rm_hx_crossflow_unmixed_effectiveness_propagate, rm_hx_crossflow_unmixed_effectiveness_propagate_f32;
    8, plain, 2, 1, rm_hx_crossflow_unmixed_effectiveness_approx_propagate, rm_hx_crossflow_unmixed_effectiveness_approx_propagate_f32;
    9, plain, 2, 1, rm_hx_crossflow_unmixed_ntu_propagate, rm_hx_crossflow_unmixed_ntu_propagate_f32;
    10, plain, 2, 1, rm_hx_counterflow_ntu_propagate, rm_hx_counterflow_ntu_propagate_f32;
    11, plain, 2, 1, rm_hx_parallel_flow_ntu_propagate, rm_hx_parallel_flow_ntu_propagate_f32;
    12, plain, 1, 1, rm_hx_phase_change_ntu_propagate, rm_hx_phase_change_ntu_propagate_f32;
    13, tail, 2, 1, rm_hx_shell_tube_correction_factor_propagate, rm_hx_shell_tube_correction_factor_propagate_f32;
    14, tail, 1, 1, rm_hx_shell_tube_max_p_propagate, rm_hx_shell_tube_max_p_propagate_f32;
    15, arr, 2, 1, rm_hx_correction_factor_propagate, rm_hx_correction_factor_propagate_f32;
    16, plain, 2, 1, rm_hx_log_mean_temperature_difference_propagate, rm_hx_log_mean_temperature_difference_propagate_f32;
    17, plain, 4, 1, rm_hx_counterflow_lmtd_propagate, rm_hx_counterflow_lmtd_propagate_f32;
    18, plain, 4, 1, rm_hx_parallel_flow_lmtd_propagate, rm_hx_parallel_flow_lmtd_propagate_f32;
    19, plain, 4, 2, rm_hx_p_and_r_propagate, rm_hx_p_and_r_propagate_f32;
    20, arr, 4, 1, rm_hx_mean_temperature_difference_propagate, rm_hx_mean_temperature_difference_propagate_f32;
    21, arr, 5, 1, rm_hx_ua_from_temperatures_propagate, rm_hx_ua_from_temperatures_propagate_f32;
    22, tail, 2, 1, rm_hx_shell_tube_effectiveness_propagate, rm_hx_shell_tube_effectiveness_propagate_f32;
    23, tail, 2, 1, rm_hx_shell_tube_ntu_propagate, rm_hx_shell_tube_ntu_propagate_f32;
    24, tail, 2, 1, rm_hx_series_counterflow_effectiveness_propagate, rm_hx_series_counterflow_effectiveness_propagate_f32;
    25, tail, 2, 1, rm_hx_series_counterflow_unit_effectiveness_propagate, rm_hx_series_counterflow_unit_effectiveness_propagate_f32;
    26, tail, 2, 1, rm_hx_series_parallel_effectiveness_propagate, rm_hx_series_parallel_effectiveness_propagate_f32;
    27, tail, 2, 1, rm_hx_series_parallel_unit_effectiveness_propagate, rm_hx_series_parallel_unit_effectiveness_propagate_f32;
    28, plain, 2, 1, rm_hx_counterflow_effectiveness_propagate, rm_hx_counterflow_effectiveness_propagate_f32;
    29, plain, 2, 1, rm_hx_parallel_flow_effectiveness_propagate, rm_hx_parallel_flow_effectiveness_propagate_f32;
    30, plain, 1, 1, rm_hx_phase_change_effectiveness_propagate, rm_hx_phase_change_effectiveness_propagate_f32;
    31, plain, 6, 2, rm_hx_counterflow_temperatures_at_propagate, rm_hx_counterflow_temperatures_at_propagate_f32;
    32, plain, 6, 2, rm_hx_parallel_flow_temperatures_at_propagate, rm_hx_parallel_flow_temperatures_at_propagate_f32;
    33, arr, 2, 1, rm_hx_effectiveness_propagate, rm_hx_effectiveness_propagate_f32;
    34, arr, 5, 3, rm_hx_rate_propagate, rm_hx_rate_propagate_f32;
    35, arr, 2, 1, rm_hx_ntu_propagate, rm_hx_ntu_propagate_f32;
    36, arr, 5, 1, rm_hx_size_ua_propagate, rm_hx_size_ua_propagate_f32;
    37, plain, 2, 1, rm_hx_crossflow_both_mixed_correction_factor_propagate, rm_hx_crossflow_both_mixed_correction_factor_propagate_f32;
    38, plain, 2, 1, rm_hx_shell_f_p_propagate, rm_hx_shell_f_p_propagate_f32;
    39, plain, 2, 1, rm_hx_shell_f_ntu1_propagate, rm_hx_shell_f_ntu1_propagate_f32;
    40, plain, 2, 1, rm_hx_shell_f_correction_factor_propagate, rm_hx_shell_f_correction_factor_propagate_f32;
    41, plain, 2, 1, rm_hx_shell_j_p_propagate, rm_hx_shell_j_p_propagate_f32;
    42, plain, 2, 1, rm_hx_shell_j_ntu1_propagate, rm_hx_shell_j_ntu1_propagate_f32;
    43, plain, 2, 1, rm_hx_shell_j_correction_factor_propagate, rm_hx_shell_j_correction_factor_propagate_f32;
    44, plain, 2, 1, rm_hx_shell_x_p_propagate, rm_hx_shell_x_p_propagate_f32;
    45, plain, 2, 1, rm_hx_shell_x_ntu1_propagate, rm_hx_shell_x_ntu1_propagate_f32;
    46, plain, 2, 1, rm_hx_shell_x_correction_factor_propagate, rm_hx_shell_x_correction_factor_propagate_f32;
    47, plain, 2, 1, rm_hx_shell_j2_p_propagate, rm_hx_shell_j2_p_propagate_f32;
    48, plain, 2, 1, rm_hx_shell_j2_ntu1_propagate, rm_hx_shell_j2_ntu1_propagate_f32;
    49, plain, 2, 1, rm_hx_shell_j2_correction_factor_propagate, rm_hx_shell_j2_correction_factor_propagate_f32;
}

fn refuse(reason: &'static str) -> (i32, RmHxErrorDetail) {
    let mut d = fault_of(&Error::NoValue { reason }, &[]).detail();
    d.code = RM_HX_WASM_BAD_CALL;
    (RM_HX_WASM_BAD_CALL, d)
}

/// The arguments of one call, split.
struct Split<T> {
    ints: [u32; 2],
    reals: Vec<T>,
    n: usize,
    m: usize,
    corr: bool,
}

fn prepare<T: Float>(function: u32, args: &[f64]) -> Result<Split<T>, &'static str> {
    let (k, n, m) = shape(function).ok_or("unknown function number")?;
    let flag = args.first().copied().ok_or("wrong argument count")?;
    let corr = flag.to_bits() == 1.0_f64.to_bits();
    if !corr && flag.to_bits() != 0.0_f64.to_bits() {
        return Err("the correlation flag must be 0 or 1");
    }
    if args.len() != 1 + k + 2 * n + if corr { n * n } else { 0 } {
        return Err("wrong argument count");
    }
    let mut ints = [0_u32; 2];
    let mut cur = Cursor {
        values: args,
        next: 1,
    };
    for slot in ints.iter_mut().take(k) {
        *slot = format!("{}", cur.take())
            .parse::<u32>()
            .map_err(|_| "an integer argument is not a whole number in range")?;
    }
    let reals = args
        .get(1 + k..)
        .unwrap_or(&[])
        .iter()
        .map(|x| T::from_f64(*x))
        .collect();
    Ok(Split {
        ints,
        reals,
        n,
        m,
        corr,
    })
}

/// Runs one propagation call; the result goes to the result buffer of the module state.
fn run_u<T: Float>(function: u32, call: Call<T>) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.result.clear();
        let (code, detail) = match prepare::<T>(function, &s.args) {
            Err(reason) => refuse(reason),
            Ok(p) => {
                let (v, rest) = p.reals.split_at(p.n);
                let (sd, cm) = rest.split_at(p.n);
                let mut ov = vec![T::ZERO; p.m];
                let mut os = vec![T::ZERO; p.m];
                let mut on = vec![0_i32; p.m];
                let mut og = vec![T::ZERO; p.m * p.n];
                let mut d = blank();
                let cp = if p.corr {
                    cm.as_ptr()
                } else {
                    core::ptr::null()
                };
                // SAFETY: each pointer is valid for the count that `shape` gives for this function.
                let ptrs = Ptrs {
                    ints: p.ints,
                    v: v.as_ptr(),
                    s: sd.as_ptr(),
                    c: cp,
                    ov: ov.as_mut_ptr(),
                    os: os.as_mut_ptr(),
                    on: on.as_mut_ptr(),
                    og: og.as_mut_ptr(),
                    d: &raw mut d,
                };
                // SAFETY: each pointer is valid for the count that `shape` gives for this function.
                let code = unsafe { call(function, &ptrs) };
                if code == 0 {
                    s.result.extend(ov.iter().map(|x| x.to_f64()));
                    s.result.extend(os.iter().map(|x| x.to_f64()));
                    s.result.extend(on.iter().map(|x| f64::from(*x)));
                    s.result.extend(og.iter().map(|x| x.to_f64()));
                }
                (code, d)
            }
        };
        s.detail = detail;
        code
    })
}

/// Calls function number `function` in f64.
pub(super) fn run64(function: u32) -> i32 {
    run_u::<f64>(function, call64)
}
/// Calls function number `function` in f32.
pub(super) fn run32(function: u32) -> i32 {
    run_u::<f32>(function, call32)
}
