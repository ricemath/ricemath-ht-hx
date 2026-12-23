//! The public functions of the ctypes package, grouped by the core module that computes them.
//!
//! Each function has the name, the parameter names, the parameter order and the defaults of the
//! function of the same name in `python/pyrmathhthx/_functions.py`, and an `_f32` form. A core error
//! raises the class that the ctypes layer raises for the same C status: the input names are the C
//! argument names in C order, as in `capi/src/lib.rs`. The math runs with the GIL released.

use crate::to_py_err;
use pyo3::prelude::*;
use ricemath_ht_hx::{Error, Rating};
use ricemath_ht_hx_capi::arrangement;

/// Runs `f` with the GIL released, and turns a core error into its Python exception.
fn run<O: Send>(
    py: Python<'_>,
    inputs: &[&str],
    f: impl FnOnce() -> Result<O, Error> + Send,
) -> PyResult<O> {
    match py.detach(f) {
        Ok(value) => Ok(value),
        Err(e) => Err(to_py_err(py, &e, inputs)?),
    }
}

/// Makes an instance of the `Rating` class of the module.
fn rating<T: for<'py> IntoPyObject<'py>>(py: Python<'_>, r: Rating<T>) -> PyResult<Py<PyAny>> {
    let class = py.import("pyrmathhthx._native_pyo3")?.getattr("Rating")?;
    Ok(class.call1((r.duty, r.t_hot_out, r.t_cold_out))?.unbind())
}

/// Functions of floats that return one float, or a pair as a tuple.
macro_rules! plain {
    ($core:path, $out:ident, $f64:ident, $f32:ident, $($arg:ident),+) => {
        plain!(@one $core, $out, $f64, f64, $($arg),+);
        plain!(@one $core, $out, $f32, f32, $($arg),+);
    };
    (@one $core:path, value, $name:ident, $t:ty, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($core), "` in `", stringify!($t), "`.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $name(py: Python<'_>, $($arg: $t),+) -> PyResult<$t> {
            run(py, &[$(stringify!($arg)),+], || $core($($arg),+))
        }
    };
    (@one $core:path, pair, $name:ident, $t:ty, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($core), "` in `", stringify!($t), "`, as a tuple.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $name(py: Python<'_>, $($arg: $t),+) -> PyResult<($t, $t)> {
            run(py, &[$(stringify!($arg)),+], || $core($($arg),+).map(|[a, b]| (a, b)))
        }
    };
}

/// Functions of floats and a last unsigned count (`shell_passes` or `units`).
macro_rules! counted {
    ($core:path, $count:ident, $f64:ident, $f32:ident, $($arg:ident),+) => {
        counted!(@one $core, $count, $f64, f64, $($arg),+);
        counted!(@one $core, $count, $f32, f32, $($arg),+);
    };
    (@one $core:path, $count:ident, $name:ident, $t:ty, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($core), "` in `", stringify!($t), "`.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg,)+ $count))]
        fn $name(py: Python<'_>, $($arg: $t,)+ $count: u32) -> PyResult<$t> {
            run(py, &[$(stringify!($arg),)+ stringify!($count)], || $core($($arg,)+ $count))
        }
    };
}

/// Functions of an arrangement code, floats and an optional last `shell_passes` (default 1).
macro_rules! arranged {
    ($core:path, $out:ident, $code:ident, $f64:ident, $f32:ident, $($arg:ident),+) => {
        arranged!(@one $core, $out, $code, $f64, f64, $($arg),+);
        arranged!(@one $core, $out, $code, $f32, f32, $($arg),+);
    };
    (@one $core:path, value, $code:ident, $name:ident, $t:ty, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($core), "` in `", stringify!($t), "` by arrangement code.")]
        #[pyfunction]
        #[pyo3(signature = ($code, $($arg,)+ shell_passes = 1))]
        fn $name(py: Python<'_>, $code: i32, $($arg: $t,)+ shell_passes: u32) -> PyResult<$t> {
            run(py, &["arrangement", "shell_passes", $(stringify!($arg)),+], || {
                $core(arrangement_of($code, shell_passes)?, $($arg),+)
            })
        }
    };
    (@one $core:path, rating, $code:ident, $name:ident, $t:ty, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($core), "` in `", stringify!($t), "` by arrangement code, as a `Rating`.")]
        #[pyfunction]
        #[pyo3(signature = ($code, $($arg,)+ shell_passes = 1))]
        fn $name(py: Python<'_>, $code: i32, $($arg: $t,)+ shell_passes: u32) -> PyResult<Py<PyAny>> {
            let r = run(py, &["arrangement", "shell_passes", $(stringify!($arg)),+], || {
                $core(arrangement_of($code, shell_passes)?, $($arg),+)
            })?;
            rating(py, r)
        }
    };
}

