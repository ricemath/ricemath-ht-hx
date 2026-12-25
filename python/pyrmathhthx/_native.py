# Copyright (c) 2026 Kevin J. Rice
"""Find and load the C library, and describe its functions for ctypes."""

import ctypes
import importlib.util
import os
import sys
from functools import cache
from pathlib import Path

ENV = "RICEMATH_HT_HX_LIB"


class LibraryNotFoundError(OSError):
    """The C library is in none of the three places that are searched."""


class Rating(ctypes.Structure):
    """Mirror of `rm_hx_rating`."""

    _fields_ = (
        ("duty", ctypes.c_double),
        ("t_hot_out", ctypes.c_double),
        ("t_cold_out", ctypes.c_double),
    )


class RatingF32(ctypes.Structure):
    """Mirror of `rm_hx_rating_f32`."""

    _fields_ = (
        ("duty", ctypes.c_float),
        ("t_hot_out", ctypes.c_float),
        ("t_cold_out", ctypes.c_float),
    )


class ErrorDetail(ctypes.Structure):
    """Mirror of `rm_hx_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


class Peak(ctypes.Structure):
    """Mirror of `rm_hx_peak`."""

    _fields_ = (("ntu", ctypes.c_double), ("effectiveness", ctypes.c_double))


class PeakF32(ctypes.Structure):
    """Mirror of `rm_hx_peak_f32`."""

    _fields_ = (("ntu", ctypes.c_float), ("effectiveness", ctypes.c_float))


# C argument kinds: d double, f float, u uint32, i int32; after ">" the output kind
# (R and r are the rating structs). The function name is `rm_hx_<name>`.
_KINDS = {
    "d": ctypes.c_double,
    "f": ctypes.c_float,
    "u": ctypes.c_uint32,
    "i": ctypes.c_int32,
    "R": Rating,
    "r": RatingF32,
    "P": ctypes.c_double * 2,
    "p": ctypes.c_float * 2,
    "K": Peak,
    "k": PeakF32,
}
_PAIRED = (
    ("counterflow_effectiveness", "dd>d"),
    ("parallel_flow_effectiveness", "dd>d"),
    ("phase_change_effectiveness", "d>d"),
    ("counterflow_ntu", "dd>d"),
    ("parallel_flow_ntu", "dd>d"),
    ("phase_change_ntu", "d>d"),
    ("log_mean_temperature_difference", "dd>d"),
    ("counterflow_lmtd", "dddd>d"),
    ("parallel_flow_lmtd", "dddd>d"),
    ("crossflow_unmixed_effectiveness", "dd>d"),
    ("crossflow_cmax_mixed_effectiveness", "dd>d"),
    ("crossflow_cmin_mixed_effectiveness", "dd>d"),
    ("crossflow_both_mixed_effectiveness", "dd>d"),
    ("crossflow_cmax_mixed_ntu", "dd>d"),
    ("crossflow_cmin_mixed_ntu", "dd>d"),
    ("crossflow_unmixed_ntu", "dd>d"),
    ("shell_tube_effectiveness", "ddu>d"),
    ("shell_tube_ntu", "ddu>d"),
    ("shell_tube_correction_factor", "ddu>d"),
    ("shell_tube_max_p", "du>d"),
    ("p_and_r", "dddd>P"),
    ("series_counterflow_effectiveness", "ddu>d"),
    ("series_counterflow_unit_effectiveness", "ddu>d"),
    ("series_parallel_effectiveness", "ddu>d"),
    ("series_parallel_unit_effectiveness", "ddu>d"),
    ("counterflow_temperatures_at", "dddddd>P"),
    ("parallel_flow_temperatures_at", "dddddd>P"),
    ("crossflow_both_mixed_peak", "d>K"),
    ("crossflow_both_mixed_ntu", "dd>d"),
    ("crossflow_unmixed_effectiveness_approx", "dd>d"),
    ("crossflow_both_mixed_correction_factor", "dd>d"),
    ("shell_f_p", "dd>d"),
    ("shell_f_ntu1", "dd>d"),
    ("shell_f_correction_factor", "dd>d"),
    ("shell_j_p", "dd>d"),
    ("shell_j_ntu1", "dd>d"),
    ("shell_j_correction_factor", "dd>d"),
    ("shell_x_p", "dd>d"),
    ("shell_x_ntu1", "dd>d"),
    ("shell_x_correction_factor", "dd>d"),
    ("shell_j2_p", "dd>d"),
    ("shell_j2_ntu1", "dd>d"),
    ("shell_j2_correction_factor", "dd>d"),
)
_ARRANGED = (
    ("effectiveness", "iudd>d"),
    ("rate", "iuddddd>R"),
    ("mean_temperature_difference", "iudddd>d"),
    ("ua_from_temperatures", "iuddddd>d"),
    ("ntu", "iudd>d"),
    ("size_ua", "iuddddd>d"),
    ("correction_factor", "iudd>d"),
)


def _single(sig: str) -> str:
    return sig.translate(str.maketrans("dRPK", "frpk"))


# Every C function with a detail struct, in the export order of capi/src/lib.rs.
PROTOTYPES = {
    **{
        f"rm_hx_{name}{suffix}": sig if not suffix else _single(sig)
        for name, sig in _PAIRED
        for suffix in ("", "_f32")
    },
    **{f"rm_hx_{name}": sig for name, sig in _ARRANGED},
    **{f"rm_hx_{name}_f32": _single(sig) for name, sig in _ARRANGED},
}
# The functions without a detail struct: name -> (argument kinds, result kind).
FIXED = {
    "rm_hx_error_kind": ("i", ctypes.c_int32),
    "rm_hx_error_kind_name": ("i", ctypes.c_char_p),
    "rm_hx_version": ("", ctypes.c_char_p),
}


def _file_name() -> str:
    if sys.platform == "darwin":
        return "libricemath_ht_hx_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_ht_hx_capi.dll"
    return "libricemath_ht_hx_capi.so"


def _module_file() -> Path | None:
    """Return the file of the pyo3 module (found without an import), or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or not spec.origin or not Path(spec.origin).is_file():
        return None
    return Path(spec.origin)


@cache
def load() -> ctypes.CDLL:
    """Load the C library and declare its prototypes.

    The search order is: the path in `RICEMATH_HT_HX_LIB`, then `_lib/` next to
    this file (an installed wheel), then `target/release/` of the checkout, then the file of the pyo3 module (a
    source package install keeps the C functions in that file).

    Raises:
        LibraryNotFoundError: the file is missing from all four places.

    """
    bundled = Path(__file__).resolve().parent / "_lib" / _file_name()
    default = Path(__file__).resolve().parents[2] / "target" / "release" / _file_name()
    given = os.environ.get(ENV)
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    else:
        path = default
    module = None
    if not path.is_file():
        module = _module_file()
        if module is not None:
            path = module
    if not path.is_file():
        msg = (
            f"C library not found: {ENV}={given!r}, or {bundled}, or {default}, "
            f"or the pyo3 module file ({module})"
        )
        raise LibraryNotFoundError(msg)
    lib = ctypes.CDLL(str(path))
    for name, sig in PROTOTYPES.items():
        kinds, out = sig.split(">")
        function = getattr(lib, name)
        function.restype = ctypes.c_int32
        function.argtypes = [
            *(_KINDS[k] for k in kinds),
            ctypes.POINTER(_KINDS[out]),
            ctypes.POINTER(ErrorDetail),
        ]
    for name, (kinds, result) in FIXED.items():
        function = getattr(lib, name)
        function.restype = result
        function.argtypes = [_KINDS[k] for k in kinds]
    return lib
