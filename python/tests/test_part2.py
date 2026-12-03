# Copyright (c) 2026 Kevin J. Rice
"""Bit and error replays for the LMTD, shell, flow and rating bindings."""

import ctypes
import os
import struct
from collections import Counter
from pathlib import Path

import pytest
import ricemath_ht_hx as hx
from ricemath_ht_hx import _native
from ricemath_ht_hx._errors import KINDS
from ricemath_ht_hx._native import _KINDS

from .test_part1 import _numbers, _twin, expect

# The gate's fixture_results example calls the Rust core and writes hexadecimal bits.
# These are binding comparisons, not hand-written oracle fixture values.
NAMES = (
    "log_mean_temperature_difference",
    "counterflow_lmtd",
    "parallel_flow_lmtd",
    "p_and_r",
    "mean_temperature_difference",
    "ua_from_temperatures",
    "shell_tube_effectiveness",
    "shell_tube_ntu",
    "series_counterflow_effectiveness",
    "series_counterflow_unit_effectiveness",
    "series_parallel_effectiveness",
    "series_parallel_unit_effectiveness",
    "counterflow_effectiveness",
    "parallel_flow_effectiveness",
    "phase_change_effectiveness",
    "counterflow_temperatures_at",
    "parallel_flow_temperatures_at",
    "effectiveness",
    "rate",
    "ntu",
    "size_ua",
)
Row = tuple[str, str, list[float], list[float], int]


def _rows() -> list[Row]:
    """Read independent core results, keeping two valid inputs per function and precision."""
    path = os.environ.get("RICEMATH_HT_HX_RESULTS")
    if not path:
        return []
    rows = []
    seen: Counter[tuple[str, str]] = Counter()
    for line in Path(path).read_text(encoding="ascii").splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or not 16 <= int(fields[2]) <= 36:
            continue
        precision, name = fields[1], NAMES[int(fields[2]) - 16]
        status = int(fields[6])
        key = (precision, name)
        if status or seen[key] < 2:
            rows.append((precision, name, _numbers(fields[4]), _numbers(fields[5]), status))
            if not status:
                seen[key] += 1
    return rows


ROWS = _rows()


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
    expect(counts == Counter({(p, n): 2 for p in ("f64", "f32") for n in NAMES}), "coverage")


@pytest.mark.parametrize(("precision", "name", "args", "values", "status"), ROWS)
def test_function_returns_core_bits_or_status(
    precision: str, name: str, args: list[float], values: list[float], status: int
) -> None:
    """Given Rust results, when a binding runs, then every result bit or error status matches."""
    function = getattr(hx, _twin(precision, name))
    arguments = _arguments(name, precision, args)
    if status:
        with pytest.raises(hx.HtHxError) as caught:
            function(*arguments)
        expect(caught.value.status == status, "Rust status")
        return
    result = function(*arguments)
    if isinstance(result, hx.Rating):
        actual = (result.duty, result.t_hot_out, result.t_cold_out)
    else:
        actual = result if isinstance(result, tuple) else (result,)
    # Compare f32 at its native width, including signed zero, using struct.pack("<f", v).
    fmt = "<f" if precision == "f32" else "<d"
    expect(len(actual) == len(values), "result length")
    expect(
        [struct.pack(fmt, v) for v in actual] == [struct.pack(fmt, v) for v in values],
        "Rust core bits",
    )


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_error_copies_class_status_and_detail(name: str, precision: str) -> None:
    """Given invalid inputs, when the binding fails, then its exception copies that C call."""
    twin = _twin(precision, name)
    kinds, out_kind = _native.PROTOTYPES[f"rm_hx_{twin}"].split(">")
    args = [0 if k in "iu" else float("nan") for k in kinds]
    out = _KINDS[out_kind]()
    detail = _native.ErrorDetail()
    code = getattr(_native.load(), f"rm_hx_{twin}")(*args, ctypes.byref(out), ctypes.byref(detail))
    expect(code != 0, "C call fails")
    with pytest.raises(KINDS[code % 256]) as caught:
        getattr(hx, twin)(*_arguments(name, precision, args))
    error = caught.value
    expect(type(error) is KINDS[code % 256], "exception class")
    expect(error.status == code, "status")
    expect(error.name == detail.field.decode(), "name")
    expect(error.reason == detail.reason.decode(), "reason")
    expect(error.position == ((code >> 8) - 1 if code >= 256 else None), "position")