/// The core arrangement of a C arrangement code.
fn arrangement_of(code: i32, shell_passes: u32) -> Result<ricemath_ht_hx::Arrangement, Error> {
    arrangement(code, shell_passes)
}

// flow
#[rustfmt::skip]
plain!(ricemath_ht_hx::flow::counterflow_effectiveness, value, counterflow_effectiveness, counterflow_effectiveness_f32, ntu, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::flow::parallel_flow_effectiveness, value, parallel_flow_effectiveness, parallel_flow_effectiveness_f32, ntu, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::flow::phase_change_effectiveness, value, phase_change_effectiveness, phase_change_effectiveness_f32, ntu);
#[rustfmt::skip]
plain!(ricemath_ht_hx::flow::counterflow_temperatures_at, pair, counterflow_temperatures_at, counterflow_temperatures_at_f32, t_hot_in, t_cold_in, c_hot, c_cold, ua, z);
#[rustfmt::skip]
plain!(ricemath_ht_hx::flow::parallel_flow_temperatures_at, pair, parallel_flow_temperatures_at, parallel_flow_temperatures_at_f32, t_hot_in, t_cold_in, c_hot, c_cold, ua, z);

// flow_inverse
#[rustfmt::skip]
plain!(ricemath_ht_hx::flow_inverse::counterflow_ntu, value, counterflow_ntu, counterflow_ntu_f32, effectiveness, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::flow_inverse::parallel_flow_ntu, value, parallel_flow_ntu, parallel_flow_ntu_f32, effectiveness, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::flow_inverse::phase_change_ntu, value, phase_change_ntu, phase_change_ntu_f32, effectiveness);

// lmtd
#[rustfmt::skip]
plain!(ricemath_ht_hx::lmtd::log_mean_temperature_difference, value, log_mean_temperature_difference, log_mean_temperature_difference_f32, dt_a, dt_b);
#[rustfmt::skip]
plain!(ricemath_ht_hx::lmtd::counterflow_lmtd, value, counterflow_lmtd, counterflow_lmtd_f32, t_hot_in, t_hot_out, t_cold_in, t_cold_out);
#[rustfmt::skip]
plain!(ricemath_ht_hx::lmtd::parallel_flow_lmtd, value, parallel_flow_lmtd, parallel_flow_lmtd_f32, t_hot_in, t_hot_out, t_cold_in, t_cold_out);
#[rustfmt::skip]
plain!(ricemath_ht_hx::lmtd::p_and_r, pair, p_and_r, p_and_r_f32, t_in, t_out, t_other_in, t_other_out);
#[rustfmt::skip]
arranged!(ricemath_ht_hx::lmtd::mean_temperature_difference, value, a, mean_temperature_difference, mean_temperature_difference_f32, t_hot_in, t_hot_out, t_cold_in, t_cold_out);
#[rustfmt::skip]
arranged!(ricemath_ht_hx::lmtd::ua_from_temperatures, value, a, ua_from_temperatures, ua_from_temperatures_f32, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty);

// crossflow_unmixed
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness, value, crossflow_unmixed_effectiveness, crossflow_unmixed_effectiveness_f32, ntu, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx, value, crossflow_unmixed_effectiveness_approx, crossflow_unmixed_effectiveness_approx_f32, ntu, cr);

