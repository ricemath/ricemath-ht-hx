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
INTEGER_LAST = {"shell_tube_correction_factor", "shell_tube_max_p"}


def _rows() -> list[tuple[str, str, list[float], list[float], int]]:
    """Rows of the Rust results: precision, name, arguments, values, status."""
    path = os.environ.get("RICEMATH_HT_HX_RESULTS")
    if not path:
        return []
    rows = []
    for line in Path(path).read_text(encoding="ascii").splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or int(fields[2]) not in NUMBERS:
            continue

        def numbers(text: str) -> list[float]:
            if text == "-":
                return []
            return [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]

        rows.append(
            (fields[1], NUMBERS[int(fields[2])], numbers(fields[4]), numbers(fields[5]), int(fields[6])),
        )
    return rows


def _first(count: int, *, valid: bool) -> list[tuple[str, str, list[float], list[float], int]]:
    """The first `count` rows of each function and precision, valid or with a status."""
    seen: dict[tuple[str, str], int] = {}
    picked = []
    for row in _rows():
        if (row[4] == 0) is valid and seen.get((row[0], row[1]), 0) < count:
            seen[row[0], row[1]] = seen.get((row[0], row[1]), 0) + 1
            picked.append(row)
    return picked


def _call(name: str, args: list[float]) -> float:
    ints = [int(a) if i == len(args) - 1 and name in INTEGER_LAST else a for i, a in enumerate(args)]
    return getattr(hx, name)(*ints)


def _bits(value: float) -> bytes:
    return struct.pack(">d", value)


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
    assert status == 0
    twin = name + ("_f32" if precision == "f32" else "")
    assert _bits(_call(twin, args)) == _bits(values[0])


@pytest.mark.parametrize("name", [n + s for n in NUMBERS.values() for s in ("", "_f32")])
def test_error_has_status_name_reason_and_position_of_c(name: str) -> None:
    """Given a NaN input, when the function runs, then the error holds the C code and detail."""
    function = getattr(hx, name)
    params = list(inspect.signature(function).parameters.values())
    args = [1 if p.annotation is int else math.nan for p in params]
    kinds = _native.PROTOTYPES[f"rm_hx_{name}"].split(">")[0]
    raw_out = ctypes.c_double() if not name.endswith("_f32") else ctypes.c_float()
    detail = _native.ErrorDetail()
    code = getattr(_native.load(), f"rm_hx_{name}")(*args, ctypes.byref(raw_out), ctypes.byref(detail))
    assert code != 0
    assert len(kinds) == len(args)
    with pytest.raises(hx.HtHxError) as caught:
        function(*args)
    error = caught.value
    assert error.status == code
    assert error.name == detail.field.decode()
    assert error.reason == detail.reason.decode()
    assert error.position == (code >> 8) - 1
    assert isinstance(error, ValueError) is (error.kind == 1)
    assert isinstance(error, ArithmeticError) is (error.kind in {2, 3})


def test_error_from_rust_rows_keeps_status_and_name() -> None:
    """Given the error rows of the Rust run, when the call repeats, then status and name match."""
    for precision, name, args, _values, status in _first(1, valid=False):
        twin = name + ("_f32" if precision == "f32" else "")
        with pytest.raises(hx.HtHxError) as caught:
            _call(twin, args)
        assert caught.value.status == status


def test_stub_names_and_parameters_match() -> None:
    """Given __all__, when the stub is parsed, then each name and its parameters are in it."""
    tree = ast.parse((ROOT / "python/ricemath_ht_hx/__init__.pyi").read_text(encoding="utf-8"))
    functions = {n.name: [a.arg for a in n.args.args] for n in tree.body if isinstance(n, ast.FunctionDef)}
    names = {n.name for n in tree.body if isinstance(n, (ast.ClassDef, ast.FunctionDef))}
    names |= {n.target.id for n in tree.body if isinstance(n, ast.AnnAssign) and isinstance(n.target, ast.Name)}
    for name in hx.__all__:
        assert name in names
        if name in functions:
            assert list(inspect.signature(getattr(hx, name)).parameters) == functions[name]
    assert set(_functions.PUBLIC) <= set(hx.__all__)


def test_version_equals_cargo_toml() -> None:
    """Given Cargo.toml, when the package loads, then __version__ is its version."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    assert match
    assert hx.__version__ == match.group(1)


def test_missing_library_fails_the_import() -> None:
    """Given a missing library file, when the package is imported, then LibraryNotFoundError."""
    env = {**os.environ, "RICEMATH_HT_HX_LIB": str(ROOT / "target/python/missing.so")}
    env["PYTHONPATH"] = str(ROOT / "python")
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_ht_hx"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
