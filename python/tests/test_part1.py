# Copyright (c) 2026 Kevin J. Rice
"""Tests of the ctypes package, part 1 (run by tools/gate.sh)."""

import ast
import ctypes
import inspect
import math
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_ht_hx as hx
from ricemath_ht_hx import _functions, _native
from ricemath_ht_hx._errors import KINDS
from ricemath_ht_hx._native import _KINDS

ROOT = Path(__file__).resolve().parents[2]
# Function numbers of the rows of fixture_results (the Rust core run of the gate) for this row.
NUMBERS = {
    0: "crossflow_cmax_mixed_effectiveness",
    1: "crossflow_cmin_mixed_effectiveness",
    2: "crossflow_both_mixed_effectiveness",
    3: "crossflow_cmax_mixed_ntu",
    4: "crossflow_cmin_mixed_ntu",
    7: "crossflow_unmixed_effectiveness",
    9: "crossflow_unmixed_ntu",
    10: "counterflow_ntu",
    11: "parallel_flow_ntu",
    12: "phase_change_ntu",
    13: "shell_tube_correction_factor",
    14: "shell_tube_max_p",
}
Row = tuple[str, str, list[float], list[float], int]


def expect(condition: object, what: str) -> None:
    """Fail the test with `what` when `condition` is false."""
    if not condition:
        pytest.fail(what)


def _numbers(text: str) -> list[float]:
    if text == "-":
        return []
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]


def _rows(numbers: dict[int, str] = NUMBERS) -> list[Row]:
    """Return the rows of the Rust results: precision, name, arguments, values, status."""
    path = os.environ.get("RICEMATH_HT_HX_RESULTS")
    if not path:
        return []
    rows = []
    for line in Path(path).read_text(encoding="ascii").splitlines():
        f = line.split("\t")
        if f[0] == "R" and int(f[2]) in numbers:
            rows.append((f[1], numbers[int(f[2])], _numbers(f[4]), _numbers(f[5]), int(f[6])))
    return rows


def _first(count: int, *, valid: bool, numbers: dict[int, str] = NUMBERS) -> list[Row]:
    """Return the first `count` rows of each function and precision, valid or with a status."""
    seen: dict[tuple[str, str], int] = {}
    picked = []
    for row in _rows(numbers):
        key = (row[0], row[1])
        if (row[4] == 0) is valid and seen.get(key, 0) < count:
            seen[key] = seen.get(key, 0) + 1
            picked.append(row)
    return picked


def _call(name: str, args: list[float]) -> float | tuple[float, float] | hx.Rating:
    kinds = _native.PROTOTYPES[f"rm_hx_{name}"].split(">")[0]
    values = [int(a) if k in "iu" else a for a, k in zip(args, kinds, strict=True)]
    if kinds.startswith("iu"):
        values.append(values.pop(1))
    return getattr(hx, name)(*values)


def _bits(value: float) -> bytes:
    return struct.pack(">d", value)


def _twin(precision: str, name: str) -> str:
    return name + ("_f32" if precision == "f32" else "")


# The expected bits are those of the Rust core, from one run of the fixture_results example
# that the gate makes; they are not typed here. The f32 values are the f32 result as f64.
@pytest.mark.parametrize(("precision", "name", "args", "values", "status"), _first(2, valid=True))
def test_function_returns_rust_core_bits(
    precision: str,
    name: str,
    args: list[float],
    values: list[float],
    status: int,
) -> None:
    """Given the Rust core bits, when the function runs, then the bits are equal."""
    expect(status == 0, "row is valid")
    result = _call(_twin(precision, name), args)
    assert isinstance(result, float)
    expect(_bits(result) == _bits(values[0]), "bits differ")


@pytest.mark.parametrize("name", [n + s for n in NUMBERS.values() for s in ("", "_f32")])
def test_error_has_status_name_reason_and_position_of_c(name: str) -> None:
    """Given a NaN input, when the function runs, then the error holds the C code and detail."""
    function = getattr(hx, name)
    params = inspect.signature(function).parameters.values()
    args = [1 if p.annotation in (int, hx.Arrangement) else math.nan for p in params]
    kinds, output = _native.PROTOTYPES[f"rm_hx_{name}"].split(">")
    raw_out = _KINDS[output]()
    c_args = [args[0], args[-1], *args[1:-1]] if kinds.startswith("iu") else args
    detail = _native.ErrorDetail()
    c_function = getattr(_native.load(), f"rm_hx_{name}")
    code = c_function(*c_args, ctypes.byref(raw_out), ctypes.byref(detail))
    expect(code != 0, "the C call fails")
    with pytest.raises(KINDS[code % 256]) as caught:
        function(*args)
    error = caught.value
    expect(error.status == code, "status")
    expect(error.name == detail.field.decode(), "name")
    expect(error.reason == detail.reason.decode(), "reason")
    expect(error.position == ((code >> 8) - 1 if code >= 256 else None), "position")
    expect(isinstance(error, ValueError) is (error.kind == 1), "ValueError for invalid input")
    expect(isinstance(error, ArithmeticError) is (error.kind in {2, 3}), "ArithmeticError")


def test_error_rows_of_rust_run_keep_status() -> None:
    """Given the error rows of the Rust run, when the call repeats, then the status matches."""
    for precision, name, args, _values, status in _first(1, valid=False):
        with pytest.raises(hx.HtHxError) as caught:
            _call(_twin(precision, name), args)
        expect(caught.value.status == status, "status of the Rust row")


def test_stub_names_and_parameters_match() -> None:
    """Given __all__, when the stub is parsed, then each name and its parameters are in it."""
    tree = ast.parse((ROOT / "python/ricemath_ht_hx/__init__.pyi").read_text(encoding="utf-8"))
    functions = {
        n.name: [a.arg for a in n.args.args] for n in tree.body if isinstance(n, ast.FunctionDef)
    }
    # Precision twins in the stub reuse the same typed signature.
    aliases = {
        n.targets[0].id: n.value.id
        for n in tree.body
        if isinstance(n, ast.Assign)
        and isinstance(n.targets[0], ast.Name)
        and isinstance(n.value, ast.Name)
    }
    functions.update({name: functions[target] for name, target in aliases.items()})
    names = {n.name for n in tree.body if isinstance(n, ast.ClassDef | ast.FunctionDef)}
    names |= aliases.keys()
    names |= {
        n.target.id
        for n in tree.body
        if isinstance(n, ast.AnnAssign) and isinstance(n.target, ast.Name)
    }
    public = vars(hx)["__all__"]
    for name in public:
        expect(name in names, f"{name} is not in the stub")
        if name in functions:
            got = list(inspect.signature(getattr(hx, name)).parameters)
            expect(got == functions[name], f"parameters of {name}")
    expect(set(_functions.PUBLIC) <= set(public), "every function is in __all__")


def test_version_equals_cargo_toml() -> None:
    """Given Cargo.toml, when the package loads, then __version__ is its version."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    expect(match, "Cargo.toml has a version")
    expect(match and hx.__version__ == match.group(1), "version differs")


def test_missing_library_fails_the_import() -> None:
    """Given a missing library file, when the package is imported, then LibraryNotFoundError."""
    env = {
        **os.environ,
        "RICEMATH_HT_HX_LIB": str(ROOT / "target/python/missing.so"),
        "PYTHONPATH": str(ROOT / "python"),
    }
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_ht_hx"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    expect(run.returncode != 0, "the import fails")
    expect("LibraryNotFoundError" in run.stderr, "the error is LibraryNotFoundError")