// crossflow_mixed
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_mixed::crossflow_cmax_mixed_effectiveness, value, crossflow_cmax_mixed_effectiveness, crossflow_cmax_mixed_effectiveness_f32, ntu, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_mixed::crossflow_cmin_mixed_effectiveness, value, crossflow_cmin_mixed_effectiveness, crossflow_cmin_mixed_effectiveness_f32, ntu, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_effectiveness, value, crossflow_both_mixed_effectiveness, crossflow_both_mixed_effectiveness_f32, ntu, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_mixed::crossflow_cmax_mixed_ntu, value, crossflow_cmax_mixed_ntu, crossflow_cmax_mixed_ntu_f32, effectiveness, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_mixed::crossflow_cmin_mixed_ntu, value, crossflow_cmin_mixed_ntu, crossflow_cmin_mixed_ntu_f32, effectiveness, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu, value, crossflow_both_mixed_ntu, crossflow_both_mixed_ntu_f32, effectiveness, cr);
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak, pair, crossflow_both_mixed_peak, crossflow_both_mixed_peak_f32, cr);

// crossflow_inverse
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_inverse::crossflow_unmixed_ntu, value, crossflow_unmixed_ntu, crossflow_unmixed_ntu_f32, effectiveness, cr);

// shell_tube
#[rustfmt::skip]
counted!(ricemath_ht_hx::shell_tube::shell_tube_effectiveness, shell_passes, shell_tube_effectiveness, shell_tube_effectiveness_f32, ntu, cr);
#[rustfmt::skip]
counted!(ricemath_ht_hx::shell_tube::shell_tube_ntu, shell_passes, shell_tube_ntu, shell_tube_ntu_f32, effectiveness, cr);
#[rustfmt::skip]
counted!(ricemath_ht_hx::shell_tube::series_counterflow_effectiveness, units, series_counterflow_effectiveness, series_counterflow_effectiveness_f32, unit_effectiveness, cr);
#[rustfmt::skip]
counted!(ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness, units, series_counterflow_unit_effectiveness, series_counterflow_unit_effectiveness_f32, effectiveness, cr);
#[rustfmt::skip]
counted!(ricemath_ht_hx::shell_tube::series_parallel_effectiveness, units, series_parallel_effectiveness, series_parallel_effectiveness_f32, unit_effectiveness, cr);
#[rustfmt::skip]
counted!(ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness, units, series_parallel_unit_effectiveness, series_parallel_unit_effectiveness_f32, effectiveness, cr);

// correction
#[rustfmt::skip]
counted!(ricemath_ht_hx::correction::shell_tube_correction_factor, shell_passes, shell_tube_correction_factor, shell_tube_correction_factor_f32, p, r);
#[rustfmt::skip]
counted!(ricemath_ht_hx::correction::shell_tube_max_p, shell_passes, shell_tube_max_p, shell_tube_max_p_f32, r);
#[rustfmt::skip]
arranged!(ricemath_ht_hx::correction::correction_factor, value, arrangement, correction_factor, correction_factor_f32, p, r);

// rating
#[rustfmt::skip]
arranged!(ricemath_ht_hx::rating::effectiveness, value, arrangement, effectiveness, effectiveness_f32, ntu, cr);
#[rustfmt::skip]
arranged!(ricemath_ht_hx::rating::ntu, value, arrangement, ntu, ntu_f32, effectiveness, cr);
#[rustfmt::skip]
arranged!(ricemath_ht_hx::rating::rate, rating, arrangement, rate, rate_f32, t_hot_in, t_cold_in, c_hot, c_cold, ua);
#[rustfmt::skip]
arranged!(ricemath_ht_hx::rating::size_ua, value, arrangement, size_ua, size_ua_f32, t_hot_in, t_cold_in, c_hot, c_cold, duty);

// F, J, X, J2 and both-mixed correction factors
#[rustfmt::skip]
plain!(ricemath_ht_hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor, value, crossflow_both_mixed_correction_factor, crossflow_both_mixed_correction_factor_f32, p, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_f_h::shell_f_p, value, shell_f_p, shell_f_p_f32, ntu1, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_f_h::shell_f_ntu1, value, shell_f_ntu1, shell_f_ntu1_f32, p, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_f_h::shell_f_correction_factor, value, shell_f_correction_factor, shell_f_correction_factor_f32, p, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_j_p, value, shell_j_p, shell_j_p_f32, ntu1, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_j_ntu1, value, shell_j_ntu1, shell_j_ntu1_f32, p, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_j_correction_factor, value, shell_j_correction_factor, shell_j_correction_factor_f32, p, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_x_p, value, shell_x_p, shell_x_p_f32, ntu1, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_x_ntu1, value, shell_x_ntu1, shell_x_ntu1_f32, p, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_x_correction_factor, value, shell_x_correction_factor, shell_x_correction_factor_f32, p, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_j2_p, value, shell_j2_p, shell_j2_p_f32, ntu1, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_j2_ntu1, value, shell_j2_ntu1, shell_j2_ntu1_f32, p, r);
#[rustfmt::skip]
plain!(ricemath_ht_hx::shell_j_x::shell_j2_correction_factor, value, shell_j2_correction_factor, shell_j2_correction_factor_f32, p, r);

