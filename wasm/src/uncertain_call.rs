//! Calls of the `_propagate` exports of the C library through the module. The host writes
//! `[corr_flag, whole numbers..., values (N), std_devs (N), corr (N * N, only when corr_flag is 1)]`;
//! the result is `[values (M), std_devs (M), notes (M), gradient (M * N, row-major)]`.
//! A note is the C note: kind + 256 * (position + 1). There is no formula here.
use super::{Cursor, Fault, RM_HX_WASM_BAD_CALL, STATE, blank};
use ricemath_ht_hx::{Error, Float};
use ricemath_ht_hx_capi::{RmHxErrorDetail, fault_of, uncertain as c};

/// Pointer-call signature of one `_propagate` export, after the whole-number arguments are bound.
type Call<T> = unsafe fn(
    [u32; 2],
    *const T,
    *const T,
    *const T,
    *mut T,
    *mut T,
    *mut i32,
    *mut T,
    *mut RmHxErrorDetail,
) -> i32;

macro_rules! invoke {
    (plain, $f:path, $i:ident, $($p:ident),+) => { $f($($p),+) };
    (tail, $f:path, $i:ident, $v:ident, $s:ident, $c:ident, $($p:ident),+) => { $f($v, $s, $c, $i[0], $($p),+) };
    (arr, $f:path, $i:ident, $($p:ident),+) => { $f(i32::try_from($i[0]).unwrap_or(-1), $i[1], $($p),+) };
}
macro_rules! count {
    (plain) => { 0 };
    (tail) => { 1 };
    (arr) => { 2 };
}

macro_rules! table {
    ($($num:literal, $kind:ident, $n:literal, $m:literal, $f64:ident, $f32:ident;)*) => {
        /// Whole-number count, input count N and output count M of a function number.
        fn shape(function: u32) -> Option<(usize, usize, usize)> {
            match function { $($num => Some((count!($kind), $n, $m)),)* _ => None }
        }
        fn pick<T: Float>(function: u32, wide: bool) -> Option<Call<T>> {
            match (function, wide) {
                $(
                ($num, true) => Some({
                    #[allow(clippy::too_many_arguments, clippy::missing_safety_doc)]
                    unsafe fn f<T>(i: [u32; 2], v: *const T, s: *const T, c: *const T, ov: *mut T, os: *mut T,
                                   on: *mut i32, og: *mut T, d: *mut RmHxErrorDetail) -> i32 {
                        // SAFETY: T is f64 here (wide) and the pointers come from `run_u`.
                        unsafe { invoke!($kind, c::$f64, i, v, s, c, ov, os, on, og, d) }
                    }
                    // SAFETY-free cast: the f64 export takes `*const f64`; `T` is f64 when `wide` is true.
                    // SAFETY: a function pointer with the same layout for T = f64.
                    unsafe { core::mem::transmute::<unsafe fn(_, _, _, _, _, _, _, _, _) -> i32, Call<T>>(f::<T>) }
                }),
                )*
                _ => None,
            }
        }
    };
}
