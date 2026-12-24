# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: C901, PLR0912, PLR0913, PLR0915, PLR0917, FBT001, ARG001, SLOT001, PYI034
# One call with many plain arguments; the C `_propagate` call has this shape by design.
"""Uncertain-number path of the public functions.

The plain path of a function never imports or calls this module's work. Only when an
argument is not a plain number and has the attributes `nominal` and `std_dev` does the
function come here. The package does not import any uncertainty package.
"""

import ctypes
import math
import warnings
from dataclasses import dataclass, fields

from pyrmathhthx._errors import HtHxError, NoValueError, check
from pyrmathhthx._native import ErrorDetail, load


class NearLimitWarning(UserWarning):
    """An input is near a limit of the function; the result is still full."""


@dataclass(frozen=True)
class RatingU:
    """Rating with an uncertain number in each field; `unavailable` maps field to reason."""

    duty: object
    t_hot_out: object
    t_cold_out: object
    unavailable: dict

    def __repr__(self) -> str:
        """Show the fields and the reasons."""
        parts = ", ".join(f"{f.name}={getattr(self, f.name)!r}" for f in fields(self))
        return f"RatingU({parts})"


class TupleU(tuple):
    """Tuple of uncertain numbers with an `unavailable` mapping."""

    unavailable: dict

    def __new__(cls, items: tuple, unavailable: dict) -> "TupleU":
        """Make the tuple and keep the mapping."""
        self = super().__new__(cls, items)
        self.unavailable = unavailable
        return self

    def __repr__(self) -> str:
        """Show the items and the reasons."""
        return f"TupleU({tuple.__repr__(self)}, unavailable={self.unavailable!r})"


_PLAIN = frozenset({float, int, bool})


def any_uncertain(values: list, exact: frozenset = frozenset()) -> bool:
    """Find an argument that is not a plain number and has `nominal` and `std_dev`."""
    for v in values:
        if v.__class__ not in _PLAIN and v.__class__ not in exact and is_uncertain(v):
            return True
    return False


