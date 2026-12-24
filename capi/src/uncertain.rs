//! Optional `_propagate` exports: correlated propagation with the full gradient.
//! C order: non-real leading arguments, `value`, `std_dev`, `corr`, non-real trailing argument,
//! then `out_value`, `out_std_dev`, `out_note`, `out_grad` and `detail`.
//! Nothing is written unless the whole call succeeds.
use super::{
    Fault, RM_HT_HX_NOTE_NEAR_LIMIT, RM_HT_HX_NOTE_UNAVAILABLE, RM_HX_INVALID_INPUT,
    RM_HX_NO_VALUE, RM_HX_NULL_POINTER, RM_HX_PANIC, RmHxErrorDetail, fault_of, finish,
};
use core::slice;
use ricemath_ht_hx::Float;
use ricemath_ht_hx::uncertain::{Propagated, Unavailable, UncertainError};

type Out<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

fn null(position: i32, field: &'static str) -> Fault {
    Fault {
        code: RM_HX_NULL_POINTER + 256 * (position + 1),
        field,
        reason: "the pointer is null",
    }
}

fn position(names: &[&str], name: &str) -> i32 {
    names
        .iter()
        .position(|n| *n == name)
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .unwrap_or(0)
}

fn fault_of_uncertain(e: &UncertainError, all: &[&str], reals: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: RM_HX_INVALID_INPUT + position(reals, input),
            field: "std_dev",
            reason: "std_dev must be finite and not negative",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_HX_INVALID_INPUT,
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_HX_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => fault_of(p, all),
        _ => Fault {
            code: super::RM_HX_UNKNOWN_ERROR,
            field: "",
            reason: "unknown uncertain error",
        },
    }
}

/// Wrapper of the pointers of one call.
pub(crate) struct Ptrs<T> {
    pub(crate) value: *const T,
    pub(crate) std_dev: *const T,
    pub(crate) corr: *const T,
    pub(crate) out_value: *mut T,
    pub(crate) out_std_dev: *mut T,
    pub(crate) out_note: *mut i32,
    pub(crate) out_grad: *mut T,
    /// Zero-based C position of `value`, and the count of non-real arguments between `corr` and `out_value`.
    pub(crate) pre: i32,
    pub(crate) trail: i32,
}

/// Runs one propagation. `all` names every plain input, `reals` the real inputs only.
pub(crate) unsafe fn exec<T: Float, const N: usize, const M: usize>(
    p: &Ptrs<T>,
    all: &[&str],
    reals: &[&str],
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<[Out<T, N>; M], UncertainError>,
) -> Result<(), Fault> {
    let o = p.pre + 3 + p.trail;
    if p.value.is_null() {
        return Err(null(p.pre, "value"));
    }
    if p.std_dev.is_null() {
        return Err(null(p.pre + 1, "std_dev"));
    }
    if p.out_value.is_null() {
        return Err(null(o, "out_value"));
    }
    if p.out_std_dev.is_null() {
        return Err(null(o + 1, "out_std_dev"));
    }
    if p.out_note.is_null() {
        return Err(null(o + 2, "out_note"));
    }
    let mut v = [T::ZERO; N];
    let mut s = [T::ZERO; N];
    // SAFETY: the caller guarantees N readable values at each non-null input pointer.
    let (vs, ss) = unsafe {
        (
            slice::from_raw_parts(p.value, N),
            slice::from_raw_parts(p.std_dev, N),
        )
    };
    v.iter_mut().zip(vs).for_each(|(d, x)| *d = *x);
    s.iter_mut().zip(ss).for_each(|(d, x)| *d = *x);
    let mut r = [[T::ZERO; N]; N];
    if !p.corr.is_null() {
        // SAFETY: the caller guarantees N * N readable values at a non-null `corr`.
        let cs = unsafe { slice::from_raw_parts(p.corr, N * N) };
        for (row, src) in r.iter_mut().zip(cs.chunks(N)) {
            row.iter_mut().zip(src).for_each(|(d, x)| *d = *x);
        }
    }
    let corr = if p.corr.is_null() { None } else { Some(&r) };
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| f(v, s, corr))) {
        Ok(x) => x,
        Err(_) => {
            return Err(Fault {
                code: RM_HX_PANIC,
                field: "",
                reason: "the library had an internal error",
            });
        }
    };
    #[cfg(not(feature = "std"))]
    let result = f(v, s, corr);
    let outs = result.map_err(|e| fault_of_uncertain(&e, all, reals))?;
    let mut ov = [T::NAN; M];
    let mut os = [T::NAN; M];
    let mut on = [0_i32; M];
    let mut og = [[T::NAN; N]; M];
    for (k, out) in outs.iter().enumerate() {
        let (Some(a), Some(b), Some(c), Some(g)) =
            (ov.get_mut(k), os.get_mut(k), on.get_mut(k), og.get_mut(k))
        else {
            continue;
        };
        match out {
            Ok(q) => {
                *a = q.output.value;
                *b = q.output.std_dev;
                *g = q.gradient;
                *c = q
                    .output
                    .warning
                    .map_or(0, |w| RM_HT_HX_NOTE_NEAR_LIMIT + position(reals, w.input));
            }
            Err(_) => *c = RM_HT_HX_NOTE_UNAVAILABLE,
        }
    }
    // SAFETY: the caller guarantees M writable values at each non-null output pointer; all were checked.
    unsafe {
        slice::from_raw_parts_mut(p.out_value, M).copy_from_slice(&ov);
        slice::from_raw_parts_mut(p.out_std_dev, M).copy_from_slice(&os);
        slice::from_raw_parts_mut(p.out_note, M).copy_from_slice(&on);
        if !p.out_grad.is_null() {
            let dst = slice::from_raw_parts_mut(p.out_grad, M * N);
            for (row, src) in dst.chunks_mut(N).zip(og.iter()) {
                row.copy_from_slice(src);
            }
        }
    }
    Ok(())
}

