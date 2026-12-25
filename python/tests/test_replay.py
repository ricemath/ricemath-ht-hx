# Copyright (c) 2026 Kevin J. Rice
"""Replay every Rust fixture call through the Python package without losing bits."""

import inspect
import os
import re
import struct
from dataclasses import dataclass
from pathlib import Path

import pyrmathhthx as hx
import pytest

# Rust FUNCTION_NAMES order; integer positions refer to the emitted argument list.
# Arrangement dispatchers move shell_passes from position 1 to the Python last argument.
FUNCTIONS = (
    ("crossflow_cmax_mixed_effectiveness", ()),
    ("crossflow_cmin_mixed_effectiveness", ()),
    ("crossflow_both_mixed_effectiveness", ()),
    ("crossflow_cmax_mixed_ntu", ()),
    ("crossflow_cmin_mixed_ntu", ()),
    ("crossflow_both_mixed_peak", ()),
    ("crossflow_both_mixed_ntu", ()),
    ("crossflow_unmixed_effectiveness", ()),
    ("crossflow_unmixed_effectiveness_approx", ()),
    ("crossflow_unmixed_ntu", ()),
    ("counterflow_ntu", ()),
    ("parallel_flow_ntu", ()),
    ("phase_change_ntu", ()),
    ("shell_tube_correction_factor", (2,)),
    ("shell_tube_max_p", (1,)),
    ("correction_factor", (0, 1)),
    ("log_mean_temperature_difference", ()),
    ("counterflow_lmtd", ()),
    ("parallel_flow_lmtd", ()),
    ("p_and_r", ()),
    ("mean_temperature_difference", (0, 1)),
    ("ua_from_temperatures", (0, 1)),
    ("shell_tube_effectiveness", (2,)),
    ("shell_tube_ntu", (2,)),
    ("series_counterflow_effectiveness", (2,)),
    ("series_counterflow_unit_effectiveness", (2,)),
    ("series_parallel_effectiveness", (2,)),
    ("series_parallel_unit_effectiveness", (2,)),
    ("counterflow_effectiveness", ()),
    ("parallel_flow_effectiveness", ()),
    ("phase_change_effectiveness", ()),
    ("counterflow_temperatures_at", ()),
    ("parallel_flow_temperatures_at", ()),
    ("effectiveness", (0, 1)),
    ("rate", (0, 1)),
    ("ntu", (0, 1)),
    ("size_ua", (0, 1)),
)


@dataclass(frozen=True)
class Row:
    """One native call, retaining expected results as hexadecimal f64 bit patterns."""

    precision: str
    function: int
    case: str
    args: tuple[float, ...]
    expected: str
    status: int
    field: str


def _hex_values(text: str) -> tuple[str, ...]:
    if text == "-":
        return ()
    values = tuple(text.split(","))
    assert all(re.fullmatch(r"[0-9a-f]{16}", value) for value in values), text
    return values


def decode_row(line: str) -> Row:
    """Decode an R line; f32 results are represented as widened f64 in the emitter."""
    fields = line.split("\t")
    assert len(fields) == 8, f"wrong column count: {line}"
    tag, precision, function, case, args, expected, status, field = fields
    assert tag == "R", f"unknown tag: {tag}"
    assert precision in {"f64", "f32"}, f"unknown precision: {precision}"
    assert function.isdecimal(), f"invalid function number: {function}"
    assert status.isdecimal(), f"invalid status: {status}"
    _hex_values(expected)
    return Row(
        precision,
        int(function),
        case,
        tuple(struct.unpack(">d", bytes.fromhex(value))[0] for value in _hex_values(args)),
        expected,
        int(status),
        field,
    )


def read_rows() -> tuple[tuple[Row, ...], int]:
    """Read the required native result file, validating its terminator and row framing."""
    path = os.environ.get("RICEMATH_HT_HX_RESULTS")
    assert path, "RICEMATH_HT_HX_RESULTS must name the Rust fixture_results.tsv file"
    rows = []
    end = None
    for line in Path(path).read_text(encoding="ascii").splitlines():
        assert end is None, "row after END or duplicate END"
        if line.startswith("END "):
            assert re.fullmatch(r"END [0-9]+", line), f"invalid END: {line}"
            end = int(line[4:])
        else:
            rows.append(decode_row(line))
    assert end is not None, "missing END"
    assert len(rows) == end, f"R count {len(rows)} != END {end}"
    # Numbers 37 and above are the F factor functions;
    # test_f_factor.py replays them from the reference files.
    kept = tuple(row for row in rows if row.function < len(FUNCTIONS))
    return kept, len(kept)


