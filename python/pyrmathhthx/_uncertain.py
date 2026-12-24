# Copyright (c) 2026 Kevin J. Rice
"""Uncertain-number path of the public functions.

The plain path of a function does not use this module's work. Only when an argument is not
a plain number and has the attributes `nominal` and `std_dev` does the function come here.
The package does not import any uncertainty package.
"""

import ctypes
import math
import warnings
from collections.abc import Callable, Iterator
from dataclasses import dataclass, fields, replace
from typing import Any, cast

from pyrmathhthx._errors import NoValueError, check
from pyrmathhthx._native import ErrorDetail, load

_PLAIN = frozenset({float, int, bool})
_OUTPUTS = {"d": 1, "f": 1, "P": 2, "p": 2, "K": 2, "k": 2, "R": 3, "r": 3}
_UNAVAILABLE = 2  # note kind: the output is unavailable
_NEAR_LIMIT = 1  # note kind: an input is near a limit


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


class TupleU:
    """Fixed sequence of uncertain numbers with an `unavailable` mapping."""

    __slots__ = ("_items", "unavailable")

    def __init__(self, items: tuple, unavailable: dict) -> None:
        """Keep the items and the mapping."""
        self._items = items
        self.unavailable = unavailable

    def __len__(self) -> int:
        """Return the number of items."""
        return len(self._items)

    def __getitem__(self, index: int) -> object:
        """Return one item."""
        return self._items[index]

    def __iter__(self) -> Iterator[object]:
        """Iterate the items."""
        return iter(self._items)

    def __repr__(self) -> str:
        """Show the items and the reasons."""
        return f"TupleU({self._items!r}, unavailable={self.unavailable!r})"


@dataclass(frozen=True)
class Spec:
    """What the call needs to know about one public function."""

    name: str
    c_name: str
    single: bool
    arranged: bool
    kinds: str  # kind letters of the Python parameters, in order
    out_kind: str
    params: tuple


