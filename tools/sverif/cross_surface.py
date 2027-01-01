# Copyright (c) 2026 Kevin J. Rice
"""Check fresh route O bounds, and pass C call records to other binding drivers."""

from __future__ import annotations

import argparse
import ctypes
import dataclasses
import importlib
import json
import os
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
hx = importlib.import_module("pyrmathhthx")
_errors = importlib.import_module("pyrmathhthx._errors")
_native = importlib.import_module("pyrmathhthx._native")
KINDS = vars(_native)["_KINDS"]


def bits(x: float) -> str:
    """Represent an exactly widened scalar as binary64 bits."""
    return struct.pack(">d", x).hex()


def c_call(name: str, args: list[float], *, single: bool) -> tuple[int, str, list[float]]:
    """Call the declared C ABI directly, without the Python public wrapper."""
    symbol = "rm_hx_" + name + ("_f32" if single else "")
    kinds, output = _native.PROTOTYPES[symbol].split(">")
    values = [int(a) if k in "iu" else a for k, a in zip(kinds, args, strict=True)]
    out = KINDS[output]()
    detail = _native.ErrorDetail()
    status = getattr(_native.load(), symbol)(*values, ctypes.byref(out), ctypes.byref(detail))
    if status:
        return status, detail.field.decode() or "-", []
    if output in "Rr":
        result = [out.duty, out.t_hot_out, out.t_cold_out]
    elif output in "Kk":
        result = [out.ntu, out.effectiveness]
    elif output in "Pp":
        result = list(out)
    else:
        result = [out.value]
    return 0, "-", result


def python_call(name: str, args: list[float], *, single: bool) -> tuple[int, str, list[float]]:
    """Use the public Python argument order and result types."""
    symbol = "rm_hx_" + name + ("_f32" if single else "")
    kinds = _native.PROTOTYPES[symbol].split(">")[0]
    values = [int(a) if k in "iu" else a for k, a in zip(kinds, args, strict=True)]
    if kinds.startswith("iu"):
        code, count, *real = values
        values = [code, *real, count]
    try:
        out = getattr(hx, name + ("_f32" if single else ""))(*values)
    except _errors.HtHxError as error:
        return error.status, error.name or "-", []
    if dataclasses.is_dataclass(out):
        assert not isinstance(out, type), "binding must return a value, not a type"
        result = list(dataclasses.astuple(out))
    elif isinstance(out, tuple):
        result = list(out)
    else:
        result = [out]
    return 0, "-", result


def record(index: int, name: str, args: list[float], *, single: bool, at: str) -> str:
    """Compare direct C to Python and serialize the exact call for wasm, Go and Perl."""
    status, field, result = c_call(name, args, single=single)
    ps, pf, py = python_call(name, args, single=single)
    assert (status, field, [bits(y) for y in result]) == (
        ps,
        pf,
        [bits(y) for y in py],
    ), at
    return "\t".join(
        (
            "R",
            "f32" if single else "f64",
            str(index),
            at,
            ",".join(map(bits, args)),
            ",".join(map(bits, result)) or "-",
            str(status),
            field,
        )
    )


def main() -> None:
    """Require 100 fresh calls per original function and 50 shared bad-input calls."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--points",
        type=Path,
        default=ROOT / "tests/sverif/generated/binding_points.jsonl",
    )
    parser.add_argument(
        "--wasm",
        type=Path,
        default=ROOT / "target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm",
    )
    args = parser.parse_args()
    groups = [json.loads(line) for line in args.points.read_text().splitlines()][1:]
    assert len(groups) == 37
    records = []
    bad = []
    for index, group in enumerate(groups):
        name, rows = group["name"], group["rows"]
        assert len(rows) == 100, name
        assert len({tuple(row["args"]) for row in rows}) == 100, name
        for i, row in enumerate(rows):
            for single in (False, True):
                status, _, values = c_call(name, row["args"], single=single)
                expected = row["o32" if single else "o"]
                assert status == 0, (name, i, status)
                assert len(values) == len(expected), (name, i)
                for got, want, bound in zip(
                    values, expected, row["bounds"][int(single)], strict=True
                ):
                    assert abs(got - want) <= bound, (name, i, single, got, want, bound)
                records.append(record(index, name, row["args"], single=single, at=f"{name}:{i}"))
        kinds = _native.PROTOTYPES["rm_hx_" + name].split(">")[0]
        for position, kind in enumerate(kinds):
            if kind != "d" or len(bad) >= 45:
                continue
            values = rows[0]["args"].copy()
            values[position] = float("nan")
            # Both precisions must classify the same bad real argument.
            for single in (False, True):
                assert c_call(name, values, single=single)[0] % 256 == 1
                records.append(record(index, name, values, single=single, at=f"bad:{len(bad)}"))
            bad.append((name, position))
    for name, values in (
        ("counterflow_ntu", [1.0, 0.5]),
        ("phase_change_ntu", [1.0]),
        ("parallel_flow_ntu", [0.9, 0.5]),
        ("shell_tube_ntu", [1.0, 0.5, 1.0]),
        ("crossflow_cmax_mixed_ntu", [1.0, 0.5]),
    ):
        index = next(i for i, group in enumerate(groups) if group["name"] == name)
        for single in (False, True):
            assert c_call(name, values, single=single)[0] % 256 == 2
            records.append(record(index, name, values, single=single, at=f"bad:{len(bad)}"))
        bad.append((name, -1))
    assert len(bad) == 50
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "calls.tsv"
        path.write_text("\n".join([*records, f"END {len(records)}"]) + "\n")
        env = os.environ | {
            "RICEMATH_SVERIF_CALLS": str(path),
            "GOMAXPROCS": "2",
            "GOPROXY": "off",
            "RICEMATH_SVERIF_WASM": str(args.wasm),
        }
        subprocess.run(
            [
                "/usr/bin/env",
                "node",
                "tools/sverif/cross_surface.mjs",
            ],
            cwd=ROOT,
            env=env,
            check=True,
        )
        subprocess.run(
            [
                "/usr/bin/env",
                "perl",
                "-Iperl/lib",
                "-Iperl/t/lib",
                "tools/sverif/cross_surface.pl",
            ],
            cwd=ROOT,
            env=env,
            check=True,
        )
        subprocess.run(
            [
                "/usr/bin/env",
                "go",
                "test",
                "-C",
                "go",
                "-tags",
                "ricemath_capi",
                "-run",
                "^TestSverifCrossSurface$",
                "-count=1",
                "./cgo",
            ],
            cwd=ROOT,
            env=env,
            check=True,
        )
    print(
        "cross-surface: 37 functions x 100 points x 2 precisions; "
        f"50 bad calls x 2; {len(records)} exact C/Python comparisons"
    )


if __name__ == "__main__":
    main()
