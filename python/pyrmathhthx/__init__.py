# Copyright (c) 2026 Kevin J. Rice
"""Bindings of ricemath-ht-hx: the pyo3 module when present, else ctypes over the C library."""

import importlib

from pyrmathhthx._functions import PUBLIC as _CTYPES_PUBLIC
from pyrmathhthx._native import LibraryNotFoundError, load
from pyrmathhthx._uncertain import NearLimitWarning, RatingU, TupleU

_CLASSES = (
    "Arrangement",
    "HtHxError",
    "InvalidInputError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Rating",
    "UnknownError",
)

try:
    _backend = importlib.import_module("pyrmathhthx._native_pyo3")
except ImportError:
    from pyrmathhthx import _errors, _functions

    _backend = None
    globals().update({name: getattr(_errors, name, None) for name in _CLASSES})
    globals().update({"Arrangement": _functions.Arrangement, "Rating": _functions.Rating})
    globals().update(_CTYPES_PUBLIC)
    __version__ = load().rm_hx_version().decode()
else:
    globals().update({name: getattr(_backend, name) for name in _CLASSES})
    globals().update({name: getattr(_backend, name) for name in _CTYPES_PUBLIC})
    __version__ = _backend.__version__

# A literal list, so type checkers read it; a test compares it to the backends.
# pyright: reportUnsupportedDunderAll=false
# The names above are bound at run time by globals().update, which pyright cannot see.
__all__ = [
    "Arrangement",
    "HtHxError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Rating",
    "RatingU",
    "TupleU",
    "UnknownError",
    "__version__",
    "correction_factor",
    "correction_factor_f32",
    "counterflow_effectiveness",
    "counterflow_effectiveness_f32",
    "counterflow_lmtd",
    "counterflow_lmtd_f32",
    "counterflow_ntu",
    "counterflow_ntu_f32",
    "counterflow_temperatures_at",
    "counterflow_temperatures_at_f32",
    "crossflow_both_mixed_correction_factor",
    "crossflow_both_mixed_correction_factor_f32",
    "crossflow_both_mixed_effectiveness",
    "crossflow_both_mixed_effectiveness_f32",
    "crossflow_both_mixed_ntu",
    "crossflow_both_mixed_ntu_f32",
    "crossflow_both_mixed_peak",
    "crossflow_both_mixed_peak_f32",
    "crossflow_cmax_mixed_effectiveness",
    "crossflow_cmax_mixed_effectiveness_f32",
    "crossflow_cmax_mixed_ntu",
    "crossflow_cmax_mixed_ntu_f32",
    "crossflow_cmin_mixed_effectiveness",
    "crossflow_cmin_mixed_effectiveness_f32",
    "crossflow_cmin_mixed_ntu",
    "crossflow_cmin_mixed_ntu_f32",
    "crossflow_unmixed_effectiveness",
    "crossflow_unmixed_effectiveness_approx",
    "crossflow_unmixed_effectiveness_approx_f32",
    "crossflow_unmixed_effectiveness_f32",
    "crossflow_unmixed_ntu",
    "crossflow_unmixed_ntu_f32",
    "effectiveness",
    "effectiveness_f32",
    "log_mean_temperature_difference",
    "log_mean_temperature_difference_f32",
    "mean_temperature_difference",
    "mean_temperature_difference_f32",
    "ntu",
    "ntu_f32",
    "p_and_r",
    "p_and_r_f32",
    "parallel_flow_effectiveness",
    "parallel_flow_effectiveness_f32",
    "parallel_flow_lmtd",
    "parallel_flow_lmtd_f32",
    "parallel_flow_ntu",
    "parallel_flow_ntu_f32",
    "parallel_flow_temperatures_at",
    "parallel_flow_temperatures_at_f32",
    "phase_change_effectiveness",
    "phase_change_effectiveness_f32",
    "phase_change_ntu",
    "phase_change_ntu_f32",
    "rate",
    "rate_f32",
    "series_counterflow_effectiveness",
    "series_counterflow_effectiveness_f32",
    "series_counterflow_unit_effectiveness",
    "series_counterflow_unit_effectiveness_f32",
    "series_parallel_effectiveness",
    "series_parallel_effectiveness_f32",
    "series_parallel_unit_effectiveness",
    "series_parallel_unit_effectiveness_f32",
    "shell_f_correction_factor",
    "shell_f_correction_factor_f32",
    "shell_f_ntu1",
    "shell_f_ntu1_f32",
    "shell_f_p",
    "shell_f_p_f32",
    "shell_j2_correction_factor",
    "shell_j2_correction_factor_f32",
    "shell_j2_ntu1",
    "shell_j2_ntu1_f32",
    "shell_j2_p",
    "shell_j2_p_f32",
    "shell_j_correction_factor",
    "shell_j_correction_factor_f32",
    "shell_j_ntu1",
    "shell_j_ntu1_f32",
    "shell_j_p",
    "shell_j_p_f32",
    "shell_tube_correction_factor",
    "shell_tube_correction_factor_f32",
    "shell_tube_effectiveness",
    "shell_tube_effectiveness_f32",
    "shell_tube_max_p",
    "shell_tube_max_p_f32",
    "shell_tube_ntu",
    "shell_tube_ntu_f32",
    "shell_x_correction_factor",
    "shell_x_correction_factor_f32",
    "shell_x_ntu1",
    "shell_x_ntu1_f32",
    "shell_x_p",
    "shell_x_p_f32",
    "size_ua",
    "size_ua_f32",
    "ua_from_temperatures",
    "ua_from_temperatures_f32",
]
