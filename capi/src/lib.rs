//! Thin C boundary over `ricemath-ht-hx`, with no formulas or state.
//! Codes are kind + 256 * (argument position + 1); success is zero.
//! Null outputs are rejected first; errors leave outputs unchanged.
//! Names and version point to static nul-terminated strings.
#![cfg_attr(not(feature = "std"), no_std)]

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

/// Returns the static nul-terminated core version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_hx_version() -> *const c_char {
    static VERSION: [u8; ricemath_ht_hx::VERSION.len() + 1] = const {
        let mut buffer = [0; ricemath_ht_hx::VERSION.len() + 1];
        let mut source = ricemath_ht_hx::VERSION.as_bytes();
        let mut destination = buffer.as_mut_slice();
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
) -> i32 {
    if out.is_null() {
        return RM_HX_NULL_POINTER + 256 * (k_out + 1);
    }
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => return RM_HX_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: the caller guarantees alignment and validity for one write; null was checked above.
            unsafe {
                out.write(value);
            }
            RM_HX_OK
        }
        Err(e) => error_code(&e, inputs),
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $t) -> i32 {
            // SAFETY: the caller supplies a null pointer or a valid aligned output.
            unsafe { call(out, $k, &[$(stringify!($arg)),+], || $core($($arg),+)) }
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
two!(
    "Counterflow effectiveness (dimensionless).",
    rm_hx_counterflow_effectiveness,
    rm_hx_counterflow_effectiveness_f32,
    ricemath_ht_hx::flow::counterflow_effectiveness,
    ntu,
    cr
);
two!(
    "Parallel-flow effectiveness (dimensionless).",
    rm_hx_parallel_flow_effectiveness,
    rm_hx_parallel_flow_effectiveness_f32,
    ricemath_ht_hx::flow::parallel_flow_effectiveness,
    ntu,
    cr
);
one!(
    "Phase-change effectiveness (dimensionless).",
    rm_hx_phase_change_effectiveness,
    rm_hx_phase_change_effectiveness_f32,
    ricemath_ht_hx::flow::phase_change_effectiveness,
    ntu
);
two!(
    "Counterflow NTU (dimensionless).",
    rm_hx_counterflow_ntu,
    rm_hx_counterflow_ntu_f32,
    ricemath_ht_hx::flow_inverse::counterflow_ntu,
    effectiveness,
    cr
);
two!(
    "Parallel-flow NTU (dimensionless).",
    rm_hx_parallel_flow_ntu,
    rm_hx_parallel_flow_ntu_f32,
    ricemath_ht_hx::flow_inverse::parallel_flow_ntu,
    effectiveness,
    cr
);
one!(
    "Phase-change NTU (dimensionless).",
    rm_hx_phase_change_ntu,
    rm_hx_phase_change_ntu_f32,
    ricemath_ht_hx::flow_inverse::phase_change_ntu,
    effectiveness
);
two!(
    "Log mean temperature difference in the input temperature unit.",
    rm_hx_log_mean_temperature_difference,
    rm_hx_log_mean_temperature_difference_f32,
    ricemath_ht_hx::lmtd::log_mean_temperature_difference,
    dt_a,
    dt_b
);
four!(
    "Counterflow LMTD in the input temperature unit.",
    rm_hx_counterflow_lmtd,
    rm_hx_counterflow_lmtd_f32,
    ricemath_ht_hx::lmtd::counterflow_lmtd,
    t_hot_in,
    t_hot_out,
    t_cold_in,
    t_cold_out
);
four!(
    "Parallel-flow LMTD in the input temperature unit.",
    rm_hx_parallel_flow_lmtd,
    rm_hx_parallel_flow_lmtd_f32,
    ricemath_ht_hx::lmtd::parallel_flow_lmtd,
    t_hot_in,
    t_hot_out,
    t_cold_in,
    t_cold_out
);

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! check {
                    ($t:ty, $export:ident, $core:path, $($arg:expr),+) => {{
                        let mut out: $t = -123.0;
                        let expected = $core($($arg),+);
                        // SAFETY: out is aligned and valid for one write.
                        let code = unsafe { $export($($arg),+, &raw mut out) };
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
                            assert_eq!(unsafe { $export($($arg),+, &raw mut out) }, $want);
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
                        check!(
                            $t,
                            $cf,
                            ricemath_ht_hx::flow::counterflow_effectiveness,
                            ntu,
                            cr
                        );
                        check!(
                            $t,
                            $pf,
                            ricemath_ht_hx::flow::parallel_flow_effectiveness,
                            ntu,
                            cr
                        );
                        check!(
                            $t,
                            $pc,
                            ricemath_ht_hx::flow::phase_change_effectiveness,
                            ntu
                        );
                    }
                    for (effectiveness, cr) in [(0.0, 0.0), (0.5, 0.5), (0.9, 1.0)] {
                        check!(
                            $t,
                            $ci,
                            ricemath_ht_hx::flow_inverse::counterflow_ntu,
                            effectiveness,
                            cr
                        );
                        check!(
                            $t,
                            $pi,
                            ricemath_ht_hx::flow_inverse::parallel_flow_ntu,
                            effectiveness,
                            cr
                        );
                        check!(
                            $t,
                            $pci,
                            ricemath_ht_hx::flow_inverse::phase_change_ntu,
                            effectiveness
                        );
                    }
                    for (a, b) in [(7.0, 7.0), (60.0, 20.0)] {
                        check!(
                            $t,
                            $lm,
                            ricemath_ht_hx::lmtd::log_mean_temperature_difference,
                            a,
                            b
                        );
                    }
                    for (hi, ho, ci, co) in [(100.0, 80.0, 20.0, 40.0), (100.0, 100.0, 20.0, 20.0)]
                    {
                        check!(
                            $t,
                            $cl,
                            ricemath_ht_hx::lmtd::counterflow_lmtd,
                            hi,
                            ho,
                            ci,
                            co
                        );
                        check!(
                            $t,
                            $pl,
                            ricemath_ht_hx::lmtd::parallel_flow_lmtd,
                            hi,
                            ho,
                            ci,
                            co
                        );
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
                    assert_eq!(unsafe { $cf(-1.0, 2.0, core::ptr::null_mut()) }, 772);
                    // SAFETY: null is explicitly permitted by the C boundary.
                    assert_eq!(unsafe { $pci(0.5, core::ptr::null_mut()) }, 516);
                }
            }
        };
    }
    precision_tests!(
        double,
        f64,
        rm_hx_counterflow_effectiveness,
        rm_hx_parallel_flow_effectiveness,
        rm_hx_phase_change_effectiveness,
        rm_hx_counterflow_ntu,
        rm_hx_parallel_flow_ntu,
        rm_hx_phase_change_ntu,
        rm_hx_log_mean_temperature_difference,
        rm_hx_counterflow_lmtd,
        rm_hx_parallel_flow_lmtd
    );
    precision_tests!(
        single,
        f32,
        rm_hx_counterflow_effectiveness_f32,
        rm_hx_parallel_flow_effectiveness_f32,
        rm_hx_phase_change_effectiveness_f32,
        rm_hx_counterflow_ntu_f32,
        rm_hx_parallel_flow_ntu_f32,
        rm_hx_phase_change_ntu_f32,
        rm_hx_log_mean_temperature_difference_f32,
        rm_hx_counterflow_lmtd_f32,
        rm_hx_parallel_flow_lmtd_f32
    );

    #[test]
    fn codes_and_arrangements() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 3);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "x",
                    reason: "r"
                },
                &["a"]
            ),
            1
        );
        assert!(matches!(
            arrangement(7, 1),
            Err(Error::InvalidInput {
                name: "arrangement",
                ..
            })
        ));
        let expected = [
            Arrangement::Counterflow,
            Arrangement::ParallelFlow,
            Arrangement::ShellTube { shell_passes: 3 },
            Arrangement::CrossflowUnmixed,
            Arrangement::CrossflowCmaxMixed,
            Arrangement::CrossflowCminMixed,
            Arrangement::CrossflowBothMixed,
        ];
        for (code, value) in (0..=6).zip(expected) {
            assert_eq!(arrangement(code, 3), Ok(value));
        }
    }

    #[test]
    fn strings_and_version() {
        assert_eq!(rm_hx_error_kind(513), 1);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"no_convergence"),
            (4, c"null_pointer"),
            (5, c"panic"),
            (6, c"unknown_error"),
            (99, c"unknown"),
        ] {
            // SAFETY: every name export returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_hx_error_kind_name(code)) }, name);
        }
        // SAFETY: version returns a static nul-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_hx_version()) }.to_bytes(),
            ricemath_ht_hx::VERSION.as_bytes()
        );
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
                assert_eq!(
                    r,
                    RmHxRating::<$t> {
                        duty: 1.0,
                        t_hot_out: 2.0,
                        t_cold_out: 3.0
                    }
                );
            };
        }
        layout!(f64, 24, 8, 16);
        layout!(f32, 12, 4, 8);
    }
}
