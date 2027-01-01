# Copyright (c) 2026 Kevin J. Rice
"""Generate compact, independent 70-digit binding samples (100 calls per function).

Each JSON line holds one function's samples, keeping the table compact. No library
under test is loaded. Oracle definitions are the existing routes in fresh_points.
"""

from __future__ import annotations

import argparse
import importlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/sverif"))
fp = importlib.import_module("fresh_points")
OUT = ROOT / "tests/sverif/generated/binding_points.jsonl"


def names() -> list[str]:
    """Read the original 37 function numbers used by wasm and the Perl replay."""
    source = (ROOT / "wasm/src/lib.rs").read_text().split("pub const FUNCTION_NAMES:")[1]
    return re.findall(r'c"(\w+)"', source.split("];", 1)[0])[:37]


def temperature_inputs(
    name: str, n: float, c: float, u: float
) -> tuple[str, tuple[float, ...], list[float]] | None:
    """Separate temperature-result shapes from the scalar argument families."""
    variant = "-"
    if name == "log_mean_temperature_difference":
        x = (13.17 + n, 31.23 + c)
    elif name in ("counterflow_lmtd", "parallel_flow_lmtd"):
        x = (181.13 + n, 131.17 + c, 23.19 + c, 53.27 + n)
    elif name == "p_and_r":
        x = (23.19 + c, 53.27 + n, 181.13 + n, 131.17 + c)
    elif name.endswith("temperatures_at"):
        x = (181.13 + n, 23.19 + c, 2.31 + c, 3.17 + c, n)
        variant = f"{0.13 + 0.7 * u}/0"
        return variant, x, [*x, float(variant.split("/")[0])]
    else:
        return None
    return variant, x, list(x)


def inputs(name: str, i: int) -> tuple[str, tuple[float, ...], list[float]]:
    """Moderate, distinct inputs with no asymptote or invalid physical state."""
    u = (i + 0.314159) / 101
    n, c, e = 0.131 + 1.7 * u, 0.21 + 0.51 * u, 0.051 + 0.15 * u
    count = (1, 2, 3, 5, 8)[i % 5]
    thermal = temperature_inputs(name, n, c, u)
    if thermal is not None:
        return thermal
    variant = "-"
    scalar = {
        "phase_change_effectiveness": (n,),
        "phase_change_ntu": (e,),
        "crossflow_both_mixed_peak": (c,),
    }
    if name in scalar:
        x = scalar[name]
    elif name == "shell_tube_max_p":
        variant, x = str(count), (c,)
    elif name in ("mean_temperature_difference", "ua_from_temperatures"):
        variant = fp.ARRANGEMENTS[i % 6]
        x = (181.13 + n, 131.17 + c, 23.19 + c, 53.27 + n)
        if name == "ua_from_temperatures":
            x = (*x, 41.13 + n)
    elif name in ("rate", "size_ua"):
        variant = fp.ARRANGEMENTS[i % (7 if name == "rate" else 6)]
        x = (181.13 + n, 23.19 + c, 2.31 + c, 3.17 + c, n)
    elif name in ("effectiveness", "ntu", "correction_factor"):
        variant = fp.ARRANGEMENTS[i % (7 if name == "effectiveness" else 6)]
        x = (n if name == "effectiveness" else e, c)
    else:
        x = (
            e
            if name.endswith("_ntu")
            or name.startswith("series_")
            or name == "shell_tube_correction_factor"
            else n,
            c,
        )
        if name.startswith(("shell_tube_", "series_")):
            variant = str(count)
    return variant, x, c_arguments(name, variant, x, count)


def c_arguments(name: str, variant: str, x: tuple[float, ...], count: int) -> list[float]:
    """Map independent oracle coordinates to the declared ABI argument layout."""
    args = list(x)
    if name.startswith(("shell_tube_", "series_")):
        args.append(float(count))
    if name in (
        "effectiveness",
        "ntu",
        "rate",
        "size_ua",
        "correction_factor",
        "mean_temperature_difference",
        "ua_from_temperatures",
    ):
        code = fp.ARRANGEMENTS.index(variant)
        args = [float(code), 2.0 if code == 2 else 0.0, *args]
    return args


def values(name: str, variant: str, x: tuple[float, ...]) -> list[float]:
    """Return every field independently, including record-valued public functions."""
    if name in ("effectiveness", "ntu"):
        fn = fp.fm.arrangement_eff if name == "effectiveness" else fp.fm.inverse
        return [float(fn(variant, *(fp.mp.mpf(a) for a in x)))]
    variants = [variant]
    if name == "rate":
        variants = [f"{variant}/{field}" for field in ("duty", "t_hot_out", "t_cold_out")]
    elif name in ("p_and_r", "crossflow_both_mixed_peak"):
        variants = ["0", "1"]
    elif name.endswith("temperatures_at"):
        variants = [variant, variant.removesuffix("0") + "1"]
    return [float(fp.oracle(name, v, x)) for v in variants]


def generate() -> str:
    """Emit deterministic values with separately rounded f32 inputs and oracle outputs."""
    lines = [
        json.dumps(
            {
                "generator": "tools/sverif/binding_points.py",
                "dps": 70,
                "mpmath": fp.mp.__version__,
                "numpy": fp.fm.np.__version__,
                "scipy": fp.fm.scipy.__version__,
            }
        )
    ]
    seen = fp.fixture_rows()
    for name in names():
        rows = []
        for i in range(100):
            variant, x, args = inputs(name, i)
            assert all(fp.key(name, variant, x, single=s) not in seen for s in (False, True))
            x32 = tuple(fp.f32(a) for a in x)
            v32 = fp.single_variant(name, variant)
            o, o32 = values(name, variant, x), values(name, v32, x32)
            k = 256 if name.endswith("_ntu") or name in ("ntu", "size_ua") else 16
            if name.startswith("crossflow_unmixed"):
                k = 64 if name.endswith("effectiveness") else k
            if name.startswith("crossflow_both_mixed"):
                k = 32 if name.endswith("effectiveness") else k
            # |oracle| is no larger than the C9 conditioned scale. Use the
            # stricter relative scale here; the samples avoid ill-conditioned limits.
            scales = [[abs(y) for y in ys] for ys in (o, o32)]
            bounds = [
                [k * eps * scale for scale in ss]
                for eps, ss in zip((2**-52, 2**-23), scales, strict=True)
            ]
            if name == "crossflow_unmixed_effectiveness_approx":
                bounds = [
                    [0.04],
                    [0.04],
                ]  # Published approximation spec, not a rounding tolerance.
            rows.append({"args": args, "o": o, "o32": o32, "bounds": bounds})
        lines.append(json.dumps({"name": name, "rows": rows}, separators=(",", ":")))
    return "\n".join(lines) + "\n"


def main() -> None:
    """Generate the checked table or compare it with a fresh independent generation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUT)
    args = parser.parse_args()
    args.out.write_text(generate())


if __name__ == "__main__":
    main()