def compare_row(row: Row) -> None:
    """Call one package function and compare status, detail field and every result bit."""
    assert 0 <= row.function < len(FUNCTIONS), f"unmapped function: {row.function}"
    name, integers = FUNCTIONS[row.function]
    name += "_f32" if row.precision == "f32" else ""
    function = getattr(hx, name, None)
    assert callable(function), f"Python package has no callable {name}"
    args = [int(value) if i in integers else value for i, value in enumerate(row.args)]
    if integers == (0, 1):
        args.append(args.pop(1))
    status, field, expected = 0, "-", "-"
    try:
        result = function(*args)
    except hx.HtHxError as error:
        status, field = error.status, error.name or "-"
    else:
        if isinstance(result, hx.Rating):
            result = (result.duty, result.t_hot_out, result.t_cold_out)
        values = result if isinstance(result, tuple) else (result,)
        expected = ",".join(struct.pack(">d", value).hex() for value in values)
    assert status == row.status, f"{name}: status {status} != {row.status}"
    assert field == row.field, f"{name}: detail field {field!r} != {row.field!r}"
    assert expected == row.expected, f"{name}: result bits {expected} != {row.expected}"


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when Python repeats every call, then bits, status and detail match."""
    rows, end = read_rows()
    assert len(rows) == end, f"R count {len(rows)} != END {end}"
    differences = []
    count = 0
    for row in rows:
        try:
            compare_row(row)
        except (AssertionError, TypeError, ValueError, OverflowError) as error:
            count += 1
            if len(differences) < 10:
                differences.append(f"{row.precision} function {row.function} {row.case}: {error}")
    assert count == 0, f"{count}/{len(rows)} fixture differences (first ten):\n" + "\n".join(
        differences
    )


def test_every_function_covered() -> None:
    """Given the file, when coverage is checked, then all table entries occur and END agrees."""
    rows, end = read_rows()
    assert len(rows) == end, f"R count {len(rows)} != END {end}"
    seen = {(row.precision, row.function) for row in rows}
    expected = {
        (precision, index) for precision in ("f64", "f32") for index in range(len(FUNCTIONS))
    }
    assert seen == expected, (
        f"missing entries: {expected - seen}; unmapped entries: {seen - expected}"
    )
    missing = [
        name + suffix
        for name, _integers in FUNCTIONS
        for suffix in ("", "_f32")
        if not callable(getattr(hx, name + suffix, None))
    ]
    assert not missing, f"Python package is missing fixture functions: {missing}"


def test_missing_results_fails(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given the variable unset, when results are read, then failure names the variable."""
    monkeypatch.delenv("RICEMATH_HT_HX_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_HT_HX_RESULTS"):
        read_rows()


# The ctypes layer (inspect.Signature.bind) and the pyo3 module word these differently.
MISSING = r"missing (a required argument|\d+ required positional arguments?)"
TOO_MANY = (
    r"too many positional arguments"
    r"|takes (from \d+ to )?\d+ positional arguments? but \d+ (was|were) given"
)


@pytest.mark.parametrize(
    "name",
    [
        name + suffix
        for name in (
            "crossflow_both_mixed_peak",
            "crossflow_both_mixed_ntu",
            "crossflow_unmixed_effectiveness_approx",
            "correction_factor",
        )
        for suffix in ("", "_f32")
    ],
)
def test_added_bindings_check_argument_count(name: str) -> None:
    """Given wrong input lengths, when a new binding runs, then it raises TypeError."""
    function = getattr(hx, name)
    count = len(inspect.signature(function).parameters)
    with pytest.raises(TypeError, match=MISSING):
        function()
    with pytest.raises(TypeError, match=TOO_MANY):
        function(*([1] * (count + 1)))


@pytest.mark.parametrize("text", ["", "END 0\nEND 0", "END 0\nR", "END bad", "invalid"])
def test_malformed_results_fail(tmp_path: Path, monkeypatch: pytest.MonkeyPatch, text: str) -> None:
    """Given malformed framing, when results are read, then the parser rejects the file."""
    path = tmp_path / "results.tsv"
    path.write_text(text, encoding="ascii")
    monkeypatch.setenv("RICEMATH_HT_HX_RESULTS", str(path))
    with pytest.raises(AssertionError):
        read_rows()