def is_uncertain(value: object) -> bool:
    """Say whether the object has the attributes `nominal` and `std_dev`."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _propagate(c_name: str, single: bool, arranged: bool, tail: bool, n: int, m: int):  # noqa: ANN202
    lib = load()
    base = c_name.removesuffix("_f32")
    function = getattr(lib, f"{base}_propagate" + ("_f32" if single else ""))
    t = ctypes.c_float if single else ctypes.c_double
    p = ctypes.POINTER(t)
    argtypes = []
    if arranged:
        argtypes += [ctypes.c_int32, ctypes.c_uint32]
    argtypes += [p, p, p]
    if tail:
        argtypes.append(ctypes.c_uint32)
    argtypes += [p, p, ctypes.POINTER(ctypes.c_int32), p, ctypes.POINTER(ErrorDetail)]
    function.restype = ctypes.c_int32
    function.argtypes = argtypes
    return function, t


def _corr(xs: list, us: list, n: int) -> list | None:
    """Row-major correlation matrix from the covariance function of the type, or None."""
    rows = [1.0 if i == j else 0.0 for i in range(n) for j in range(n)]
    found = False
    for i in range(n):
        cov = getattr(xs[i], "covariance", None)
        for j in range(n):
            if i == j or cov is None or not callable(cov) or xs[j] is None:
                continue
            if us[i] > 0.0 and us[j] > 0.0 and is_uncertain(xs[j]):
                r = float(cov(xs[j])) / (us[i] * us[j])
                rows[i * n + j] = r
                found = True
    return rows if found else None


def uncertain_call(
    name: str,
    c_name: str,
    single: bool,
    arranged: bool,
    kinds: str,
    out_kind: str,
    names: list,
    values: list,
    rating_class: type,
) -> object:
    """Run the `_propagate` call and build the uncertain result."""
    reals = [(k, v) for k, v in zip(kinds, values, strict=True) if k in "df"]
    for k, v, nm in zip(kinds, values, names, strict=True):
        if k in "iu" and is_uncertain(v):
            msg = f"{nm}: an uncertain number is not allowed here; it must be an exact integer"
            raise TypeError(msg)
    ints = [int(v) for k, v in zip(kinds, values, strict=True) if k in "iu"]
    real_names = [nm for nm, k in zip(names, kinds, strict=True) if k in "df"]
    n = len(reals)
    m = {"d": 1, "f": 1, "P": 2, "p": 2, "K": 2, "k": 2, "R": 3, "r": 3}[out_kind]
    xs, vals, stds = [], [], []
    for (_, v), nm in zip(reals, real_names, strict=True):
        if is_uncertain(v):
            xs.append(v)
            vals.append(float(v.nominal))
            stds.append(float(v.std_dev))
        elif isinstance(v, (int, float)):
            xs.append(None)
            vals.append(float(v))
            stds.append(0.0)
        else:
            msg = f"{nm}: expected a number or an uncertain number, got {type(v).__name__}"
            raise TypeError(msg)
    tail = kinds.endswith(("u", "i")) and not arranged
    function, t = _propagate(c_name, single, arranged, tail, n, m)
    rows = _corr(xs, stds, n)
    arr = t * n
    c_corr = (t * (n * n))(*rows) if rows else None
    ov, os_, og = (t * m)(), (t * m)(), (t * (m * n))()
    on = (ctypes.c_int32 * m)()
    detail = ErrorDetail()
    lead = [ints[0], ints[1]] if arranged else []
    trail = [ints[0]] if tail else []
    check(
        function(
            *lead, arr(*vals), arr(*stds), c_corr, *trail, ov, os_, on, og, ctypes.byref(detail)
        ),
        detail,
    )
    lib = load()
    lib.rm_ht_hx_note_text.restype = ctypes.c_char_p
    lib.rm_ht_hx_note_text.argtypes = [ctypes.c_int32]
    if out_kind in "Rr":
        outs = ("duty", "t_hot_out", "t_cold_out")
    elif out_kind in "Kk":
        outs = ("ntu", "effectiveness")
    elif out_kind in "Pp":
        outs = ("first", "second")
    else:
        outs = (name,)
    results, unavailable = [], {}
    for k in range(m):
        kind, pos = on[k] & 255, (on[k] >> 8) - 1
        if kind == 2:
            unavailable[outs[k]] = lib.rm_ht_hx_note_text(on[k]).decode()
            results.append(None)
            continue
        g = [og[k * n + i] for i in range(n)]
        if kind == 1:
            who = real_names[pos] if 0 <= pos < n else name
            warnings.warn(NearLimitWarning(f"{name}: input {who} is near a limit"), stacklevel=4)
        u = 0.0
        for i in range(n):
            for j in range(n):
                r = (1.0 if i == j else 0.0) if rows is None else rows[i * n + j]
                u += g[i] * g[j] * stds[i] * stds[j] * r
        u = math.sqrt(max(u, 0.0))
        scale = os_[k] / u if kind == 1 and u > 0.0 else 1.0
        result = ov[k]
        for i in range(n):
            if xs[i] is not None:
                result = result + (g[i] * scale) * (xs[i] - xs[i].nominal)
        results.append(result)
    if len(unavailable) == m:
        reason = "; ".join(f"{f}: {r}" for f, r in unavailable.items())
        detail = ErrorDetail()
        detail.field = b"output"
        detail.reason = reason.encode()[:127]
        raise NoValueError(2, detail)
    if m == 1:
        return results[0]
    if out_kind in "Rr":
        return rating_class(*results, unavailable)
    return TupleU(tuple(results), unavailable)


__all__ = ["HtHxError", "NearLimitWarning", "RatingU", "TupleU", "is_uncertain", "uncertain_call"]
