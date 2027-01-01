//! Thin C boundary over `ricemath-ht-hx`, with no formulas or state.
//! Codes are kind + 256 * (argument position + 1); success is zero.
//! Null outputs are rejected first; errors leave outputs unchanged.
//! The last argument of each fallible function is an optional caller-owned detail struct, written once per call.
//! Names and version point to static nul-terminated strings.
#![cfg_attr(not(feature = "std"), no_std)]
pub mod number_forms;
pub mod uncertain;
pub mod uncertain_measured;
use core::ffi::c_char;
use ricemath_ht_hx::{Arrangement, Error, Rating};
// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_HX_OK: i32 = 0;
/// An input is invalid.
pub const RM_HX_INVALID_INPUT: i32 = 1;
/// No finite value exists.
pub const RM_HX_NO_VALUE: i32 = 2;
/// The solver did not converge.
pub const RM_HX_NO_CONVERGENCE: i32 = 3;
/// An output pointer is null.
pub const RM_HX_NULL_POINTER: i32 = 4;
/// A core call panicked.
pub const RM_HX_PANIC: i32 = 5;
/// An unrecognized core error.
pub const RM_HX_UNKNOWN_ERROR: i32 = 6;
/// Arrangement code: counterflow.
pub const RM_HX_ARRANGEMENT_COUNTERFLOW: i32 = 0;
/// Arrangement code: parallel flow.
pub const RM_HX_ARRANGEMENT_PARALLEL_FLOW: i32 = 1;
/// Arrangement code: shell tube.
pub const RM_HX_ARRANGEMENT_SHELL_TUBE: i32 = 2;
/// Arrangement code: crossflow unmixed.
pub const RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED: i32 = 3;
/// Arrangement code: crossflow cmax mixed.
pub const RM_HX_ARRANGEMENT_CROSSFLOW_CMAX_MIXED: i32 = 4;
/// Arrangement code: crossflow cmin mixed.
pub const RM_HX_ARRANGEMENT_CROSSFLOW_CMIN_MIXED: i32 = 5;
/// Arrangement code: crossflow both mixed.
pub const RM_HX_ARRANGEMENT_CROSSFLOW_BOTH_MIXED: i32 = 6;
/// Exact C input or output ratio, normalized by the core on use.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Nonzero denominator.
    pub den: i64,
}
impl RmRatio {
    fn fraction(self, name: &'static str, exact: bool) -> Result<ricemath_ht_hx::Fraction, Error> {
        let invalid = || Error::InvalidInput {
            name,
            reason: "denominator must be nonzero; integers must fit f64 without rounding",
        };
        let value =
            ricemath_ht_hx::Fraction::new(self.num.into(), self.den.into()).ok_or_else(invalid)?;
        if !exact && value.denom() == 1 {
            let size = value.numer().unsigned_abs();
            let bits = 128 - size.leading_zeros();
            if bits > 53 + size.trailing_zeros() {
                return Err(invalid());
            }
        }
        Ok(value)
    }
    fn from_fraction(value: ricemath_ht_hx::Fraction) -> Result<Self, Error> {
        let overflow = || Error::NoValue {
            reason: "exact result does not fit rm_ratio",
        };
        Ok(Self {
            num: i64::try_from(value.numer()).map_err(|_| overflow())?,
            den: i64::try_from(value.denom()).map_err(|_| overflow())?,
        })
    }
}
/// C layout of the core rating, in the same units as its inputs.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmHxRating<T> {
    /// Heat duty.
    pub duty: T,
    /// Hot outlet temperature.
    pub t_hot_out: T,
    /// Cold outlet temperature.
    pub t_cold_out: T,
}
impl<T> From<Rating<T>> for RmHxRating<T> {
    fn from(r: Rating<T>) -> Self {
        Self {
            duty: r.duty,
            t_hot_out: r.t_hot_out,
            t_cold_out: r.t_cold_out,
        }
    }
}
/// Detail bit: `expected` is valid.
pub const RM_HX_DETAIL_EXPECTED: u32 = 1;
/// Detail bit: `found` is valid.
pub const RM_HX_DETAIL_FOUND: u32 = 2;
/// Detail bit: `index` is valid.
pub const RM_HX_DETAIL_INDEX: u32 = 4;
/// Detail bit: `expected_value` is valid.
pub const RM_HX_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Detail bit: `found_value` is valid.
pub const RM_HX_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error detail. A number is valid only if its bit in `set` is set; else it is 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmHxErrorDetail {
    /// The status code, as the function returns it.
    pub code: i32,
    /// Bits of the numbers that are valid.
    pub set: u32,
    /// Expected count or size, if the bit is set.
    pub expected: u64,
    /// Found count or size, if the bit is set.
    pub found: u64,
    /// Index of the fault, if the bit is set.
    pub index: u64,
    /// Expected value, if the bit is set.
    pub expected_value: f64,
    /// Found value, if the bit is set.
    pub found_value: f64,
    /// Core name of the input, as nul-terminated UTF-8; empty if none.
    pub field: [c_char; 32],
    /// Core reason, as nul-terminated UTF-8; empty if none.
    pub reason: [c_char; 128],
}
impl RmHxErrorDetail {
    const ZERO: Self = Self {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
}
/// A small fault; it is cheap to return in a `Result`.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
fn copy_text(destination: &mut [c_char], text: &str) {
    let most = destination.len().saturating_sub(1);
    let end = text
        .char_indices()
        .map(|(i, c)| i + c.len_utf8())
        .take_while(|e| *e <= most)
        .last()
        .unwrap_or(0);
    for (slot, byte) in destination.iter_mut().zip(text.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
impl Fault {
    /// Builds the detail struct: all zero except the code and the two texts.
    #[must_use]
    pub fn detail(&self) -> RmHxErrorDetail {
        let mut d = RmHxErrorDetail::ZERO;
        d.code = self.code;
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}
/// Makes the fault of a core error; its code is `error_code(e, inputs)`.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
/// Writes the optional detail once, then returns the code.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmHxErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (RM_HX_OK, RmHxErrorDetail::ZERO),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the caller guarantees a null pointer or an aligned pointer valid for one write.
        unsafe {
            detail.write(value);
        }
    }
    code
}
/// Encodes an error, including its input position when known.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let position = inputs
                .iter()
                .position(|input| input == name)
                .and_then(|k| i32::try_from(k).ok())
                .and_then(|k| k.checked_add(1))
                .and_then(|k| k.checked_mul(256))
                .unwrap_or(0);
            RM_HX_INVALID_INPUT + position
        }
        Error::NoValue { .. } => RM_HX_NO_VALUE,
        Error::NoConvergence { .. } => RM_HX_NO_CONVERGENCE,
        _ => RM_HX_UNKNOWN_ERROR,
    }
}
/// Decodes an arrangement; the core validates the shell pass count.
/// # Errors
/// Returns `InvalidInput` for a code outside 0 through 6.
pub fn arrangement(code: i32, shell_passes: u32) -> Result<Arrangement, Error> {
    match code {
        RM_HX_ARRANGEMENT_COUNTERFLOW => Ok(Arrangement::Counterflow),
        RM_HX_ARRANGEMENT_PARALLEL_FLOW => Ok(Arrangement::ParallelFlow),
        RM_HX_ARRANGEMENT_SHELL_TUBE => Ok(Arrangement::ShellTube { shell_passes }),
        RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED => Ok(Arrangement::CrossflowUnmixed),
        RM_HX_ARRANGEMENT_CROSSFLOW_CMAX_MIXED => Ok(Arrangement::CrossflowCmaxMixed),
        RM_HX_ARRANGEMENT_CROSSFLOW_CMIN_MIXED => Ok(Arrangement::CrossflowCminMixed),
        RM_HX_ARRANGEMENT_CROSSFLOW_BOTH_MIXED => Ok(Arrangement::CrossflowBothMixed),
        _ => Err(Error::InvalidInput {
            name: "arrangement",
            reason: "must be a code 0 to 6",
        }),
    }
}
/// Returns the low-byte error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns the static nul-terminated name of the error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_error_kind_name(code: i32) -> *const c_char {
    match rm_hx_error_kind(code) {
        RM_HX_OK => c"ok",
        RM_HX_INVALID_INPUT => c"invalid_input",
        RM_HX_NO_VALUE => c"no_value",
        RM_HX_NO_CONVERGENCE => c"no_convergence",
        RM_HX_NULL_POINTER => c"null_pointer",
        RM_HX_PANIC => c"panic",
        RM_HX_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Note kind: `near_limit`.
pub const RM_HT_HX_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: `unavailable`.
pub const RM_HT_HX_NOTE_UNAVAILABLE: i32 = 2;
/// Returns static nul-terminated text for an output note: kind + 256 * (position + 1).
/// The text names the kind and the zero-based input position (positions 0 to 15 are named).
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_ht_hx_note_text(note: i32) -> *const c_char {
    macro_rules! texts {
        ($kind:literal, $none:literal, $($n:literal)*) => {
            [$none, $(concat!($kind, ": input position ", $n, "\0")),*]
        };
    }
    const NEAR: [&str; 17] = texts!(
        "near_limit",
        "near_limit: no named input\0",
        0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
    );
    const UNAV: [&str; 17] = texts!(
        "unavailable",
        "unavailable: no named input; value and std_dev are NaN\0",
        0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
    );
    if note == 0 {
        return c"no issue".as_ptr();
    }
    let table = match note & 255 {
        RM_HT_HX_NOTE_NEAR_LIMIT if note > 0 => &NEAR,
        RM_HT_HX_NOTE_UNAVAILABLE if note > 0 => &UNAV,
        _ => return c"unknown note".as_ptr(),
    };
    match table.get(usize::try_from(note >> 8).unwrap_or(usize::MAX)) {
        Some(text) => text.as_ptr().cast(),
        None => c"note: input position beyond 15".as_ptr(),
    }
}
/// Returns the static nul-terminated core version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_version() -> *const c_char {
    static VERSION: [u8; ricemath_ht_hx::VERSION.len() + 1] = const {
        let mut buffer = [0; ricemath_ht_hx::VERSION.len() + 1];
        let mut source = ricemath_ht_hx::VERSION.as_bytes();
        let mut destination: &mut [u8] = &mut buffer;
        while let ([byte, rest @ ..], [slot, tail @ ..]) = (source, destination) {
            *slot = *byte;
            source = rest;
            destination = tail;
        }
        buffer
    };
    VERSION.as_ptr().cast()
}
unsafe fn call<O>(
    out: *mut O,
    k_out: i32,
    inputs: &[&str],
    f: impl FnOnce() -> Result<O, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: RM_HX_NULL_POINTER + 256 * (k_out + 1),
            field: "out",
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_HX_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: the caller guarantees alignment and validity for one write; null was checked above.
            unsafe {
                out.write(value);
            }
            Ok(())
        }
        Err(e) => Err(fault_of(&e, inputs)),
    }
}
macro_rules! value {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $k:expr, $($arg:ident),+) => {
        value!(@one $doc, $f64, f64, $core, $k, $($arg),+);
        value!(@one $doc, $f32, f32, $core, $k, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $k:expr, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be null or valid and aligned for one write, with exclusive access.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument.
        /// The library does not check overlap. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $t, detail: *mut RmHxErrorDetail) -> i32 {
            // SAFETY: the caller supplies a null pointer or a valid aligned output.
            let result = unsafe { call(out, $k, &[$(stringify!($arg)),+], || $core($($arg),+)) };
            // SAFETY: the caller supplies a null detail pointer or a valid aligned one.
            unsafe { finish(result, detail) }
        }
    };
}
macro_rules! one {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $a:ident) => {
        value!($doc, $f64, $f32, $core, 1, $a);
    };
}
macro_rules! two {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $a:ident, $b:ident) => {
        value!($doc, $f64, $f32, $core, 2, $a, $b);
    };
}
macro_rules! four {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $a:ident, $b:ident, $c:ident, $d:ident) => {
        value!($doc, $f64, $f32, $core, 4, $a, $b, $c, $d);
    };
}
#[rustfmt::skip]
two!("Counterflow effectiveness (dimensionless).", rm_hx_counterflow_effectiveness, rm_hx_counterflow_effectiveness_f32, ricemath_ht_hx::flow::counterflow_effectiveness, ntu, cr);
#[rustfmt::skip]
two!("Parallel-flow effectiveness (dimensionless).", rm_hx_parallel_flow_effectiveness, rm_hx_parallel_flow_effectiveness_f32, ricemath_ht_hx::flow::parallel_flow_effectiveness, ntu, cr);
#[rustfmt::skip]
one!("Phase-change effectiveness (dimensionless).", rm_hx_phase_change_effectiveness, rm_hx_phase_change_effectiveness_f32, ricemath_ht_hx::flow::phase_change_effectiveness, ntu);
#[rustfmt::skip]
two!("Counterflow NTU (dimensionless).", rm_hx_counterflow_ntu, rm_hx_counterflow_ntu_f32, ricemath_ht_hx::flow_inverse::counterflow_ntu, effectiveness, cr);
#[rustfmt::skip]
two!("Parallel-flow NTU (dimensionless).", rm_hx_parallel_flow_ntu, rm_hx_parallel_flow_ntu_f32, ricemath_ht_hx::flow_inverse::parallel_flow_ntu, effectiveness, cr);
#[rustfmt::skip]
one!("Phase-change NTU (dimensionless).", rm_hx_phase_change_ntu, rm_hx_phase_change_ntu_f32, ricemath_ht_hx::flow_inverse::phase_change_ntu, effectiveness);
#[rustfmt::skip]
two!("Log mean temperature difference in the input temperature unit.", rm_hx_log_mean_temperature_difference, rm_hx_log_mean_temperature_difference_f32, ricemath_ht_hx::lmtd::log_mean_temperature_difference, dt_a, dt_b);
#[rustfmt::skip]
four!("Counterflow LMTD in the input temperature unit.", rm_hx_counterflow_lmtd, rm_hx_counterflow_lmtd_f32, ricemath_ht_hx::lmtd::counterflow_lmtd, t_hot_in, t_hot_out, t_cold_in, t_cold_out);
#[rustfmt::skip]
four!("Parallel-flow LMTD in the input temperature unit.", rm_hx_parallel_flow_lmtd, rm_hx_parallel_flow_lmtd_f32, ricemath_ht_hx::lmtd::parallel_flow_lmtd, t_hot_in, t_hot_out, t_cold_in, t_cold_out);
macro_rules! shell {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $k:expr, $($arg:ident),+) => {
        shell!(@one $doc, $f64, f64, $core, $k, $($arg),+);
        shell!(@one $doc, $f32, f32, $core, $k, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $k:expr, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be null or aligned and valid for one write, with exclusive access.
        /// `detail` must be null or aligned and valid for one struct write, without overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ shell_passes: u32, out: *mut $t, detail: *mut RmHxErrorDetail) -> i32 {
            // SAFETY: the caller supplies a null pointer or a valid aligned output.
            let result = unsafe { call(out, $k, &[$(stringify!($arg),)+ "shell_passes"], || $core($($arg,)+ shell_passes)) };
            // SAFETY: the caller supplies a null detail pointer or a valid aligned one.
            unsafe { finish(result, detail) }
        }
    };
}
macro_rules! arranged {
    ($doc:literal, $name:ident, $t:ty, $output:ty, $core:path, $k:expr, $($arg:ident),+) => {
        #[doc = $doc]
        /// `shell_passes` is used only for the shell-and-tube arrangement.
        /// # Safety
        /// `out` must be null or aligned and valid for one write, with exclusive access.
        /// `detail` must be null or aligned and valid for one struct write, without overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(arrangement: i32, shell_passes: u32, $($arg: $t,)+ out: *mut $output, detail: *mut RmHxErrorDetail) -> i32 {
            // SAFETY: the caller supplies a null pointer or a valid aligned output.
            let result = unsafe { call(out, $k, &["arrangement", "shell_passes", $(stringify!($arg)),+], || {
                $core(crate::arrangement(arrangement, shell_passes)?, $($arg),+).map(Into::into)
            }) };
            // SAFETY: the caller supplies a null detail pointer or a valid aligned one.
            unsafe { finish(result, detail) }
        }
    };
}
#[rustfmt::skip]
two!("Crossflow unmixed effectiveness (dimensionless).", rm_hx_crossflow_unmixed_effectiveness, rm_hx_crossflow_unmixed_effectiveness_f32, ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness, ntu, cr);
#[rustfmt::skip]
two!("Crossflow cmax mixed effectiveness (dimensionless).", rm_hx_crossflow_cmax_mixed_effectiveness, rm_hx_crossflow_cmax_mixed_effectiveness_f32, ricemath_ht_hx::crossflow_mixed::crossflow_cmax_mixed_effectiveness, ntu, cr);
#[rustfmt::skip]
two!("Crossflow cmin mixed effectiveness (dimensionless).", rm_hx_crossflow_cmin_mixed_effectiveness, rm_hx_crossflow_cmin_mixed_effectiveness_f32, ricemath_ht_hx::crossflow_mixed::crossflow_cmin_mixed_effectiveness, ntu, cr);
#[rustfmt::skip]
two!("Crossflow both mixed effectiveness (dimensionless).", rm_hx_crossflow_both_mixed_effectiveness, rm_hx_crossflow_both_mixed_effectiveness_f32, ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_effectiveness, ntu, cr);
#[rustfmt::skip]
two!("Crossflow cmax mixed ntu (dimensionless).", rm_hx_crossflow_cmax_mixed_ntu, rm_hx_crossflow_cmax_mixed_ntu_f32, ricemath_ht_hx::crossflow_mixed::crossflow_cmax_mixed_ntu, effectiveness, cr);
#[rustfmt::skip]
two!("Crossflow cmin mixed ntu (dimensionless).", rm_hx_crossflow_cmin_mixed_ntu, rm_hx_crossflow_cmin_mixed_ntu_f32, ricemath_ht_hx::crossflow_mixed::crossflow_cmin_mixed_ntu, effectiveness, cr);
#[rustfmt::skip]
two!("Crossflow unmixed ntu (dimensionless).", rm_hx_crossflow_unmixed_ntu, rm_hx_crossflow_unmixed_ntu_f32, ricemath_ht_hx::crossflow_inverse::crossflow_unmixed_ntu, effectiveness, cr);
#[rustfmt::skip]
shell!("Shell tube effectiveness (dimensionless).", rm_hx_shell_tube_effectiveness, rm_hx_shell_tube_effectiveness_f32, ricemath_ht_hx::shell_tube::shell_tube_effectiveness, 3, ntu, cr);
#[rustfmt::skip]
shell!("Shell tube ntu (dimensionless).", rm_hx_shell_tube_ntu, rm_hx_shell_tube_ntu_f32, ricemath_ht_hx::shell_tube::shell_tube_ntu, 3, effectiveness, cr);
#[rustfmt::skip]
shell!("Shell tube correction factor (dimensionless).", rm_hx_shell_tube_correction_factor, rm_hx_shell_tube_correction_factor_f32, ricemath_ht_hx::correction::shell_tube_correction_factor, 3, p, r);
#[rustfmt::skip]
shell!("Shell tube max p (dimensionless).", rm_hx_shell_tube_max_p, rm_hx_shell_tube_max_p_f32, ricemath_ht_hx::correction::shell_tube_max_p, 2, r);
#[rustfmt::skip]
arranged!("Effectiveness by arrangement code (dimensionless).", rm_hx_effectiveness, f64, f64, ricemath_ht_hx::rating::effectiveness, 4, ntu, cr);
#[rustfmt::skip]
arranged!("Duty in capacity-rate times temperature units; outlets in inlet temperature units.", rm_hx_rate, f64, RmHxRating<f64>, ricemath_ht_hx::rating::rate, 7, t_hot_in, t_cold_in, c_hot, c_cold, ua);
#[rustfmt::skip]
arranged!("Effectiveness by arrangement code (dimensionless).", rm_hx_effectiveness_f32, f32, f32, ricemath_ht_hx::rating::effectiveness, 4, ntu, cr);
#[rustfmt::skip]
arranged!("Duty in capacity-rate times temperature units; outlets in inlet temperature units.", rm_hx_rate_f32, f32, RmHxRating<f32>, ricemath_ht_hx::rating::rate, 7, t_hot_in, t_cold_in, c_hot, c_cold, ua);
#[rustfmt::skip]
two!("Crossflow both mixed correction factor (dimensionless).", rm_hx_crossflow_both_mixed_correction_factor, rm_hx_crossflow_both_mixed_correction_factor_f32, ricemath_ht_hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor, p, r);
#[rustfmt::skip]
two!("Shell f p (dimensionless).", rm_hx_shell_f_p, rm_hx_shell_f_p_f32, ricemath_ht_hx::shell_f_h::shell_f_p, ntu1, r);
#[rustfmt::skip]
two!("Shell f ntu1 (dimensionless).", rm_hx_shell_f_ntu1, rm_hx_shell_f_ntu1_f32, ricemath_ht_hx::shell_f_h::shell_f_ntu1, p, r);
#[rustfmt::skip]
two!("Shell f correction factor (dimensionless).", rm_hx_shell_f_correction_factor, rm_hx_shell_f_correction_factor_f32, ricemath_ht_hx::shell_f_h::shell_f_correction_factor, p, r);
#[rustfmt::skip]
two!("Shell j p (dimensionless).", rm_hx_shell_j_p, rm_hx_shell_j_p_f32, ricemath_ht_hx::shell_j_x::shell_j_p, ntu1, r);
#[rustfmt::skip]
two!("Shell j ntu1 (dimensionless).", rm_hx_shell_j_ntu1, rm_hx_shell_j_ntu1_f32, ricemath_ht_hx::shell_j_x::shell_j_ntu1, p, r);
#[rustfmt::skip]
two!("Shell j correction factor (dimensionless).", rm_hx_shell_j_correction_factor, rm_hx_shell_j_correction_factor_f32, ricemath_ht_hx::shell_j_x::shell_j_correction_factor, p, r);
#[rustfmt::skip]
two!("Shell x p (dimensionless).", rm_hx_shell_x_p, rm_hx_shell_x_p_f32, ricemath_ht_hx::shell_j_x::shell_x_p, ntu1, r);
#[rustfmt::skip]
two!("Shell x ntu1 (dimensionless).", rm_hx_shell_x_ntu1, rm_hx_shell_x_ntu1_f32, ricemath_ht_hx::shell_j_x::shell_x_ntu1, p, r);
#[rustfmt::skip]
two!("Shell x correction factor (dimensionless).", rm_hx_shell_x_correction_factor, rm_hx_shell_x_correction_factor_f32, ricemath_ht_hx::shell_j_x::shell_x_correction_factor, p, r);
#[rustfmt::skip]
two!("Shell j2 p (dimensionless).", rm_hx_shell_j2_p, rm_hx_shell_j2_p_f32, ricemath_ht_hx::shell_j_x::shell_j2_p, ntu1, r);
#[rustfmt::skip]
two!("Shell j2 ntu1 (dimensionless).", rm_hx_shell_j2_ntu1, rm_hx_shell_j2_ntu1_f32, ricemath_ht_hx::shell_j_x::shell_j2_ntu1, p, r);
#[rustfmt::skip]
two!("Shell j2 correction factor (dimensionless).", rm_hx_shell_j2_correction_factor, rm_hx_shell_j2_correction_factor_f32, ricemath_ht_hx::shell_j_x::shell_j2_correction_factor, p, r);
macro_rules! series {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $k:expr, $($arg:ident),+) => {
        series!(@one $doc, $f64, f64, $core, $k, $($arg),+);
        series!(@one $doc, $f32, f32, $core, $k, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $k:expr, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be null or aligned and valid for one write, with exclusive access.
        /// `detail` must be null or aligned and valid for one struct write, without overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ units: u32, out: *mut $t, detail: *mut RmHxErrorDetail) -> i32 {
            // SAFETY: the caller supplies a null pointer or a valid aligned output.
            let result = unsafe { call(out, $k, &[$(stringify!($arg),)+ "units"], || $core($($arg,)+ units)) };
            // SAFETY: the caller supplies a null detail pointer or a valid aligned one.
            unsafe { finish(result, detail) }
        }
    };
}
macro_rules! pair {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $k:expr, $($arg:ident),+) => {
        pair!(@one $doc, $f64, f64, $core, $k, $($arg),+);
        pair!(@one $doc, $f32, f32, $core, $k, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $k:expr, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be null or aligned and valid for a write of two values, with exclusive access.
        /// `detail` must be null or aligned and valid for one struct write, without overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $t, detail: *mut RmHxErrorDetail) -> i32 {
            // SAFETY: the caller supplies a null pointer or a valid aligned output of two values.
            let result = unsafe { call(out.cast::<[$t; 2]>(), $k, &[$(stringify!($arg)),+], || $core($($arg),+)) };
            // SAFETY: the caller supplies a null detail pointer or a valid aligned one.
            unsafe { finish(result, detail) }
        }
    };
}
/// NTU and effectiveness at the both-mixed maximum.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmHxPeak<T> {
    /// NTU at the maximum.
    pub ntu: T,
    /// Maximum effectiveness.
    pub effectiveness: T,
}
impl<T> From<[T; 2]> for RmHxPeak<T> {
    fn from([ntu, effectiveness]: [T; 2]) -> Self {
        Self { ntu, effectiveness }
    }
}
macro_rules! peak {
    ($doc:literal, $wide:ident, $narrow:ident, $core:path, $arg:ident) => {
        peak!(@one $doc, $wide, f64, $core, $arg);
        peak!(@one $doc, $narrow, f32, $core, $arg);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $arg:ident) => {
        #[doc = $doc]
        /// # Safety
        /// `out` and `detail` must be null or aligned, writable, exclusive and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($arg: $t, out: *mut RmHxPeak<$t>, detail: *mut RmHxErrorDetail) -> i32 {
            // SAFETY: the caller supplies null or aligned, writable, disjoint outputs.
            let result = unsafe { call(out, 1, &[stringify!($arg)], || $core($arg).map(Into::into)) };
            // SAFETY: the caller supplies null or an aligned writable detail.
            unsafe { finish(result, detail) }
        }
    };
}
#[rustfmt::skip]
pair!("P and R of the temperatures; `out` holds two values, P then R (dimensionless).", rm_hx_p_and_r, rm_hx_p_and_r_f32, ricemath_ht_hx::lmtd::p_and_r, 4, t_in, t_out, t_other_in, t_other_out);
#[rustfmt::skip]
arranged!("Mean temperature difference by arrangement code, in the input temperature unit.", rm_hx_mean_temperature_difference, f64, f64, ricemath_ht_hx::lmtd::mean_temperature_difference, 6, t_hot_in, t_hot_out, t_cold_in, t_cold_out);
#[rustfmt::skip]
arranged!("Mean temperature difference by arrangement code, in the input temperature unit.", rm_hx_mean_temperature_difference_f32, f32, f32, ricemath_ht_hx::lmtd::mean_temperature_difference, 6, t_hot_in, t_hot_out, t_cold_in, t_cold_out);
#[rustfmt::skip]
arranged!("UA from the four temperatures and the duty, by arrangement code.", rm_hx_ua_from_temperatures, f64, f64, ricemath_ht_hx::lmtd::ua_from_temperatures, 7, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty);
#[rustfmt::skip]
arranged!("UA from the four temperatures and the duty, by arrangement code.", rm_hx_ua_from_temperatures_f32, f32, f32, ricemath_ht_hx::lmtd::ua_from_temperatures, 7, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty);
#[rustfmt::skip]
series!("Effectiveness of counterflow units in series (dimensionless).", rm_hx_series_counterflow_effectiveness, rm_hx_series_counterflow_effectiveness_f32, ricemath_ht_hx::shell_tube::series_counterflow_effectiveness, 3, unit_effectiveness, cr);
#[rustfmt::skip]
series!("Unit effectiveness of counterflow units in series (dimensionless).", rm_hx_series_counterflow_unit_effectiveness, rm_hx_series_counterflow_unit_effectiveness_f32, ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness, 3, effectiveness, cr);
#[rustfmt::skip]
series!("Effectiveness of parallel-flow units in series (dimensionless).", rm_hx_series_parallel_effectiveness, rm_hx_series_parallel_effectiveness_f32, ricemath_ht_hx::shell_tube::series_parallel_effectiveness, 3, unit_effectiveness, cr);
#[rustfmt::skip]
series!("Unit effectiveness of parallel-flow units in series (dimensionless).", rm_hx_series_parallel_unit_effectiveness, rm_hx_series_parallel_unit_effectiveness_f32, ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness, 3, effectiveness, cr);
#[rustfmt::skip]
pair!("Counterflow temperatures at position z; `out` holds two values, hot then cold.", rm_hx_counterflow_temperatures_at, rm_hx_counterflow_temperatures_at_f32, ricemath_ht_hx::flow::counterflow_temperatures_at, 6, t_hot_in, t_cold_in, c_hot, c_cold, ua, z);
#[rustfmt::skip]
pair!("Parallel-flow temperatures at position z; `out` holds two values, hot then cold.", rm_hx_parallel_flow_temperatures_at, rm_hx_parallel_flow_temperatures_at_f32, ricemath_ht_hx::flow::parallel_flow_temperatures_at, 6, t_hot_in, t_cold_in, c_hot, c_cold, ua, z);
#[rustfmt::skip]
arranged!("NTU by arrangement code (dimensionless).", rm_hx_ntu, f64, f64, ricemath_ht_hx::rating::ntu, 4, effectiveness, cr);
#[rustfmt::skip]
arranged!("NTU by arrangement code (dimensionless).", rm_hx_ntu_f32, f32, f32, ricemath_ht_hx::rating::ntu, 4, effectiveness, cr);
#[rustfmt::skip]
arranged!("UA that gives the duty, by arrangement code, in capacity-rate units.", rm_hx_size_ua, f64, f64, ricemath_ht_hx::rating::size_ua, 7, t_hot_in, t_cold_in, c_hot, c_cold, duty);
#[rustfmt::skip]
arranged!("UA that gives the duty, by arrangement code, in capacity-rate units.", rm_hx_size_ua_f32, f32, f32, ricemath_ht_hx::rating::size_ua, 7, t_hot_in, t_cold_in, c_hot, c_cold, duty);
#[rustfmt::skip]
peak!("Both-mixed peak NTU and effectiveness (dimensionless).", rm_hx_crossflow_both_mixed_peak, rm_hx_crossflow_both_mixed_peak_f32, ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak, cr);
#[rustfmt::skip]
two!("Both-mixed rising-branch NTU (dimensionless).", rm_hx_crossflow_both_mixed_ntu, rm_hx_crossflow_both_mixed_ntu_f32, ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu, effectiveness, cr);
#[rustfmt::skip]
two!("Approximate unmixed effectiveness (dimensionless).", rm_hx_crossflow_unmixed_effectiveness_approx, rm_hx_crossflow_unmixed_effectiveness_approx_f32, ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx, ntu, cr);
#[rustfmt::skip]
arranged!("Correction factor by arrangement (dimensionless).", rm_hx_correction_factor, f64, f64, ricemath_ht_hx::correction::correction_factor, 4, p, r);
#[rustfmt::skip]
arranged!("Correction factor by arrangement (dimensionless).", rm_hx_correction_factor_f32, f32, f32, ricemath_ht_hx::correction::correction_factor, 4, p, r);
#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    use ricemath_ht_hx::{flow, flow_inverse, lmtd};
    macro_rules! check {
        ($t:ty, $export:ident, $core:path, $($arg:expr),+) => {{
            let mut out: $t = -123.0;
            let expected: Result<$t, Error> = $core($($arg),+);
            // SAFETY: out is aligned and valid for one write.
            let code = unsafe { $export($($arg),+, &raw mut out, core::ptr::null_mut()) };
            match expected {
                Ok(value) => {
                    assert_eq!(code, RM_HX_OK);
                    assert_eq!(out.to_bits(), value.to_bits());
                }
                Err(error) => {
                    assert_eq!(code, error_code(&error, &[]));
                    let marker: $t = -123.0;
                    assert_eq!(out.to_bits(), marker.to_bits());
                }
            }
        }};
    }
    macro_rules! status {
        ($t:ty, $want:expr, $value:expr, $export:ident, $($arg:expr),+) => {{
            let mut out: $t = -123.0;
            // SAFETY: out is aligned and valid for one write.
            assert_eq!(unsafe { $export($($arg),+, &raw mut out, core::ptr::null_mut()) }, $want);
            let value: $t = $value;
            assert_eq!(out.to_bits(), value.to_bits());
            assert_eq!(rm_hx_error_kind($want), $want & 255);
        }};
    }
    macro_rules! precision_tests {
        ($name:ident, $t:ty, $cf:ident, $pf:ident, $pc:ident, $ci:ident, $pi:ident, $pci:ident, $lm:ident, $cl:ident, $pl:ident) => {
            mod $name {
                use super::*;
                #[test]
                fn core_bits() {
                    for (ntu, cr) in [(0.0, 0.0), (1.0, 1.0), (2.0, 0.5), (10.0, 0.9)] {
                        check!($t, $cf, flow::counterflow_effectiveness, ntu, cr);
                        check!($t, $pf, flow::parallel_flow_effectiveness, ntu, cr);
                        check!($t, $pc, flow::phase_change_effectiveness, ntu);
                    }
                    for (effectiveness, cr) in [(0.0, 0.0), (0.5, 0.5), (0.9, 1.0)] {
                        check!($t, $ci, flow_inverse::counterflow_ntu, effectiveness, cr);
                        check!($t, $pi, flow_inverse::parallel_flow_ntu, effectiveness, cr);
                        check!($t, $pci, flow_inverse::phase_change_ntu, effectiveness);
                    }
                    for (a, b) in [(7.0, 7.0), (60.0, 20.0)] {
                        check!($t, $lm, lmtd::log_mean_temperature_difference, a, b);
                    }
                    for (hi, ho, ci, co) in [(100.0, 80.0, 20.0, 40.0), (100.0, 100.0, 20.0, 20.0)]
                    {
                        check!($t, $cl, lmtd::counterflow_lmtd, hi, ho, ci, co);
                        check!($t, $pl, lmtd::parallel_flow_lmtd, hi, ho, ci, co);
                    }
                }
                #[test]
                fn errors_and_exact_values() {
                    status!($t, 0, 0.5, $cf, 1.0, 1.0);
                    status!($t, 0, 60.0, $cl, 100.0, 80.0, 20.0, 40.0);
                    status!($t, 257, -123.0, $cf, -1.0, 0.5);
                    status!($t, 513, -123.0, $cf, 1.0, 2.0);
                    status!($t, 2, -123.0, $cl, 100.0, 80.0, 90.0, 40.0);
                    status!($t, 2, -123.0, $ci, 1.0, 1.0);
                    status!($t, 257, -123.0, $lm, <$t>::NAN, 1.0);
                    // SAFETY: null is explicitly permitted by the C boundary.
                    let c = unsafe { $cf(-1.0, 2.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(c, 772);
                    // SAFETY: null is explicitly permitted by the C boundary.
                    let c = unsafe { $pci(0.5, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(c, 516);
                }
            }
        };
    }
    #[rustfmt::skip]
    precision_tests!(double, f64, rm_hx_counterflow_effectiveness, rm_hx_parallel_flow_effectiveness, rm_hx_phase_change_effectiveness, rm_hx_counterflow_ntu, rm_hx_parallel_flow_ntu, rm_hx_phase_change_ntu, rm_hx_log_mean_temperature_difference, rm_hx_counterflow_lmtd, rm_hx_parallel_flow_lmtd);
    #[rustfmt::skip]
    precision_tests!(single, f32, rm_hx_counterflow_effectiveness_f32, rm_hx_parallel_flow_effectiveness_f32, rm_hx_phase_change_effectiveness_f32, rm_hx_counterflow_ntu_f32, rm_hx_parallel_flow_ntu_f32, rm_hx_phase_change_ntu_f32, rm_hx_log_mean_temperature_difference_f32, rm_hx_counterflow_lmtd_f32, rm_hx_parallel_flow_lmtd_f32);
    macro_rules! remaining_tests {
        ($name:ident, $t:ty, $un:ident, $max:ident, $min:ident, $both:ident, $uni:ident, $maxi:ident, $mini:ident, $shell:ident, $shelli:ident, $factor:ident, $maxp:ident, $eff:ident, $rate:ident) => {
            mod $name {
                use super::*;
                use ricemath_ht_hx as hx;
                #[test]
                fn core_bits() {
                    for (ntu, cr) in [(0.5, 0.25), (2.0, 0.75), (10.0, 1.0)] {
                        check!($t, $un, hx::crossflow_unmixed_effectiveness, ntu, cr);
                        check!($t, $max, hx::crossflow_cmax_mixed_effectiveness, ntu, cr);
                        check!($t, $min, hx::crossflow_cmin_mixed_effectiveness, ntu, cr);
                        check!($t, $both, hx::crossflow_both_mixed_effectiveness, ntu, cr);
                        for passes in [1, 2, 4] {
                            check!($t, $shell, hx::shell_tube_effectiveness, ntu, cr, passes);
                        }
                    }
                    let e: $t = hx::crossflow_unmixed_effectiveness(2.0, 0.75).unwrap();
                    check!($t, $uni, hx::crossflow_unmixed_ntu, e, 0.75);
                    let e: $t = hx::crossflow_cmax_mixed_effectiveness(2.0, 0.75).unwrap();
                    check!($t, $maxi, hx::crossflow_cmax_mixed_ntu, e, 0.75);
                    let e: $t = hx::crossflow_cmin_mixed_effectiveness(2.0, 0.75).unwrap();
                    check!($t, $mini, hx::crossflow_cmin_mixed_ntu, e, 0.75);
                    for passes in [1, 2, 4] {
                        let e: $t = hx::shell_tube_effectiveness(2.0, 0.75, passes).unwrap();
                        check!($t, $shelli, hx::shell_tube_ntu, e, 0.75, passes);
                        for (p, r) in [(0.3, 1.5), (0.2, 1.0)] {
                            check!($t, $factor, hx::shell_tube_correction_factor, p, r, passes);
                        }
                        for r in [0.5, 1.0] {
                            check!($t, $maxp, hx::shell_tube_max_p, r, passes);
                        }
                    }
                }
                #[test]
                fn arrangement_bits_and_exact_rating() {
                    for code in 0..=6 {
                        let a = arrangement(code, 2).unwrap();
                        let e: $t = match code {
                            0 => hx::counterflow_effectiveness(2.0, 0.5),
                            1 => hx::parallel_flow_effectiveness(2.0, 0.5),
                            2 => hx::shell_tube_effectiveness(2.0, 0.5, 2),
                            3 => hx::crossflow_unmixed_effectiveness(2.0, 0.5),
                            4 => hx::crossflow_cmax_mixed_effectiveness(2.0, 0.5),
                            5 => hx::crossflow_cmin_mixed_effectiveness(2.0, 0.5),
                            _ => hx::crossflow_both_mixed_effectiveness(2.0, 0.5),
                        }
                        .unwrap();
                        status!($t, 0, e, $eff, code, 2, 2.0, 0.5);
                        let expected: Rating<$t> = hx::rate(a, 100.0, 20.0, 2.0, 3.0, 4.0).unwrap();
                        let mut out: RmHxRating<$t> = RmHxRating {
                            duty: -123.0,
                            t_hot_out: -123.0,
                            t_cold_out: -123.0,
                        };
                        let mut detail = dirty();
                        // SAFETY: both output structs are valid, aligned and disjoint.
                        assert_eq!(
                            // SAFETY: outputs are null or valid, aligned and disjoint.
                            unsafe {
                                $rate(
                                    code,
                                    2,
                                    100.0,
                                    20.0,
                                    2.0,
                                    3.0,
                                    4.0,
                                    &raw mut out,
                                    &raw mut detail,
                                )
                            },
                            0
                        );
                        assert_eq!(out.duty.to_bits(), expected.duty.to_bits());
                        assert_eq!(out.t_hot_out.to_bits(), expected.t_hot_out.to_bits());
                        assert_eq!(out.t_cold_out.to_bits(), expected.t_cold_out.to_bits());
                        assert_eq!(detail, RmHxErrorDetail::ZERO);
                    }
                    let mut out: RmHxRating<$t> = RmHxRating {
                        duty: 0.0,
                        t_hot_out: 0.0,
                        t_cold_out: 0.0,
                    };
                    // SAFETY: out is valid and aligned; detail may be null.
                    assert_eq!(
                        // SAFETY: outputs are null or valid, aligned and disjoint.
                        unsafe {
                            $rate(
                                0,
                                0,
                                100.0,
                                20.0,
                                2.0,
                                2.0,
                                2.0,
                                &raw mut out,
                                core::ptr::null_mut(),
                            )
                        },
                        0
                    );
                    assert_eq!(
                        out,
                        RmHxRating {
                            duty: 80.0,
                            t_hot_out: 60.0,
                            t_cold_out: 60.0
                        }
                    );
                    // Shell passes are ignored for the other six arrangements.
                    for code in [0, 1, 3, 4, 5, 6] {
                        let e: $t =
                            hx::effectiveness(arrangement(code, 0).unwrap(), 2.0, 0.5).unwrap();
                        status!($t, 0, e, $eff, code, 0, 2.0, 0.5);
                    }
                }
                #[test]
                fn errors_and_details() {
                    status!($t, 769, -123.0, $shell, 1.0, 0.5, 0);
                    status!($t, 2, -123.0, $shelli, 1.0, 0.5, 1);
                    status!($t, 257, -123.0, $eff, 9, 1, 1.0, 0.5);
                    let marker: RmHxRating<$t> = RmHxRating {
                        duty: -123.0,
                        t_hot_out: -124.0,
                        t_cold_out: -125.0,
                    };
                    for with_detail in [false, true] {
                        let mut out: $t = -123.0;
                        let mut d = dirty();
                        let q = if with_detail {
                            &raw mut d
                        } else {
                            core::ptr::null_mut()
                        };
                        // SAFETY: out and optional detail are aligned, valid and disjoint.
                        assert_eq!(unsafe { $shell(1.0, 0.5, 0, &raw mut out, q) }, 769);
                        if with_detail {
                            expect(&d, 769, "shell_passes", "must be at least 1");
                        }
                        // SAFETY: out and optional detail are aligned, valid and disjoint.
                        assert_eq!(unsafe { $eff(9, 1, 1.0, 0.5, &raw mut out, q) }, 257);
                        if with_detail {
                            expect(&d, 257, "arrangement", "must be a code 0 to 6");
                        }
                        let scalar_marker: $t = -123.0;
                        assert_eq!(out.to_bits(), scalar_marker.to_bits());
                        // SAFETY: null out is permitted; optional detail is valid.
                        assert_eq!(
                            // SAFETY: outputs are null or valid, aligned and disjoint.
                            unsafe { $shelli(0.5, 0.5, 1, core::ptr::null_mut(), q) },
                            1028
                        );
                        if with_detail {
                            expect(&d, 1028, "out", "the pointer is null");
                        }
                        for (a, cold, hot_capacity, code, field, reason) in [
                            (2, 20.0, 2.0, 513, "shell_passes", "must be at least 1"),
                            (0, 110.0, 2.0, 1025, "t_cold_in", "must be at most t_hot_in"),
                            (
                                0,
                                20.0,
                                0.0,
                                1281,
                                "c_hot",
                                "must be finite and greater than 0",
                            ),
                        ] {
                            let mut out = marker;
                            // SAFETY: out and optional detail are aligned, valid and disjoint.
                            assert_eq!(
                                // SAFETY: outputs are null or valid, aligned and disjoint.
                                unsafe {
                                    $rate(
                                        a,
                                        0,
                                        100.0,
                                        cold,
                                        hot_capacity,
                                        3.0,
                                        4.0,
                                        &raw mut out,
                                        q,
                                    )
                                },
                                code
                            );
                            assert_eq!(out, marker);
                            if with_detail {
                                expect(&d, code, field, reason);
                            }
                        }
                        // SAFETY: null out is permitted; optional detail is valid.
                        assert_eq!(
                            // SAFETY: outputs are null or valid, aligned and disjoint.
                            unsafe {
                                $rate(0, 0, 100.0, 20.0, 2.0, 3.0, 4.0, core::ptr::null_mut(), q)
                            },
                            2052
                        );
                        if with_detail {
                            expect(&d, 2052, "out", "the pointer is null");
                        }
                    }
                }
            }
        };
    }
    #[rustfmt::skip]
    remaining_tests!(remaining_double, f64, rm_hx_crossflow_unmixed_effectiveness, rm_hx_crossflow_cmax_mixed_effectiveness, rm_hx_crossflow_cmin_mixed_effectiveness, rm_hx_crossflow_both_mixed_effectiveness, rm_hx_crossflow_unmixed_ntu, rm_hx_crossflow_cmax_mixed_ntu, rm_hx_crossflow_cmin_mixed_ntu, rm_hx_shell_tube_effectiveness, rm_hx_shell_tube_ntu, rm_hx_shell_tube_correction_factor, rm_hx_shell_tube_max_p, rm_hx_effectiveness, rm_hx_rate);
    #[rustfmt::skip]
    remaining_tests!(remaining_single, f32, rm_hx_crossflow_unmixed_effectiveness_f32, rm_hx_crossflow_cmax_mixed_effectiveness_f32, rm_hx_crossflow_cmin_mixed_effectiveness_f32, rm_hx_crossflow_both_mixed_effectiveness_f32, rm_hx_crossflow_unmixed_ntu_f32, rm_hx_crossflow_cmax_mixed_ntu_f32, rm_hx_crossflow_cmin_mixed_ntu_f32, rm_hx_shell_tube_effectiveness_f32, rm_hx_shell_tube_ntu_f32, rm_hx_shell_tube_correction_factor_f32, rm_hx_shell_tube_max_p_f32, rm_hx_effectiveness_f32, rm_hx_rate_f32);
    fn owned(bytes: &[c_char]) -> String {
        let end = bytes.iter().position(|b| *b == 0).expect("nul at the end");
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
        let raw: Vec<u8> = bytes.iter().take(end).map(|b| b.to_ne_bytes()[0]).collect();
        String::from_utf8(raw).expect("utf8")
    }
    fn dirty() -> RmHxErrorDetail {
        let mut d = RmHxErrorDetail::ZERO;
        d.code = 99;
        d.set = 31;
        d.expected = 7;
        d.field = [0x41; 32];
        d.reason = [0x42; 128];
        d
    }
    fn expect(d: &RmHxErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        assert_eq!(owned(&d.field), field);
        assert_eq!(owned(&d.reason), reason);
    }
    macro_rules! detail_tests {
        ($name:ident, $t:ty, $cf:ident, $ci:ident, $pci:ident, $cl:ident) => {
            mod $name {
                use super::*;
                fn cf(a: $t, b: $t, out: *mut $t, d: *mut RmHxErrorDetail) -> i32 {
                    // SAFETY: each caller passes valid aligned pointers or null.
                    let c = unsafe { $cf(a, b, out, d) };
                    c
                }
                fn ci(a: $t, b: $t, out: *mut $t, d: *mut RmHxErrorDetail) -> i32 {
                    // SAFETY: each caller passes valid aligned pointers or null.
                    let c = unsafe { $ci(a, b, out, d) };
                    c
                }
                fn pci(a: $t, out: *mut $t, d: *mut RmHxErrorDetail) -> i32 {
                    // SAFETY: each caller passes valid aligned pointers or null.
                    let c = unsafe { $pci(a, out, d) };
                    c
                }
                fn cl(v: [$t; 4], out: *mut $t, d: *mut RmHxErrorDetail) -> i32 {
                    // SAFETY: each caller passes valid aligned pointers or null.
                    let c = unsafe { $cl(v[0], v[1], v[2], v[3], out, d) };
                    c
                }
                const NTU: &str = "must be finite and at least 0";
                const CR: &str = "must be finite, at least 0 and at most 1";
                const LM: &str = "end temperature differences must be finite and greater than zero";
                const EFF: &str =
                    "the effectiveness is at or above the largest value of the arrangement";
                #[test]
                fn filled_null_and_cleared() {
                    let marker: $t = -123.0;
                    let mut out = marker;
                    let mut d = dirty();
                    assert_eq!(cf(-1.0, 0.5, &raw mut out, &raw mut d), 257);
                    expect(&d, 257, "ntu", NTU);
                    let mut d = dirty();
                    assert_eq!(cf(1.0, 2.0, &raw mut out, &raw mut d), 513);
                    expect(&d, 513, "cr", CR);
                    let mut d = dirty();
                    assert_eq!(cl([100.0, 80.0, 90.0, 40.0], &raw mut out, &raw mut d), 2);
                    expect(&d, 2, "", LM);
                    let mut d = dirty();
                    assert_eq!(pci(0.5, core::ptr::null_mut(), &raw mut d), 516);
                    expect(&d, 516, "out", "the pointer is null");
                    let mut d = dirty();
                    assert_eq!(ci(1.0, 1.0, &raw mut out, &raw mut d), 2);
                    expect(&d, 2, "", EFF);
                    assert_eq!(out.to_bits(), marker.to_bits());
                    let n = core::ptr::null_mut();
                    assert_eq!(cf(-1.0, 0.5, &raw mut out, n), 257);
                    assert_eq!(cl([100.0, 80.0, 90.0, 40.0], &raw mut out, n), 2);
                    assert_eq!(pci(0.5, core::ptr::null_mut(), n), 516);
                    assert_eq!(out.to_bits(), marker.to_bits());
                    let mut d = dirty();
                    assert_eq!(cf(1.0, 1.0, &raw mut out, &raw mut d), 0);
                    assert_eq!(d, RmHxErrorDetail::ZERO);
                }
                #[test]
                fn threads() {
                    fn job(k: i32) -> (i32, RmHxErrorDetail) {
                        let mut o: $t = 0.0;
                        let mut d = dirty();
                        let p = &raw mut o;
                        let q = &raw mut d;
                        let c = match k {
                            0 => cf(-1.0, 0.5, p, q),
                            1 => cf(1.0, 2.0, p, q),
                            2 => cl([100.0, 80.0, 90.0, 40.0], p, q),
                            _ => pci(0.5, core::ptr::null_mut(), q),
                        };
                        (c, d)
                    }
                    let want = [(257, "ntu"), (513, "cr"), (2, ""), (516, "out")];
                    let handles: Vec<_> = (0..4)
                        .map(|k| {
                            std::thread::spawn(move || {
                                for _ in 0..50 {
                                    let (code, d) = job(k);
                                    let (c, n) =
                                        want.get(usize::try_from(k).unwrap()).copied().unwrap();
                                    assert_eq!((code, d.code), (c, c));
                                    assert_eq!(owned(&d.field), n);
                                }
                            })
                        })
                        .collect();
                    for h in handles {
                        h.join().expect("thread");
                    }
                }
            }
        };
    }
    #[rustfmt::skip]
    detail_tests!(detail_double, f64, rm_hx_counterflow_effectiveness, rm_hx_counterflow_ntu, rm_hx_phase_change_ntu, rm_hx_counterflow_lmtd);
    #[rustfmt::skip]
    detail_tests!(detail_single, f32, rm_hx_counterflow_effectiveness_f32, rm_hx_counterflow_ntu_f32, rm_hx_phase_change_ntu_f32, rm_hx_counterflow_lmtd_f32);
    #[test]
    fn detail_layout() {
        use core::mem::offset_of;
        assert_eq!(size_of::<RmHxErrorDetail>(), 208);
        let o = [
            offset_of!(RmHxErrorDetail, code),
            offset_of!(RmHxErrorDetail, set),
            offset_of!(RmHxErrorDetail, expected),
            offset_of!(RmHxErrorDetail, found),
            offset_of!(RmHxErrorDetail, index),
            offset_of!(RmHxErrorDetail, expected_value),
            offset_of!(RmHxErrorDetail, found_value),
            offset_of!(RmHxErrorDetail, field),
            offset_of!(RmHxErrorDetail, reason),
        ];
        assert_eq!(o, [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
    #[test]
    fn fault_of_cases() {
        let d = fault_of(&Error::NoConvergence { reason: "r" }, &[]).detail();
        expect(&d, 3, "", "r");
        let d = fault_of(
            &Error::InvalidInput {
                name: "x",
                reason: "r",
            },
            &["a"],
        )
        .detail();
        expect(&d, 1, "x", "r");
    }
    #[test]
    fn text_cut() {
        let long = "a".repeat(40);
        for (src, want) in [(&long[..31], 31), (&long[..32], 31), (&long[..40], 31)] {
            let mut buf = [0; 32];
            copy_text(&mut buf, src);
            assert_eq!(owned(&buf).len(), want);
        }
        let mut s = "a".repeat(30);
        s.push('\u{e9}');
        let mut buf = [0; 32];
        copy_text(&mut buf, &s);
        assert_eq!(owned(&buf).len(), 30);
        let mut s = "a".repeat(29);
        s.push('\u{e9}');
        let mut buf = [0; 32];
        copy_text(&mut buf, &s);
        assert_eq!(owned(&buf).len(), 31);
    }
    #[test]
    fn panic_fills_detail() {
        let mut out = 0.0_f64;
        let mut d = dirty();
        // SAFETY: out is valid.
        let r = unsafe {
            call(&raw mut out, 1, &[], || -> Result<f64, Error> {
                panic!("boom")
            })
        };
        // SAFETY: d is valid.
        let c = unsafe { finish(r, &raw mut d) };
        assert_eq!(c, 5);
        expect(&d, 5, "", "the library had an internal error");
    }
    #[test]
    fn codes_and_arrangements() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 3);
        let error = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(error_code(&error, &["a"]), 1);
        assert!(matches!(
            arrangement(7, 1),
            Err(Error::InvalidInput {
                name: "arrangement",
                ..
            })
        ));
        #[rustfmt::skip]
        let expected = [Arrangement::Counterflow, Arrangement::ParallelFlow, Arrangement::ShellTube { shell_passes: 3 }, Arrangement::CrossflowUnmixed, Arrangement::CrossflowCmaxMixed, Arrangement::CrossflowCminMixed, Arrangement::CrossflowBothMixed,         ];
        for (code, value) in (0..=6).zip(expected) {
            assert_eq!(arrangement(code, 3), Ok(value));
        }
    }
    #[test]
    fn strings_and_version() {
        assert_eq!(rm_hx_error_kind(513), 1);
        let names = [
            c"ok",
            c"invalid_input",
            c"no_value",
            c"no_convergence",
            c"null_pointer",
            c"panic",
            c"unknown_error",
        ];
        for (code, name) in (0..=6).zip(names).chain([(99, c"unknown")]) {
            // SAFETY: every name export returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_hx_error_kind_name(code)) }, name);
        }
        // SAFETY: version returns a static nul-terminated string.
        let version = unsafe { CStr::from_ptr(rm_hx_version()) };
        assert_eq!(version.to_bytes(), ricemath_ht_hx::VERSION.as_bytes());
    }
    #[test]
    fn rating_layout_and_conversion() {
        macro_rules! layout {
            ($t:ty, $size:expr, $hot:expr, $cold:expr) => {
                assert_eq!(size_of::<RmHxRating<$t>>(), $size);
                assert_eq!(core::mem::offset_of!(RmHxRating<$t>, duty), 0);
                assert_eq!(core::mem::offset_of!(RmHxRating<$t>, t_hot_out), $hot);
                assert_eq!(core::mem::offset_of!(RmHxRating<$t>, t_cold_out), $cold);
                let r = RmHxRating::from(Rating {
                    duty: 1.0,
                    t_hot_out: 2.0,
                    t_cold_out: 3.0,
                });
                let values: [$t; 3] = [r.duty, r.t_hot_out, r.t_cold_out];
                assert_eq!(
                    values.map(<$t>::to_bits),
                    [1.0, 2.0, 3.0].map(<$t>::to_bits)
                );
            };
        }
        layout!(f64, 24, 8, 16);
        layout!(f32, 12, 4, 8);
    }
}

#[cfg(test)]
mod number_form_tests {
    use super::RmRatio;
    use ricemath_ht_hx::Fraction;

    #[test]
    fn exact_output_must_fit_both_c_fields() {
        assert!(
            RmRatio {
                num: i64::MIN,
                den: -1
            }
            .fraction("ntu", false)
            .is_ok()
        );
        assert!(
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1
            }
            .fraction("ntu", false)
            .is_err()
        );
        assert_eq!(
            RmRatio::from_fraction(Fraction::new(2, 4).unwrap()),
            Ok(RmRatio { num: 1, den: 2 })
        );
        assert!(RmRatio::from_fraction(Fraction::from_int(i128::from(i64::MAX) + 1)).is_err());
        assert!(
            RmRatio::from_fraction(Fraction::new(1, i128::from(i64::MAX) + 1).unwrap()).is_err()
        );
    }
}
