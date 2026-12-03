# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table, and the result types."""

import ctypes
import enum
import inspect
from collections.abc import Callable
from dataclasses import dataclass

from ricemath_ht_hx._errors import check
from ricemath_ht_hx._native import PROTOTYPES, ErrorDetail, load


class Arrangement(enum.IntEnum):
    """Arrangement codes of the C library."""

    COUNTERFLOW = 0
    PARALLEL_FLOW = 1
    SHELL_TUBE = 2
    CROSSFLOW_UNMIXED = 3
    CROSSFLOW_CMAX_MIXED = 4
    CROSSFLOW_CMIN_MIXED = 5
    CROSSFLOW_BOTH_MIXED = 6


@dataclass(frozen=True)
class Rating:
    """Heat duty and outlet temperatures (result of the rating functions)."""

    duty: float
    t_hot_out: float
    t_cold_out: float


# Name and parameter names in C order. Each name also has an `_f32` twin.
FUNCTIONS = (
    ("crossflow_cmax_mixed_effectiveness", "ntu cr"),
    ("crossflow_cmin_mixed_effectiveness", "ntu cr"),
    ("crossflow_both_mixed_effectiveness", "ntu cr"),
    ("crossflow_cmax_mixed_ntu", "effectiveness cr"),
    ("crossflow_cmin_mixed_ntu", "effectiveness cr"),
    ("crossflow_unmixed_effectiveness", "ntu cr"),
    ("crossflow_unmixed_ntu", "effectiveness cr"),
    ("counterflow_ntu", "effectiveness cr"),
    ("parallel_flow_ntu", "effectiveness cr"),
    ("phase_change_ntu", "effectiveness"),
    ("shell_tube_correction_factor", "p r shell_passes"),
    ("shell_tube_max_p", "r shell_passes"),
)


def _make(name: str, params: str, *, single: bool) -> Callable[..., float]:
    """Make the function `name` (or its `_f32` twin) over the C function."""
    suffix = "_f32" if single else ""
    c_name = f"rm_hx_{name}{suffix}"
    kinds = PROTOTYPES[c_name].split(">")[0]
    signature = inspect.Signature(
        [
            inspect.Parameter(
                p,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=int if k == "u" else float,
            )
            for p, k in zip(params.split(), kinds, strict=True)
        ],
        return_annotation=float,
    )
    out_type = ctypes.c_float if single else ctypes.c_double

    def call(*args: float, **kwargs: float) -> float:
        values = signature.bind(*args, **kwargs).arguments.values()
        out = out_type()
        detail = ErrorDetail()  # one per call: nothing is shared between threads
        check(getattr(load(), c_name)(*values, ctypes.byref(out), ctypes.byref(detail)), detail)
        return out.value

    call.__name__ = call.__qualname__ = name + suffix
    call.__module__ = "ricemath_ht_hx"
    call.__doc__ = f"Call `{c_name}` and return the result; raise `HtHxError` on a C error."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


PUBLIC = {
    name + suffix: _make(name, params, single=bool(suffix))
    for name, params in FUNCTIONS
    for suffix in ("", "_f32")
}
