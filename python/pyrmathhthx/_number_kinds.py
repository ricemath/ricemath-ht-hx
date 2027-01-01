# Copyright (c) 2026 Kevin J. Rice
"""One call path for all `name_ratio` and `name_i64` functions (the functions are generated)."""

import ctypes
import inspect
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import cache
from typing import Any, Literal, cast, overload

from pyrmathhthx import _functions
from pyrmathhthx._errors import check
from pyrmathhthx._native import _KINDS, ErrorDetail, load

INT64 = 2**63
FLOAT_EXACT = 2**53  # the largest whole number below which each whole number is a `float`


class RatioC(ctypes.Structure):
    """Mirror of `rm_ratio`."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


_ARGUMENT = {"a": ctypes.c_int32, "u": ctypes.c_uint32}
_OUT = {"d": ctypes.c_double, "q": RatioC, "P": ctypes.c_double * 2}


def _reject_bool(args: tuple[Any, ...]) -> None:
    for value in args:
        if isinstance(value, bool):
            msg = "a bool is not a number here"
            raise TypeError(msg)


def _whole(value: int) -> int:
    if not -INT64 <= value < INT64:
        msg = f"{value} does not fit in a 64-bit integer"
        raise OverflowError(msg)
    return value


def _ratio_of(value: object) -> RatioC:
    if isinstance(value, int):
        return RatioC(_whole(value), 1)
    if isinstance(value, Fraction):
        return RatioC(_whole(value.numerator), _whole(value.denominator))
    msg = f"expected int or Fraction, got {type(value).__name__}"
    raise TypeError(msg)


def _as_float(value: object) -> float:
    """Return a `float` for the plain form; an `int` that a `float` cannot hold is an error."""
    if isinstance(value, int):
        if float(value) != value:
            msg = f"{value} cannot be held by a float"
            raise OverflowError(msg)
        return float(value)
    return float(value)  # type: ignore[arg-type]


def _is_f32(value: object) -> bool:
    numpy = sys.modules.get("numpy")  # numpy is never imported here
    return numpy is not None and isinstance(value, numpy.float32)


@cache
def _prototype(c_name: str, layout: str, out: str) -> tuple[Callable[..., int], type]:
    function = getattr(load(), c_name)
    kinds = {"x": RatioC if c_name.endswith("_ratio") else ctypes.c_int64} | _ARGUMENT
    order = layout
    if layout.startswith("a"):
        order = "a" + layout[-1] + layout[1:-1]
    last = _KINDS["K"] if out == "K" else _KINDS["R"] if out == "R" else _OUT[out]
    function.argtypes = [kinds[k] for k in order] + [
        ctypes.POINTER(last),
        ctypes.POINTER(ErrorDetail),
    ]
    function.restype = ctypes.c_int32
    return function, last


@overload
def _call(name: str, form: str, layout: str, args: tuple[Any, ...], out: Literal["d"]) -> float: ...


@overload
def _call(
    name: str, form: str, layout: str, args: tuple[Any, ...], out: Literal["q"]
) -> Fraction: ...


@overload
def _call(
    name: str, form: str, layout: str, args: tuple[Any, ...], out: Literal["R"]
) -> _functions.Rating: ...


@overload
def _call(
    name: str, form: str, layout: str, args: tuple[Any, ...], out: Literal["P", "K"]
) -> tuple[float, float]: ...


@overload
def _call(name: str, form: str, layout: str, args: tuple[Any, ...], out: str) -> object: ...


def _call(name: str, form: str, layout: str, args: tuple[Any, ...], out: str) -> object:
    """Call the plain, f32, ratio or integer form by the types of the real arguments."""
    _reject_bool(args)
    reals = [a for a, k in zip(args, layout, strict=True) if k == "x"]
    if form == "i64":
        if not all(isinstance(r, int) for r in reals):
            msg = "the integer form takes int only"
            raise TypeError(msg)
    elif reals and all(_is_f32(r) for r in reals):
        return _functions.PUBLIC[name + "_f32"](*args)
    elif any(isinstance(r, float) for r in reals):
        plain = [_as_float(a) if k == "x" else a for a, k in zip(args, layout, strict=True)]
        return _functions.PUBLIC[name](*plain)
    values = [
        _ratio_of(a) if k == "x" and form == "ratio" else a
        for a, k in zip(args, layout, strict=True)
    ]
    if form == "i64":
        values = [_whole(a) if k == "x" else a for a, k in zip(args, layout, strict=True)]
    if layout.startswith("a"):
        values = [int(values[0]), values[-1], *values[1:-1]]
    function, result = _prototype(f"rm_hx_{name}_{form}", layout, out)
    slot = result()
    detail = ErrorDetail()
    check(function(*values, ctypes.byref(slot), ctypes.byref(detail)), detail)
    return _result(slot, out)


def _result(slot: object, out: str) -> object:
    native = cast("Any", slot)
    if out == "q":
        return Fraction(native.num, native.den)
    if out == "R":
        return _functions.Rating(native.duty, native.t_hot_out, native.t_cold_out)
    if out == "K":
        return (native.ntu, native.effectiveness)
    if out == "P":
        return (native[0], native[1])
    return native.value


def _make(name: str, form: str, params: str, layout: str, out: str) -> Callable[..., object]:
    """Build a large signature in the same way as the existing plain bindings."""
    hints = {
        "a": _functions.Arrangement,
        "u": int,
        "x": int if form == "i64" else int | Fraction | float,
    }
    parameters = [
        inspect.Parameter(
            label,
            inspect.Parameter.POSITIONAL_OR_KEYWORD,
            annotation=hints[kind],
            default=1 if kind == "u" and layout.startswith("a") else inspect.Parameter.empty,
        )
        for label, kind in zip(params.split(), layout, strict=True)
    ]
    returns = {
        "d": float,
        "q": Fraction,
        "P": tuple[float, float],
        "K": tuple[float, float],
        "R": _functions.Rating,
    }
    signature = inspect.Signature(parameters, return_annotation=returns[out])

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        return _call(name, form, layout, tuple(bound.arguments.values()), out)

    for attribute, value in {
        "__name__": f"{name}_{form}",
        "__qualname__": f"{name}_{form}",
        "__module__": "pyrmathhthx.number_forms",
        "__doc__": f"Call `{name}` with {form} inputs.",
        "__signature__": signature,
        "__annotations__": {**{p.name: p.annotation for p in parameters}, "return": returns[out]},
    }.items():
        setattr(invoke, attribute, value)
    return invoke
