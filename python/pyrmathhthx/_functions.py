# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table, and the result types."""

import ctypes
import enum
import inspect
from collections.abc import Callable
from dataclasses import dataclass

from pyrmathhthx._errors import check
from pyrmathhthx._native import _KINDS, PROTOTYPES, ErrorDetail, load
from pyrmathhthx._uncertain import RatingU, Spec, any_uncertain, uncertain_call


class Arrangement(enum.IntEnum):
    """Arrangement codes of the C library."""

    COUNTERFLOW = 0
    PARALLEL_FLOW = 1
    SHELL_TUBE = 2
    CROSSFLOW_UNMIXED = 3
    CROSSFLOW_CMAX_MIXED = 4
    CROSSFLOW_CMIN_MIXED = 5
    CROSSFLOW_BOTH_MIXED = 6


_EXACT = frozenset({Arrangement})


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
    ("log_mean_temperature_difference", "dt_a dt_b"),
    ("counterflow_lmtd", "t_hot_in t_hot_out t_cold_in t_cold_out"),
    ("parallel_flow_lmtd", "t_hot_in t_hot_out t_cold_in t_cold_out"),
    ("p_and_r", "t_in t_out t_other_in t_other_out"),
    ("mean_temperature_difference", "a t_hot_in t_hot_out t_cold_in t_cold_out"),
    ("ua_from_temperatures", "a t_hot_in t_hot_out t_cold_in t_cold_out duty"),
    ("shell_tube_effectiveness", "ntu cr shell_passes"),
    ("shell_tube_ntu", "effectiveness cr shell_passes"),
    ("series_counterflow_effectiveness", "unit_effectiveness cr units"),
    ("series_counterflow_unit_effectiveness", "effectiveness cr units"),
    ("series_parallel_effectiveness", "unit_effectiveness cr units"),
    ("series_parallel_unit_effectiveness", "effectiveness cr units"),
    ("counterflow_effectiveness", "ntu cr"),
    ("parallel_flow_effectiveness", "ntu cr"),
    ("phase_change_effectiveness", "ntu"),
    ("counterflow_temperatures_at", "t_hot_in t_cold_in c_hot c_cold ua z"),
    ("parallel_flow_temperatures_at", "t_hot_in t_cold_in c_hot c_cold ua z"),
    ("effectiveness", "arrangement ntu cr"),
    ("rate", "arrangement t_hot_in t_cold_in c_hot c_cold ua"),
    ("ntu", "arrangement effectiveness cr"),
    ("size_ua", "arrangement t_hot_in t_cold_in c_hot c_cold duty"),
    ("crossflow_both_mixed_peak", "cr"),
    ("crossflow_both_mixed_ntu", "effectiveness cr"),
    ("crossflow_unmixed_effectiveness_approx", "ntu cr"),
    ("correction_factor", "arrangement p r"),
    ("crossflow_both_mixed_correction_factor", "p r"),
    ("shell_f_p", "ntu1 r"),
    ("shell_f_ntu1", "p r"),
    ("shell_f_correction_factor", "p r"),
    ("shell_j_p", "ntu1 r"),
    ("shell_j_ntu1", "p r"),
    ("shell_j_correction_factor", "p r"),
    ("shell_x_p", "ntu1 r"),
    ("shell_x_ntu1", "p r"),
    ("shell_x_correction_factor", "p r"),
    ("shell_j2_p", "ntu1 r"),
    ("shell_j2_ntu1", "p r"),
    ("shell_j2_correction_factor", "p r"),
)


def _make(name: str, params: str, *, single: bool) -> Callable[..., object]:
    """Wrap C; arrangement dispatchers take an optional last `shell_passes`."""
    suffix = "_f32" if single else ""
    c_name = f"rm_hx_{name}{suffix}"
    kinds, out_kind = PROTOTYPES[c_name].split(">")
    arranged = kinds.startswith("iu")
    kinds = kinds.removeprefix("iu") if arranged else kinds
    kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
    parameters = [
        inspect.Parameter(
            p,
            kind,
            annotation=Arrangement if i == 0 and arranged else int if k == "u" else float,
        )
        for i, (p, k) in enumerate(zip(params.split(), ("i" * arranged + kinds), strict=True))
    ]
    if arranged:
        parameters.append(inspect.Parameter("shell_passes", kind, default=1, annotation=int))
    annotation = {"R": Rating, "r": Rating, "P": tuple[float, float], "p": tuple[float, float]}
    annotation.update({"K": tuple[float, float], "k": tuple[float, float]})
    signature = inspect.Signature(parameters, return_annotation=annotation.get(out_kind, float))

    order = ("i" if arranged else "") + kinds  # kinds of the Python parameters, in order
    if arranged:
        order = order + "u"

    spec = Spec(
        name + suffix, c_name, single, arranged, order, out_kind, tuple(signature.parameters)
    )

    def call(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = list(bound.arguments.values())
        if any_uncertain(values, _EXACT):  # plain numbers pass with one class test each
            return uncertain_call(spec, values, RatingU)
        if arranged:
            values = [int(values[0]), values.pop(), *values[1:]]
        out = _KINDS[out_kind]()
        detail = ErrorDetail()  # one per call: nothing is shared between threads
        check(getattr(load(), c_name)(*values, ctypes.byref(out), ctypes.byref(detail)), detail)
        if out_kind in "Rr":
            return Rating(out.duty, out.t_hot_out, out.t_cold_out)
        if out_kind in "Pp":
            return (out[0], out[1])
        if out_kind in "Kk":
            return (out.ntu, out.effectiveness)
        return out.value

    # Introspection attributes, set by name: same values as before, one place.
    introspection = {
        "__name__": name + suffix,
        "__qualname__": name + suffix,
        "__module__": "pyrmathhthx",
        "__doc__": f"Call `{c_name}` and return the result; raise `HtHxError` on a C error.",
        "__signature__": signature,
    }
    for attribute, value in introspection.items():
        setattr(call, attribute, value)
    return call


PUBLIC = {
    name + suffix: _make(name, params, single=bool(suffix))
    for name, params in FUNCTIONS
    for suffix in ("", "_f32")
}