def is_uncertain(value: object) -> bool:
    """Say whether the object has the attributes `nominal` and `std_dev`."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def any_uncertain(values: list, exact: frozenset = frozenset()) -> bool:
    """Find an argument that is not a plain number and has `nominal` and `std_dev`."""
    for v in values:
        if v.__class__ not in _PLAIN and v.__class__ not in exact and is_uncertain(v):
            return True
    return False


def _propagate(spec: Spec) -> tuple[Callable[..., int], Any]:
    """Return the C `_propagate` function with its argument types, and the float type."""
    base = spec.c_name.removesuffix("_f32")
    function = getattr(load(), f"{base}_propagate" + ("_f32" if spec.single else ""))
    t = ctypes.c_float if spec.single else ctypes.c_double
    p = ctypes.POINTER(t)
    tail = spec.kinds.endswith("u") and not spec.arranged
    argtypes = [ctypes.c_int32, ctypes.c_uint32] if spec.arranged else []
    argtypes += [p, p, p, *([ctypes.c_uint32] if tail else [])]
    argtypes += [p, p, ctypes.POINTER(ctypes.c_int32), p, ctypes.POINTER(ErrorDetail)]
    function.restype = ctypes.c_int32
    function.argtypes = argtypes
    return function, t


def _corr(xs: list, us: list) -> list | None:
    """Row-major correlation matrix from the covariance function of the type, or None."""
    n = len(xs)
    rows = [1.0 if i == j else 0.0 for i in range(n) for j in range(n)]
    found = False
    for i, j in ((i, j) for i in range(n) for j in range(n) if i != j):
        cov: Any = getattr(xs[i], "covariance", None)
        if cov is not None and callable(cov) and us[i] > 0.0 and us[j] > 0.0 and xs[j] is not None:
            rows[i * n + j] = float(cast("Any", cov(xs[j]))) / (us[i] * us[j])
            found = True
    return rows if found else None


def _inputs(spec: Spec, values: list) -> tuple[list, list, list, list]:
    """Split the arguments into uncertain objects, values, std_devs and exact integers."""
    xs, vals, stds, ints = [], [], [], []
    for kind, v, name in zip(spec.kinds, values, spec.params, strict=True):
        if kind in "iu":
            if is_uncertain(v):
                msg = f"{name}: an uncertain number is not allowed here; use an exact integer"
                raise TypeError(msg)
            ints.append(int(v))
        elif is_uncertain(v):
            xs.append(v)
            vals.append(float(v.nominal))
            stds.append(float(v.std_dev))
        elif isinstance(v, int | float):
            xs.append(None)
            vals.append(float(v))
            stds.append(0.0)
        else:
            msg = f"{name}: expected a number or an uncertain number, got {type(v).__name__}"
            raise TypeError(msg)
    return xs, vals, stds, ints


def _run(spec: Spec, vals: list, stds: list, rows: list | None, ints: list) -> tuple:
    """Call the C function; return value, std_dev, note and gradient arrays."""
    n, m = len(vals), _OUTPUTS[spec.out_kind]
    function, t = _propagate(spec)
    c_corr = (t * (n * n))(*rows) if rows else None
    ov, os_, og = (t * m)(), (t * m)(), (t * (m * n))()
    on = (ctypes.c_int32 * m)()
    detail = ErrorDetail()
    head = ints if spec.arranged else []
    tail = [] if spec.arranged else ints
    arrays = ((t * n)(*vals), (t * n)(*stds), c_corr)
    check(function(*head, *arrays, *tail, ov, os_, on, og, ctypes.byref(detail)), detail)
    return ov, os_, on, og


def _field_names(spec: Spec) -> tuple:
    if spec.out_kind in "Rr":
        return ("duty", "t_hot_out", "t_cold_out")
    if spec.out_kind in "Kk":
        return ("ntu", "effectiveness")
    if spec.out_kind in "Pp":
        return ("first", "second")
    return (spec.name,)


def _linear_std(g: list, stds: list, rows: list | None) -> float:
    """Return sqrt(sum g[i] g[j] u[i] u[j] r[i][j])."""
    n = len(g)
    total = 0.0
    for i in range(n):
        for j in range(n):
            r = (1.0 if i == j else 0.0) if rows is None else rows[i * n + j]
            total += g[i] * g[j] * stds[i] * stds[j] * r
    return math.sqrt(max(total, 0.0))


def _one(spec: Spec, k: int, parts: tuple) -> object:
    """Make the uncertain value of output `k`, with the near_limit warning for a note."""
    xs, stds, rows, (ov, os_, on, og) = parts
    n = len(xs)
    g = [og[k * n + i] for i in range(n)]
    scale = 1.0
    if on[k] & 255 == _NEAR_LIMIT:
        position = (on[k] >> 8) - 1
        who = spec.params[position] if 0 <= position < n else spec.name
        warnings.warn(NearLimitWarning(f"{spec.name}: input {who} is near a limit"), stacklevel=5)
        u = _linear_std(g, stds, rows)
        scale = os_[k] / u if u > 0.0 else 1.0
    result = ov[k]
    for i in range(n):
        if xs[i] is not None:
            result = result + (g[i] * scale) * (xs[i] - xs[i].nominal)
    return result


def uncertain_call(spec: Spec, values: list, rating_class: type) -> object:
    """Run the `_propagate` call and build the uncertain result."""
    xs, vals, stds, ints = _inputs(spec, values)
    real_params = [p for k, p in zip(spec.kinds, spec.params, strict=True) if k in "df"]
    rows = _corr(xs, stds)
    out = _run(spec, vals, stds, rows, ints)
    names, on = _field_names(spec), out[2]
    lib = load()
    lib.rm_ht_hx_note_text.restype = ctypes.c_char_p
    lib.rm_ht_hx_note_text.argtypes = [ctypes.c_int32]
    inner = replace(spec, params=tuple(real_params))
    results, unavailable = [], {}
    for k in range(len(names)):
        if on[k] & 255 == _UNAVAILABLE:
            unavailable[names[k]] = lib.rm_ht_hx_note_text(on[k]).decode()
            results.append(None)
        else:
            results.append(_one(inner, k, (xs, stds, rows, out)))
    if len(unavailable) == len(names):
        reason = "; ".join(f"{f}: {r}" for f, r in unavailable.items()).encode()[:127]
        detail = ErrorDetail(field=b"output", reason=reason)
        raise NoValueError(2, detail)
    if len(names) == 1:
        return results[0]
    if spec.out_kind in "Rr":
        return rating_class(*results, unavailable)
    return TupleU(tuple(results), unavailable)
