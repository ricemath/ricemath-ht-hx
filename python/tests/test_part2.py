# Copyright (c) 2026 Kevin J. Rice
"""Bit and error replays for the LMTD, shell, flow and rating bindings."""

import struct
from collections import Counter

import pytest
import ricemath_ht_hx as hx
from ricemath_ht_hx import _functions, _native

from .test_part1 import (
    _first,
    _twin,
    expect,
)
from .test_part1 import (
    test_error_has_status_name_reason_and_position_of_c as check_error,
)

# The gate's fixture_results example calls the Rust core and writes hexadecimal bits.
# These are binding comparisons, not hand-written oracle fixture values.
NAMES = tuple(name for name, _params in _functions.FUNCTIONS[12:])


ROWS = _first(2, valid=True, numbers=dict(enumerate(NAMES, 16)))


def _arguments(name: str, precision: str, args: list[float]) -> list[float | int]:
    """Move C's shell count to the Python optional last parameter and cast integer inputs."""
    kinds = _native.PROTOTYPES[f"rm_hx_{_twin(precision, name)}"].split(">")[0]
    values = [int(a) if k in "iu" else a for a, k in zip(args, kinds, strict=True)]
    if kinds.startswith("iu"):
        values.append(values.pop(1))
    return values


def test_every_function_has_two_core_inputs() -> None:
    """Given the Rust run, when rows are selected, then all 42 bindings have two valid inputs."""
    counts = Counter((p, n) for p, n, _a, _v, s in ROWS if not s)
    expect(len(NAMES) == 21, "21 part 2 functions")
    expect(counts == Counter({(p, n): 2 for p in ("f64", "f32") for n in NAMES}), "coverage")


@pytest.mark.parametrize(("precision", "name", "args", "values", "status"), ROWS)
def test_function_returns_core_bits(
    precision: str, name: str, args: list[float], values: list[float], status: int
) -> None:
    """Given Rust results, when a binding runs, then every result bit matches."""
    function = getattr(hx, _twin(precision, name))
    arguments = _arguments(name, precision, args)
    expect(status == 0, "valid Rust row")
    result = function(*arguments)
    if isinstance(result, hx.Rating):
        result = (result.duty, result.t_hot_out, result.t_cold_out)
    actual = result if isinstance(result, tuple) else (result,)
    # Compare f32 at its native width, including signed zero, using struct.pack("<f", v).
    fmt = "<f" if precision == "f32" else "<d"
    expect(len(actual) == len(values), "result length")
    expect(
        [struct.pack(fmt, v) for v in actual] == [struct.pack(fmt, v) for v in values],
        "Rust core bits",
    )


@pytest.mark.parametrize("name", [n + s for n in NAMES for s in ("", "_f32")])
def test_error_copies_class_status_and_detail(name: str) -> None:
    """Given invalid inputs, when the binding fails, then its exception copies that C call."""
    check_error(name)
