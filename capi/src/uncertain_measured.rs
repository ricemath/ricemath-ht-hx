//! Optional `_u` and `_f32_u` exports: measured calls with plain argument order.
//! Each real input is one `rm_measured`; each output is one `rm_measured_out`. The call
//! runs the `_propagate` export with independent inputs, so both forms share one behavior.
//! Nothing is written to `out` unless the call returns 0.
use super::uncertain;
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
                unsafe { uncertain::$prop(v.as_ptr(), s.as_ptr(), core::ptr::null(), ov.as_mut_ptr(), os.as_mut_ptr(),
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
                unsafe { uncertain::$prop(v.as_ptr(), s.as_ptr(), core::ptr::null(), count, ov.as_mut_ptr(), os.as_mut_ptr(),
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
                unsafe { uncertain::$prop(arrangement, shell_passes, v.as_ptr(), s.as_ptr(), core::ptr::null(),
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
        let mut ov = [<$t as Default>::default(); $m];
        let mut os = [<$t as Default>::default(); $m];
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
#[rustfmt::skip]
meas!(arr, "correction_factor", rm_ht_hx_correction_factor_u, rm_ht_hx_correction_factor_f32_u, rm_hx_correction_factor_propagate, rm_hx_correction_factor_propagate_f32, MeasuredOut, 1, 4, [p, r]);
#[rustfmt::skip]
meas!(plain, "counterflow_effectiveness", rm_ht_hx_counterflow_effectiveness_u, rm_ht_hx_counterflow_effectiveness_f32_u, rm_hx_counterflow_effectiveness_propagate, rm_hx_counterflow_effectiveness_propagate_f32, MeasuredOut, 1, 2, [ntu, cr]);
#[rustfmt::skip]
meas!(plain, "counterflow_lmtd", rm_ht_hx_counterflow_lmtd_u, rm_ht_hx_counterflow_lmtd_f32_u, rm_hx_counterflow_lmtd_propagate, rm_hx_counterflow_lmtd_propagate_f32, MeasuredOut, 1, 4, [t_hot_in, t_hot_out, t_cold_in, t_cold_out]);
#[rustfmt::skip]
meas!(plain, "counterflow_ntu", rm_ht_hx_counterflow_ntu_u, rm_ht_hx_counterflow_ntu_f32_u, rm_hx_counterflow_ntu_propagate, rm_hx_counterflow_ntu_propagate_f32, MeasuredOut, 1, 2, [effectiveness, cr]);
#[rustfmt::skip]
meas!(plain, "counterflow_temperatures_at", rm_ht_hx_counterflow_temperatures_at_u, rm_ht_hx_counterflow_temperatures_at_f32_u, rm_hx_counterflow_temperatures_at_propagate, rm_hx_counterflow_temperatures_at_propagate_f32, MeasuredOut, 2, 6, [t_hot_in, t_cold_in, c_hot, c_cold, ua, z]);
#[rustfmt::skip]
meas!(plain, "crossflow_both_mixed_correction_factor", rm_ht_hx_crossflow_both_mixed_correction_factor_u, rm_ht_hx_crossflow_both_mixed_correction_factor_f32_u, rm_hx_crossflow_both_mixed_correction_factor_propagate, rm_hx_crossflow_both_mixed_correction_factor_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "crossflow_both_mixed_effectiveness", rm_ht_hx_crossflow_both_mixed_effectiveness_u, rm_ht_hx_crossflow_both_mixed_effectiveness_f32_u, rm_hx_crossflow_both_mixed_effectiveness_propagate, rm_hx_crossflow_both_mixed_effectiveness_propagate_f32, MeasuredOut, 1, 2, [ntu, cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_both_mixed_ntu", rm_ht_hx_crossflow_both_mixed_ntu_u, rm_ht_hx_crossflow_both_mixed_ntu_f32_u, rm_hx_crossflow_both_mixed_ntu_propagate, rm_hx_crossflow_both_mixed_ntu_propagate_f32, MeasuredOut, 1, 2, [effectiveness, cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_both_mixed_peak", rm_ht_hx_crossflow_both_mixed_peak_u, rm_ht_hx_crossflow_both_mixed_peak_f32_u, rm_hx_crossflow_both_mixed_peak_propagate, rm_hx_crossflow_both_mixed_peak_propagate_f32, PeakU, 2, 1, [cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_cmax_mixed_effectiveness", rm_ht_hx_crossflow_cmax_mixed_effectiveness_u, rm_ht_hx_crossflow_cmax_mixed_effectiveness_f32_u, rm_hx_crossflow_cmax_mixed_effectiveness_propagate, rm_hx_crossflow_cmax_mixed_effectiveness_propagate_f32, MeasuredOut, 1, 2, [ntu, cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_cmax_mixed_ntu", rm_ht_hx_crossflow_cmax_mixed_ntu_u, rm_ht_hx_crossflow_cmax_mixed_ntu_f32_u, rm_hx_crossflow_cmax_mixed_ntu_propagate, rm_hx_crossflow_cmax_mixed_ntu_propagate_f32, MeasuredOut, 1, 2, [effectiveness, cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_cmin_mixed_effectiveness", rm_ht_hx_crossflow_cmin_mixed_effectiveness_u, rm_ht_hx_crossflow_cmin_mixed_effectiveness_f32_u, rm_hx_crossflow_cmin_mixed_effectiveness_propagate, rm_hx_crossflow_cmin_mixed_effectiveness_propagate_f32, MeasuredOut, 1, 2, [ntu, cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_cmin_mixed_ntu", rm_ht_hx_crossflow_cmin_mixed_ntu_u, rm_ht_hx_crossflow_cmin_mixed_ntu_f32_u, rm_hx_crossflow_cmin_mixed_ntu_propagate, rm_hx_crossflow_cmin_mixed_ntu_propagate_f32, MeasuredOut, 1, 2, [effectiveness, cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_unmixed_effectiveness", rm_ht_hx_crossflow_unmixed_effectiveness_u, rm_ht_hx_crossflow_unmixed_effectiveness_f32_u, rm_hx_crossflow_unmixed_effectiveness_propagate, rm_hx_crossflow_unmixed_effectiveness_propagate_f32, MeasuredOut, 1, 2, [ntu, cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_unmixed_effectiveness_approx", rm_ht_hx_crossflow_unmixed_effectiveness_approx_u, rm_ht_hx_crossflow_unmixed_effectiveness_approx_f32_u, rm_hx_crossflow_unmixed_effectiveness_approx_propagate, rm_hx_crossflow_unmixed_effectiveness_approx_propagate_f32, MeasuredOut, 1, 2, [ntu, cr]);
#[rustfmt::skip]
meas!(plain, "crossflow_unmixed_ntu", rm_ht_hx_crossflow_unmixed_ntu_u, rm_ht_hx_crossflow_unmixed_ntu_f32_u, rm_hx_crossflow_unmixed_ntu_propagate, rm_hx_crossflow_unmixed_ntu_propagate_f32, MeasuredOut, 1, 2, [effectiveness, cr]);
#[rustfmt::skip]
meas!(arr, "effectiveness", rm_ht_hx_effectiveness_u, rm_ht_hx_effectiveness_f32_u, rm_hx_effectiveness_propagate, rm_hx_effectiveness_propagate_f32, MeasuredOut, 1, 4, [ntu, cr]);
#[rustfmt::skip]
meas!(plain, "log_mean_temperature_difference", rm_ht_hx_log_mean_temperature_difference_u, rm_ht_hx_log_mean_temperature_difference_f32_u, rm_hx_log_mean_temperature_difference_propagate, rm_hx_log_mean_temperature_difference_propagate_f32, MeasuredOut, 1, 2, [dt_a, dt_b]);
#[rustfmt::skip]
meas!(arr, "mean_temperature_difference", rm_ht_hx_mean_temperature_difference_u, rm_ht_hx_mean_temperature_difference_f32_u, rm_hx_mean_temperature_difference_propagate, rm_hx_mean_temperature_difference_propagate_f32, MeasuredOut, 1, 6, [t_hot_in, t_hot_out, t_cold_in, t_cold_out]);
#[rustfmt::skip]
meas!(arr, "ntu", rm_ht_hx_ntu_u, rm_ht_hx_ntu_f32_u, rm_hx_ntu_propagate, rm_hx_ntu_propagate_f32, MeasuredOut, 1, 4, [effectiveness, cr]);
#[rustfmt::skip]
meas!(plain, "p_and_r", rm_ht_hx_p_and_r_u, rm_ht_hx_p_and_r_f32_u, rm_hx_p_and_r_propagate, rm_hx_p_and_r_propagate_f32, MeasuredOut, 2, 4, [t_in, t_out, t_other_in, t_other_out]);
#[rustfmt::skip]
meas!(plain, "parallel_flow_effectiveness", rm_ht_hx_parallel_flow_effectiveness_u, rm_ht_hx_parallel_flow_effectiveness_f32_u, rm_hx_parallel_flow_effectiveness_propagate, rm_hx_parallel_flow_effectiveness_propagate_f32, MeasuredOut, 1, 2, [ntu, cr]);
#[rustfmt::skip]
meas!(plain, "parallel_flow_lmtd", rm_ht_hx_parallel_flow_lmtd_u, rm_ht_hx_parallel_flow_lmtd_f32_u, rm_hx_parallel_flow_lmtd_propagate, rm_hx_parallel_flow_lmtd_propagate_f32, MeasuredOut, 1, 4, [t_hot_in, t_hot_out, t_cold_in, t_cold_out]);
#[rustfmt::skip]
meas!(plain, "parallel_flow_ntu", rm_ht_hx_parallel_flow_ntu_u, rm_ht_hx_parallel_flow_ntu_f32_u, rm_hx_parallel_flow_ntu_propagate, rm_hx_parallel_flow_ntu_propagate_f32, MeasuredOut, 1, 2, [effectiveness, cr]);
#[rustfmt::skip]
meas!(plain, "parallel_flow_temperatures_at", rm_ht_hx_parallel_flow_temperatures_at_u, rm_ht_hx_parallel_flow_temperatures_at_f32_u, rm_hx_parallel_flow_temperatures_at_propagate, rm_hx_parallel_flow_temperatures_at_propagate_f32, MeasuredOut, 2, 6, [t_hot_in, t_cold_in, c_hot, c_cold, ua, z]);
#[rustfmt::skip]
meas!(plain, "phase_change_effectiveness", rm_ht_hx_phase_change_effectiveness_u, rm_ht_hx_phase_change_effectiveness_f32_u, rm_hx_phase_change_effectiveness_propagate, rm_hx_phase_change_effectiveness_propagate_f32, MeasuredOut, 1, 1, [ntu]);
#[rustfmt::skip]
meas!(plain, "phase_change_ntu", rm_ht_hx_phase_change_ntu_u, rm_ht_hx_phase_change_ntu_f32_u, rm_hx_phase_change_ntu_propagate, rm_hx_phase_change_ntu_propagate_f32, MeasuredOut, 1, 1, [effectiveness]);
#[rustfmt::skip]
meas!(arr, "rate", rm_ht_hx_rate_u, rm_ht_hx_rate_f32_u, rm_hx_rate_propagate, rm_hx_rate_propagate_f32, RatingU, 3, 7, [t_hot_in, t_cold_in, c_hot, c_cold, ua]);
#[rustfmt::skip]
meas!(tail, "series_counterflow_effectiveness", rm_ht_hx_series_counterflow_effectiveness_u, rm_ht_hx_series_counterflow_effectiveness_f32_u, rm_hx_series_counterflow_effectiveness_propagate, rm_hx_series_counterflow_effectiveness_propagate_f32, MeasuredOut, 1, 3, [unit_effectiveness, cr]);
#[rustfmt::skip]
meas!(tail, "series_counterflow_unit_effectiveness", rm_ht_hx_series_counterflow_unit_effectiveness_u, rm_ht_hx_series_counterflow_unit_effectiveness_f32_u, rm_hx_series_counterflow_unit_effectiveness_propagate, rm_hx_series_counterflow_unit_effectiveness_propagate_f32, MeasuredOut, 1, 3, [effectiveness, cr]);
#[rustfmt::skip]
meas!(tail, "series_parallel_effectiveness", rm_ht_hx_series_parallel_effectiveness_u, rm_ht_hx_series_parallel_effectiveness_f32_u, rm_hx_series_parallel_effectiveness_propagate, rm_hx_series_parallel_effectiveness_propagate_f32, MeasuredOut, 1, 3, [unit_effectiveness, cr]);
#[rustfmt::skip]
meas!(tail, "series_parallel_unit_effectiveness", rm_ht_hx_series_parallel_unit_effectiveness_u, rm_ht_hx_series_parallel_unit_effectiveness_f32_u, rm_hx_series_parallel_unit_effectiveness_propagate, rm_hx_series_parallel_unit_effectiveness_propagate_f32, MeasuredOut, 1, 3, [effectiveness, cr]);
#[rustfmt::skip]
meas!(plain, "shell_f_correction_factor", rm_ht_hx_shell_f_correction_factor_u, rm_ht_hx_shell_f_correction_factor_f32_u, rm_hx_shell_f_correction_factor_propagate, rm_hx_shell_f_correction_factor_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "shell_f_ntu1", rm_ht_hx_shell_f_ntu1_u, rm_ht_hx_shell_f_ntu1_f32_u, rm_hx_shell_f_ntu1_propagate, rm_hx_shell_f_ntu1_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "shell_f_p", rm_ht_hx_shell_f_p_u, rm_ht_hx_shell_f_p_f32_u, rm_hx_shell_f_p_propagate, rm_hx_shell_f_p_propagate_f32, MeasuredOut, 1, 2, [ntu1, r]);
#[rustfmt::skip]
meas!(plain, "shell_j2_correction_factor", rm_ht_hx_shell_j2_correction_factor_u, rm_ht_hx_shell_j2_correction_factor_f32_u, rm_hx_shell_j2_correction_factor_propagate, rm_hx_shell_j2_correction_factor_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "shell_j2_ntu1", rm_ht_hx_shell_j2_ntu1_u, rm_ht_hx_shell_j2_ntu1_f32_u, rm_hx_shell_j2_ntu1_propagate, rm_hx_shell_j2_ntu1_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "shell_j2_p", rm_ht_hx_shell_j2_p_u, rm_ht_hx_shell_j2_p_f32_u, rm_hx_shell_j2_p_propagate, rm_hx_shell_j2_p_propagate_f32, MeasuredOut, 1, 2, [ntu1, r]);
#[rustfmt::skip]
meas!(plain, "shell_j_correction_factor", rm_ht_hx_shell_j_correction_factor_u, rm_ht_hx_shell_j_correction_factor_f32_u, rm_hx_shell_j_correction_factor_propagate, rm_hx_shell_j_correction_factor_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "shell_j_ntu1", rm_ht_hx_shell_j_ntu1_u, rm_ht_hx_shell_j_ntu1_f32_u, rm_hx_shell_j_ntu1_propagate, rm_hx_shell_j_ntu1_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "shell_j_p", rm_ht_hx_shell_j_p_u, rm_ht_hx_shell_j_p_f32_u, rm_hx_shell_j_p_propagate, rm_hx_shell_j_p_propagate_f32, MeasuredOut, 1, 2, [ntu1, r]);
#[rustfmt::skip]
meas!(tail, "shell_tube_correction_factor", rm_ht_hx_shell_tube_correction_factor_u, rm_ht_hx_shell_tube_correction_factor_f32_u, rm_hx_shell_tube_correction_factor_propagate, rm_hx_shell_tube_correction_factor_propagate_f32, MeasuredOut, 1, 3, [p, r]);
#[rustfmt::skip]
meas!(tail, "shell_tube_effectiveness", rm_ht_hx_shell_tube_effectiveness_u, rm_ht_hx_shell_tube_effectiveness_f32_u, rm_hx_shell_tube_effectiveness_propagate, rm_hx_shell_tube_effectiveness_propagate_f32, MeasuredOut, 1, 3, [ntu, cr]);
#[rustfmt::skip]
meas!(tail, "shell_tube_max_p", rm_ht_hx_shell_tube_max_p_u, rm_ht_hx_shell_tube_max_p_f32_u, rm_hx_shell_tube_max_p_propagate, rm_hx_shell_tube_max_p_propagate_f32, MeasuredOut, 1, 2, [r]);
#[rustfmt::skip]
meas!(tail, "shell_tube_ntu", rm_ht_hx_shell_tube_ntu_u, rm_ht_hx_shell_tube_ntu_f32_u, rm_hx_shell_tube_ntu_propagate, rm_hx_shell_tube_ntu_propagate_f32, MeasuredOut, 1, 3, [effectiveness, cr]);
#[rustfmt::skip]
meas!(plain, "shell_x_correction_factor", rm_ht_hx_shell_x_correction_factor_u, rm_ht_hx_shell_x_correction_factor_f32_u, rm_hx_shell_x_correction_factor_propagate, rm_hx_shell_x_correction_factor_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "shell_x_ntu1", rm_ht_hx_shell_x_ntu1_u, rm_ht_hx_shell_x_ntu1_f32_u, rm_hx_shell_x_ntu1_propagate, rm_hx_shell_x_ntu1_propagate_f32, MeasuredOut, 1, 2, [p, r]);
#[rustfmt::skip]
meas!(plain, "shell_x_p", rm_ht_hx_shell_x_p_u, rm_ht_hx_shell_x_p_f32_u, rm_hx_shell_x_p_propagate, rm_hx_shell_x_p_propagate_f32, MeasuredOut, 1, 2, [ntu1, r]);
#[rustfmt::skip]
meas!(arr, "size_ua", rm_ht_hx_size_ua_u, rm_ht_hx_size_ua_f32_u, rm_hx_size_ua_propagate, rm_hx_size_ua_propagate_f32, MeasuredOut, 1, 7, [t_hot_in, t_cold_in, c_hot, c_cold, duty]);
#[rustfmt::skip]
meas!(arr, "ua_from_temperatures", rm_ht_hx_ua_from_temperatures_u, rm_ht_hx_ua_from_temperatures_f32_u, rm_hx_ua_from_temperatures_propagate, rm_hx_ua_from_temperatures_propagate_f32, MeasuredOut, 1, 7, [t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty]);