fn one<T, const N: usize>(p: Propagated<T, N>) -> [Out<T, N>; 1] {
    [Ok(p)]
}
fn two<T, const N: usize>([a, b]: [Propagated<T, N>; 2]) -> [Out<T, N>; 2] {
    [Ok(a), Ok(b)]
}
fn same<T, const N: usize, const M: usize>(x: [Out<T, N>; M]) -> [Out<T, N>; M] {
    x
}
fn peak<T>(p: ricemath_ht_hx::uncertain_calls::PeakPropagated<T>) -> [Out<T, 1>; 2] {
    [p.ntu, p.effectiveness]
}

macro_rules! prop {
    // kind: plain | tail (trailing u32) | arr (arrangement + shell_passes first)
    ($kind:ident, $doc:literal, $f64:ident, $f32:ident, $core:path, $conv:path, $n:literal, $m:literal,
     [$($real:literal),+], [$($all:literal),+]) => {
        prop!(@one $kind, $doc, $f64, f64, $core, $conv, $n, $m, [$($real),+], [$($all),+]);
        prop!(@one $kind, $doc, $f32, f32, $core, $conv, $n, $m, [$($real),+], [$($all),+]);
    };
    (@one plain, $doc:literal, $name:ident, $t:ty, $core:path, $conv:path, $n:literal, $m:literal,
     [$($real:literal),+], [$($all:literal),+]) => {
        #[doc = $doc]
        /// Arrays: `value`, `std_dev` of N reals; `corr` is N*N row-major or NULL; `out_*` hold M outputs; `out_grad` is M*N row-major or NULL.
        /// # Safety
        /// Every non-null pointer is aligned and valid for its stated count; outputs do not overlap inputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(value: *const $t, std_dev: *const $t, corr: *const $t,
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmHxErrorDetail) -> i32 {
            let p = Ptrs { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, pre: 0, trail: 0 };
            // SAFETY: the caller upholds the pointer contract above.
            let r = unsafe { exec::<$t, $n, $m>(&p, &[$($all),+], &[$($real),+],
                |v, s, c| $core(v, s, c).map($conv)) };
            // SAFETY: `detail` is null or valid for one write.
            unsafe { finish(r, detail) }
        }
    };
    (@one tail, $doc:literal, $name:ident, $t:ty, $core:path, $conv:path, $n:literal, $m:literal,
     [$($real:literal),+], [$($all:literal),+]) => {
        #[doc = $doc]
        /// Arrays: `value`, `std_dev` of N reals; `corr` is N*N row-major or NULL; `out_*` hold M outputs; `out_grad` is M*N row-major or NULL.
        /// # Safety
        /// Every non-null pointer is aligned and valid for its stated count; outputs do not overlap inputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(value: *const $t, std_dev: *const $t, corr: *const $t, count: u32,
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmHxErrorDetail) -> i32 {
            let p = Ptrs { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, pre: 0, trail: 1 };
            // SAFETY: the caller upholds the pointer contract above.
            let r = unsafe { exec::<$t, $n, $m>(&p, &[$($all),+], &[$($real),+],
                |v, s, c| $core(v, s, c, count).map($conv)) };
            // SAFETY: `detail` is null or valid for one write.
            unsafe { finish(r, detail) }
        }
    };
    (@one arr, $doc:literal, $name:ident, $t:ty, $core:path, $conv:path, $n:literal, $m:literal,
     [$($real:literal),+], [$($all:literal),+]) => {
        #[doc = $doc]
        /// Arrays: `value`, `std_dev` of N reals; `corr` is N*N row-major or NULL; `out_*` hold M outputs; `out_grad` is M*N row-major or NULL.
        /// `shell_passes` is used only for the shell-and-tube arrangement.
        /// # Safety
        /// Every non-null pointer is aligned and valid for its stated count; outputs do not overlap inputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(arrangement: i32, shell_passes: u32,
            value: *const $t, std_dev: *const $t, corr: *const $t,
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmHxErrorDetail) -> i32 {
            let p = Ptrs { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, pre: 2, trail: 0 };
            // SAFETY: the caller upholds the pointer contract above.
            let r = unsafe { exec::<$t, $n, $m>(&p, &[$($all),+], &[$($real),+],
                |v, s, c| {
                    let a = crate::arrangement(arrangement, shell_passes).map_err(UncertainError::Plain)?;
                    $core(a, v, s, c).map($conv)
                }) };
            // SAFETY: `detail` is null or valid for one write.
            unsafe { finish(r, detail) }
        }
    };
}
#[rustfmt::skip]
prop!(arr, "Correlated propagation of `correction_factor`: value, std_dev and gradient.", rm_hx_correction_factor_propagate, rm_hx_correction_factor_propagate_f32, ricemath_ht_hx::uncertain_calls::correction_factor_propagate, one, 2, 1, ["p", "r"], ["arrangement", "shell_passes", "p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `counterflow_effectiveness`: value, std_dev and gradient.", rm_hx_counterflow_effectiveness_propagate, rm_hx_counterflow_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::counterflow_effectiveness_propagate, one, 2, 1, ["ntu", "cr"], ["ntu", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `counterflow_lmtd`: value, std_dev and gradient.", rm_hx_counterflow_lmtd_propagate, rm_hx_counterflow_lmtd_propagate_f32, ricemath_ht_hx::uncertain_hx::counterflow_lmtd_propagate, one, 4, 1, ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"], ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `counterflow_ntu`: value, std_dev and gradient.", rm_hx_counterflow_ntu_propagate, rm_hx_counterflow_ntu_propagate_f32, ricemath_ht_hx::uncertain_calls::counterflow_ntu_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `counterflow_temperatures_at`: value, std_dev and gradient.", rm_hx_counterflow_temperatures_at_propagate, rm_hx_counterflow_temperatures_at_propagate_f32, ricemath_ht_hx::uncertain_part3::counterflow_temperatures_at_propagate, same, 6, 2, ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"], ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_both_mixed_correction_factor`: value, std_dev and gradient.", rm_hx_crossflow_both_mixed_correction_factor_propagate, rm_hx_crossflow_both_mixed_correction_factor_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_both_mixed_correction_factor_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_both_mixed_effectiveness`: value, std_dev and gradient.", rm_hx_crossflow_both_mixed_effectiveness_propagate, rm_hx_crossflow_both_mixed_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_both_mixed_effectiveness_propagate, one, 2, 1, ["ntu", "cr"], ["ntu", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_both_mixed_ntu`: value, std_dev and gradient.", rm_hx_crossflow_both_mixed_ntu_propagate, rm_hx_crossflow_both_mixed_ntu_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_both_mixed_ntu_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_both_mixed_peak`: value, std_dev and gradient.", rm_hx_crossflow_both_mixed_peak_propagate, rm_hx_crossflow_both_mixed_peak_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_both_mixed_peak_propagate, peak, 1, 2, ["cr"], ["cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_cmax_mixed_effectiveness`: value, std_dev and gradient.", rm_hx_crossflow_cmax_mixed_effectiveness_propagate, rm_hx_crossflow_cmax_mixed_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_cmax_mixed_effectiveness_propagate, one, 2, 1, ["ntu", "cr"], ["ntu", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_cmax_mixed_ntu`: value, std_dev and gradient.", rm_hx_crossflow_cmax_mixed_ntu_propagate, rm_hx_crossflow_cmax_mixed_ntu_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_cmax_mixed_ntu_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_cmin_mixed_effectiveness`: value, std_dev and gradient.", rm_hx_crossflow_cmin_mixed_effectiveness_propagate, rm_hx_crossflow_cmin_mixed_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_cmin_mixed_effectiveness_propagate, one, 2, 1, ["ntu", "cr"], ["ntu", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_cmin_mixed_ntu`: value, std_dev and gradient.", rm_hx_crossflow_cmin_mixed_ntu_propagate, rm_hx_crossflow_cmin_mixed_ntu_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_cmin_mixed_ntu_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_unmixed_effectiveness`: value, std_dev and gradient.", rm_hx_crossflow_unmixed_effectiveness_propagate, rm_hx_crossflow_unmixed_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_unmixed_effectiveness_propagate, one, 2, 1, ["ntu", "cr"], ["ntu", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_unmixed_effectiveness_approx`: value, std_dev and gradient.", rm_hx_crossflow_unmixed_effectiveness_approx_propagate, rm_hx_crossflow_unmixed_effectiveness_approx_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_unmixed_effectiveness_approx_propagate, one, 2, 1, ["ntu", "cr"], ["ntu", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `crossflow_unmixed_ntu`: value, std_dev and gradient.", rm_hx_crossflow_unmixed_ntu_propagate, rm_hx_crossflow_unmixed_ntu_propagate_f32, ricemath_ht_hx::uncertain_calls::crossflow_unmixed_ntu_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr"]);
#[rustfmt::skip]
prop!(arr, "Correlated propagation of `effectiveness`: value, std_dev and gradient.", rm_hx_effectiveness_propagate, rm_hx_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::effectiveness_propagate, one, 2, 1, ["ntu", "cr"], ["arrangement", "shell_passes", "ntu", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `log_mean_temperature_difference`: value, std_dev and gradient.", rm_hx_log_mean_temperature_difference_propagate, rm_hx_log_mean_temperature_difference_propagate_f32, ricemath_ht_hx::uncertain_hx::log_mean_temperature_difference_propagate, one, 2, 1, ["dt_a", "dt_b"], ["dt_a", "dt_b"]);
#[rustfmt::skip]
prop!(arr, "Correlated propagation of `mean_temperature_difference`: value, std_dev and gradient.", rm_hx_mean_temperature_difference_propagate, rm_hx_mean_temperature_difference_propagate_f32, ricemath_ht_hx::uncertain_hx::mean_temperature_difference_propagate, one, 4, 1, ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"], ["arrangement", "shell_passes", "t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"]);
#[rustfmt::skip]
prop!(arr, "Correlated propagation of `ntu`: value, std_dev and gradient.", rm_hx_ntu_propagate, rm_hx_ntu_propagate_f32, ricemath_ht_hx::uncertain_part3::ntu_propagate, one, 2, 1, ["effectiveness", "cr"], ["arrangement", "shell_passes", "effectiveness", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `p_and_r`: value, std_dev and gradient.", rm_hx_p_and_r_propagate, rm_hx_p_and_r_propagate_f32, ricemath_ht_hx::uncertain_hx::p_and_r_propagate, two, 4, 2, ["t_in", "t_out", "t_other_in", "t_other_out"], ["t_in", "t_out", "t_other_in", "t_other_out"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `parallel_flow_effectiveness`: value, std_dev and gradient.", rm_hx_parallel_flow_effectiveness_propagate, rm_hx_parallel_flow_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::parallel_flow_effectiveness_propagate, one, 2, 1, ["ntu", "cr"], ["ntu", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `parallel_flow_lmtd`: value, std_dev and gradient.", rm_hx_parallel_flow_lmtd_propagate, rm_hx_parallel_flow_lmtd_propagate_f32, ricemath_ht_hx::uncertain_hx::parallel_flow_lmtd_propagate, one, 4, 1, ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"], ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `parallel_flow_ntu`: value, std_dev and gradient.", rm_hx_parallel_flow_ntu_propagate, rm_hx_parallel_flow_ntu_propagate_f32, ricemath_ht_hx::uncertain_calls::parallel_flow_ntu_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `parallel_flow_temperatures_at`: value, std_dev and gradient.", rm_hx_parallel_flow_temperatures_at_propagate, rm_hx_parallel_flow_temperatures_at_propagate_f32, ricemath_ht_hx::uncertain_part3::parallel_flow_temperatures_at_propagate, same, 6, 2, ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"], ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `phase_change_effectiveness`: value, std_dev and gradient.", rm_hx_phase_change_effectiveness_propagate, rm_hx_phase_change_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::phase_change_effectiveness_propagate, one, 1, 1, ["ntu"], ["ntu"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `phase_change_ntu`: value, std_dev and gradient.", rm_hx_phase_change_ntu_propagate, rm_hx_phase_change_ntu_propagate_f32, ricemath_ht_hx::uncertain_calls::phase_change_ntu_propagate, one, 1, 1, ["effectiveness"], ["effectiveness"]);
#[rustfmt::skip]
prop!(arr, "Correlated propagation of `rate`: value, std_dev and gradient.", rm_hx_rate_propagate, rm_hx_rate_propagate_f32, ricemath_ht_hx::uncertain_part3::rate_propagate, same, 5, 3, ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua"], ["arrangement", "shell_passes", "t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua"]);
#[rustfmt::skip]
prop!(tail, "Correlated propagation of `series_counterflow_effectiveness`: value, std_dev and gradient.", rm_hx_series_counterflow_effectiveness_propagate, rm_hx_series_counterflow_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::series_counterflow_effectiveness_propagate, one, 2, 1, ["unit_effectiveness", "cr"], ["unit_effectiveness", "cr", "units"]);
#[rustfmt::skip]
prop!(tail, "Correlated propagation of `series_counterflow_unit_effectiveness`: value, std_dev and gradient.", rm_hx_series_counterflow_unit_effectiveness_propagate, rm_hx_series_counterflow_unit_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::series_counterflow_unit_effectiveness_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr", "units"]);
#[rustfmt::skip]
prop!(tail, "Correlated propagation of `series_parallel_effectiveness`: value, std_dev and gradient.", rm_hx_series_parallel_effectiveness_propagate, rm_hx_series_parallel_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::series_parallel_effectiveness_propagate, one, 2, 1, ["unit_effectiveness", "cr"], ["unit_effectiveness", "cr", "units"]);
#[rustfmt::skip]
prop!(tail, "Correlated propagation of `series_parallel_unit_effectiveness`: value, std_dev and gradient.", rm_hx_series_parallel_unit_effectiveness_propagate, rm_hx_series_parallel_unit_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::series_parallel_unit_effectiveness_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr", "units"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_f_correction_factor`: value, std_dev and gradient.", rm_hx_shell_f_correction_factor_propagate, rm_hx_shell_f_correction_factor_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_f_correction_factor_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_f_ntu1`: value, std_dev and gradient.", rm_hx_shell_f_ntu1_propagate, rm_hx_shell_f_ntu1_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_f_ntu1_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_f_p`: value, std_dev and gradient.", rm_hx_shell_f_p_propagate, rm_hx_shell_f_p_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_f_p_propagate, one, 2, 1, ["ntu1", "r"], ["ntu1", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_j2_correction_factor`: value, std_dev and gradient.", rm_hx_shell_j2_correction_factor_propagate, rm_hx_shell_j2_correction_factor_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_j2_correction_factor_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_j2_ntu1`: value, std_dev and gradient.", rm_hx_shell_j2_ntu1_propagate, rm_hx_shell_j2_ntu1_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_j2_ntu1_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_j2_p`: value, std_dev and gradient.", rm_hx_shell_j2_p_propagate, rm_hx_shell_j2_p_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_j2_p_propagate, one, 2, 1, ["ntu1", "r"], ["ntu1", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_j_correction_factor`: value, std_dev and gradient.", rm_hx_shell_j_correction_factor_propagate, rm_hx_shell_j_correction_factor_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_j_correction_factor_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_j_ntu1`: value, std_dev and gradient.", rm_hx_shell_j_ntu1_propagate, rm_hx_shell_j_ntu1_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_j_ntu1_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_j_p`: value, std_dev and gradient.", rm_hx_shell_j_p_propagate, rm_hx_shell_j_p_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_j_p_propagate, one, 2, 1, ["ntu1", "r"], ["ntu1", "r"]);
#[rustfmt::skip]
prop!(tail, "Correlated propagation of `shell_tube_correction_factor`: value, std_dev and gradient.", rm_hx_shell_tube_correction_factor_propagate, rm_hx_shell_tube_correction_factor_propagate_f32, ricemath_ht_hx::uncertain_calls::shell_tube_correction_factor_propagate, one, 2, 1, ["p", "r"], ["p", "r", "shell_passes"]);
#[rustfmt::skip]
prop!(tail, "Correlated propagation of `shell_tube_effectiveness`: value, std_dev and gradient.", rm_hx_shell_tube_effectiveness_propagate, rm_hx_shell_tube_effectiveness_propagate_f32, ricemath_ht_hx::uncertain_part3::shell_tube_effectiveness_propagate, one, 2, 1, ["ntu", "cr"], ["ntu", "cr", "shell_passes"]);
#[rustfmt::skip]
prop!(tail, "Correlated propagation of `shell_tube_max_p`: value, std_dev and gradient.", rm_hx_shell_tube_max_p_propagate, rm_hx_shell_tube_max_p_propagate_f32, ricemath_ht_hx::uncertain_calls::shell_tube_max_p_propagate, one, 1, 1, ["r"], ["r", "shell_passes"]);
#[rustfmt::skip]
prop!(tail, "Correlated propagation of `shell_tube_ntu`: value, std_dev and gradient.", rm_hx_shell_tube_ntu_propagate, rm_hx_shell_tube_ntu_propagate_f32, ricemath_ht_hx::uncertain_part3::shell_tube_ntu_propagate, one, 2, 1, ["effectiveness", "cr"], ["effectiveness", "cr", "shell_passes"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_x_correction_factor`: value, std_dev and gradient.", rm_hx_shell_x_correction_factor_propagate, rm_hx_shell_x_correction_factor_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_x_correction_factor_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_x_ntu1`: value, std_dev and gradient.", rm_hx_shell_x_ntu1_propagate, rm_hx_shell_x_ntu1_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_x_ntu1_propagate, one, 2, 1, ["p", "r"], ["p", "r"]);
#[rustfmt::skip]
prop!(plain, "Correlated propagation of `shell_x_p`: value, std_dev and gradient.", rm_hx_shell_x_p_propagate, rm_hx_shell_x_p_propagate_f32, ricemath_ht_hx::uncertain_hx::shell_x_p_propagate, one, 2, 1, ["ntu1", "r"], ["ntu1", "r"]);
#[rustfmt::skip]
prop!(arr, "Correlated propagation of `size_ua`: value, std_dev and gradient.", rm_hx_size_ua_propagate, rm_hx_size_ua_propagate_f32, ricemath_ht_hx::uncertain_part3::size_ua_propagate, one, 5, 1, ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "duty"], ["arrangement", "shell_passes", "t_hot_in", "t_cold_in", "c_hot", "c_cold", "duty"]);
#[rustfmt::skip]
prop!(arr, "Correlated propagation of `ua_from_temperatures`: value, std_dev and gradient.", rm_hx_ua_from_temperatures_propagate, rm_hx_ua_from_temperatures_propagate_f32, ricemath_ht_hx::uncertain_hx::ua_from_temperatures_propagate, one, 5, 1, ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out", "duty"], ["arrangement", "shell_passes", "t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out", "duty"]);