/// Adds each named function, in its `f64` and `f32` forms, to the module.
macro_rules! add {
    ($m:ident, $($f64:ident $f32:ident),+ $(,)?) => {
        $(
            $m.add_function(wrap_pyfunction!($f64, $m)?)?;
            $m.add_function(wrap_pyfunction!($f32, $m)?)?;
        )+
    };
}

/// Adds every public function to the module, grouped by source module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    #[rustfmt::skip]
    add!(m,
        counterflow_effectiveness counterflow_effectiveness_f32,
        parallel_flow_effectiveness parallel_flow_effectiveness_f32,
        phase_change_effectiveness phase_change_effectiveness_f32,
        counterflow_temperatures_at counterflow_temperatures_at_f32,
        parallel_flow_temperatures_at parallel_flow_temperatures_at_f32,
        counterflow_ntu counterflow_ntu_f32,
        parallel_flow_ntu parallel_flow_ntu_f32,
        phase_change_ntu phase_change_ntu_f32,
        log_mean_temperature_difference log_mean_temperature_difference_f32,
        counterflow_lmtd counterflow_lmtd_f32,
        parallel_flow_lmtd parallel_flow_lmtd_f32,
        p_and_r p_and_r_f32,
        mean_temperature_difference mean_temperature_difference_f32,
        ua_from_temperatures ua_from_temperatures_f32,
        crossflow_unmixed_effectiveness crossflow_unmixed_effectiveness_f32,
        crossflow_unmixed_effectiveness_approx crossflow_unmixed_effectiveness_approx_f32,
        crossflow_cmax_mixed_effectiveness crossflow_cmax_mixed_effectiveness_f32,
        crossflow_cmin_mixed_effectiveness crossflow_cmin_mixed_effectiveness_f32,
        crossflow_both_mixed_effectiveness crossflow_both_mixed_effectiveness_f32,
        crossflow_cmax_mixed_ntu crossflow_cmax_mixed_ntu_f32,
        crossflow_cmin_mixed_ntu crossflow_cmin_mixed_ntu_f32,
        crossflow_both_mixed_ntu crossflow_both_mixed_ntu_f32,
        crossflow_both_mixed_peak crossflow_both_mixed_peak_f32,
        crossflow_unmixed_ntu crossflow_unmixed_ntu_f32,
        shell_tube_effectiveness shell_tube_effectiveness_f32,
        shell_tube_ntu shell_tube_ntu_f32,
        series_counterflow_effectiveness series_counterflow_effectiveness_f32,
        series_counterflow_unit_effectiveness series_counterflow_unit_effectiveness_f32,
        series_parallel_effectiveness series_parallel_effectiveness_f32,
        series_parallel_unit_effectiveness series_parallel_unit_effectiveness_f32,
        shell_tube_correction_factor shell_tube_correction_factor_f32,
        shell_tube_max_p shell_tube_max_p_f32,
        correction_factor correction_factor_f32,
        effectiveness effectiveness_f32,
        ntu ntu_f32,
        rate rate_f32,
        size_ua size_ua_f32,
        crossflow_both_mixed_correction_factor crossflow_both_mixed_correction_factor_f32,
        shell_f_p shell_f_p_f32,
        shell_f_ntu1 shell_f_ntu1_f32,
        shell_f_correction_factor shell_f_correction_factor_f32,
        shell_j_p shell_j_p_f32,
        shell_j_ntu1 shell_j_ntu1_f32,
        shell_j_correction_factor shell_j_correction_factor_f32,
        shell_x_p shell_x_p_f32,
        shell_x_ntu1 shell_x_ntu1_f32,
        shell_x_correction_factor shell_x_correction_factor_f32,
        shell_j2_p shell_j2_p_f32,
        shell_j2_ntu1 shell_j2_ntu1_f32,
        shell_j2_correction_factor shell_j2_correction_factor_f32,
    );
    Ok(())
}
