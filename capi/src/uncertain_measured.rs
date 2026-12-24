//! Optional `_u` and `_f32_u` exports: measured calls with plain argument order.
//! Each real input is one `rm_measured`; each output is one `rm_measured_out`. The call
//! runs the `_propagate` export with independent inputs, so both forms share one behavior.
//! Nothing is written to `out` unless the call returns 0.
use super::uncertain::*;
use super::{Fault, RM_HX_NULL_POINTER, RmHxErrorDetail, finish};

/// One measured real input: nominal value and standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
}
/// One measured output: value, standard deviation and note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredOut<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
    /// Note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}
/// Measured form of the rating: one measured output per field.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RatingU<T> {
    /// Heat duty.
    pub duty: MeasuredOut<T>,
    /// Hot outlet temperature.
    pub t_hot_out: MeasuredOut<T>,
    /// Cold outlet temperature.
    pub t_cold_out: MeasuredOut<T>,
}
/// Measured form of the both-mixed peak.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PeakU<T> {
    /// NTU at the maximum.
    pub ntu: MeasuredOut<T>,
    /// Maximum effectiveness.
    pub effectiveness: MeasuredOut<T>,
}

fn null_out(position: i32) -> Fault {
    Fault {
        code: RM_HX_NULL_POINTER + 256 * (position + 1),
        field: "out",
        reason: "the pointer is null",
    }
}

/// Copies the outputs of a successful call to `out`.
unsafe fn put<T: Copy, O>(out: *mut O, ov: &[T], os: &[T], on: &[i32]) {
    let dst = out.cast::<MeasuredOut<T>>();
    for (k, ((a, b), c)) in ov.iter().zip(os.iter()).zip(on.iter()).enumerate() {
        // SAFETY: the caller guarantees that `out` holds one measured output per entry.
        unsafe {
            dst.wrapping_add(k).write(MeasuredOut {
                value: *a,
                std_dev: *b,
                note: *c,
            });
        }
    }
}

macro_rules! meas {
    (@fn $kind:ident, $doc:literal, $name:ident, $t:ty, $prop:ident, $ow:ident, $m:literal, $pos:literal,
     [$($r:ident),+]) => {
        meas!(@sig $kind, $doc, $name, $t, $prop, $ow, $m, $pos, [$($r),+]);
    };
    (@sig plain, $doc:literal, $name:ident, $t:ty, $prop:ident, $ow:ident, $m:literal, $pos:literal,
     [$($r:ident),+]) => {
        #[doc = concat!("Measured call of `", $doc, "`: plain argument order, one measured number per real input.")]
        /// `out` holds the measured outputs; it is written only when the status is 0.
        /// # Safety
        /// `out` is null or aligned and writable; `detail` is null or aligned and writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($r: Measured<$t>,)+ out: *mut $ow<$t>,
            detail: *mut RmHxErrorDetail) -> i32 {
            meas!(@body $t, $m, $pos, out, detail, [$($r),+], |v: &[$t], s: &[$t], ov: &mut [$t], os: &mut [$t], on: &mut [i32]| {
                // SAFETY: the arrays have the counts that the propagate export reads and writes.
                unsafe { $prop(v.as_ptr(), s.as_ptr(), core::ptr::null(), ov.as_mut_ptr(), os.as_mut_ptr(),
                    on.as_mut_ptr(), core::ptr::null_mut(), detail) }
            })
        }
    };
    (@sig tail, $doc:literal, $name:ident, $t:ty, $prop:ident, $ow:ident, $m:literal, $pos:literal,
     [$($r:ident),+]) => {
        #[doc = concat!("Measured call of `", $doc, "`: plain argument order, one measured number per real input.")]
        /// `out` holds the measured outputs; it is written only when the status is 0.
        /// # Safety
        /// `out` is null or aligned and writable; `detail` is null or aligned and writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($r: Measured<$t>,)+ count: u32, out: *mut $ow<$t>,
            detail: *mut RmHxErrorDetail) -> i32 {
            meas!(@body $t, $m, $pos, out, detail, [$($r),+], |v: &[$t], s: &[$t], ov: &mut [$t], os: &mut [$t], on: &mut [i32]| {
                // SAFETY: the arrays have the counts that the propagate export reads and writes.
                unsafe { $prop(v.as_ptr(), s.as_ptr(), core::ptr::null(), count, ov.as_mut_ptr(), os.as_mut_ptr(),
                    on.as_mut_ptr(), core::ptr::null_mut(), detail) }
            })
        }
    };
    (@sig arr, $doc:literal, $name:ident, $t:ty, $prop:ident, $ow:ident, $m:literal, $pos:literal,
     [$($r:ident),+]) => {
        #[doc = concat!("Measured call of `", $doc, "`: plain argument order, one measured number per real input.")]
        /// `out` holds the measured outputs; it is written only when the status is 0.
        /// # Safety
        /// `out` is null or aligned and writable; `detail` is null or aligned and writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(arrangement: i32, shell_passes: u32, $($r: Measured<$t>,)+
            out: *mut $ow<$t>, detail: *mut RmHxErrorDetail) -> i32 {
            meas!(@body $t, $m, $pos, out, detail, [$($r),+], |v: &[$t], s: &[$t], ov: &mut [$t], os: &mut [$t], on: &mut [i32]| {
                // SAFETY: the arrays have the counts that the propagate export reads and writes.
                unsafe { $prop(arrangement, shell_passes, v.as_ptr(), s.as_ptr(), core::ptr::null(),
                    ov.as_mut_ptr(), os.as_mut_ptr(), on.as_mut_ptr(), core::ptr::null_mut(), detail) }
            })
        }
    };
    (@body $t:ty, $m:literal, $pos:literal, $out:ident, $detail:ident, [$($r:ident),+], $call:expr) => {{
        if $out.is_null() {
            // SAFETY: `detail` is null or valid for one write.
            return unsafe { finish(Err(null_out($pos)), $detail) };
        }
        let v = [$($r.value),+];
        let s = [$($r.std_dev),+];
        let mut ov = [0.0 as $t; $m];
        let mut os = [0.0 as $t; $m];
        let mut on = [0_i32; $m];
        let code = $call(&v, &s, &mut ov, &mut os, &mut on);
        if code == 0 {
            // SAFETY: the caller guarantees `out` holds one measured output per entry.
            unsafe { put($out, &ov, &os, &on) };
        }
        code
    }};
    ($kind:ident, $doc:literal, $n64:ident, $n32:ident, $p64:ident, $p32:ident, $ow:ident, $m:literal,
     $pos:literal, [$($r:ident),+]) => {
        meas!(@fn $kind, $doc, $n64, f64, $p64, $ow, $m, $pos, [$($r),+]);
        meas!(@fn $kind, $doc, $n32, f32, $p32, $ow, $m, $pos, [$($r),+]);
    };
}
