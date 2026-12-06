"""Fresh oracle points for SVERIF-2 (a fixture generator like tools/oracle/).

Draws inputs per public function that are not in tests/fixtures/ and writes
tests/sverif/generated/fresh_points.tsv with the route O value (17 significant digits).
With `--upstream-src PATH` the upstream column is meant for route X; this version writes `-`
there. Run: python3 -I tools/sverif/fresh_points.py
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

fm = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")

TAGS = {
    "counterflow_effectiveness": "counterflow",
    "parallel_flow_effectiveness": "parallel_flow",
    "crossflow_unmixed_effectiveness": "crossflow_unmixed",
    "crossflow_cmax_mixed_effectiveness": "crossflow_cmax_mixed",
    "crossflow_cmin_mixed_effectiveness": "crossflow_cmin_mixed",
    "crossflow_both_mixed_effectiveness": "crossflow_both_mixed",
}


def input_key(fn: str, a: float, b: float, kind: str) -> tuple[str, float, float]:
    """Round the input pair to the indicated binary float type."""
    with fm.np.errstate(over="ignore"):
        return (fn, *(float(fm.np.float32(v)) if kind == "f" else v for v in (a, b)))


def fixture_rows() -> set[tuple[str, float, float]]:
    """Every fixture row of values.tsv and values_f32.tsv: function, variant, a1, a2."""
    seen = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if not line.startswith(("#", "function")):
                cols = line.split("\t")
                if cols[0] in {*TAGS, "log_mean_temperature_difference"} and cols[3] != "-":
                    for kind in ("f", "d"):
                        seen.add(input_key(cols[0], float(cols[2]), float(cols[3]), kind))
    return seen


def points() -> list[tuple[str, tuple[float, float]]]:
    """Draw main-range and edge inputs on each side of NTU 1/8."""
    out: list[tuple[str, tuple[float, float]]] = []
    for fn in TAGS:
        out.extend((fn, p) for p in ((0.03125, 0.37), (1.375, 0.61), (73.25, 0.83)))
        edge = ((1e-9, 1.0 - 2.0**-20),
                (0.125 * (1 - 2.0**-20), 0.5), (0.125 * (1 + 2.0**-20), 0.5))
        out.extend((fn, x) for x in edge)
    pairs = ((1.0, 2.0), (1.0, 2.0 * (1 + 2.0**-52)), (3.0, 3.0 * (1 + 1e-9)), (5.0, 1.7))
    out.extend(("log_mean_temperature_difference", p) for p in pairs)
    return out


def oracle(fn: str, x: tuple[float, float]) -> mp.mpf:
    """Route O value of one point."""
    if fn == "log_mean_temperature_difference":
        return fm.lmtd(mp.mpf(x[0]), mp.mpf(x[1]))
    return fm.arrangement_eff(TAGS[fn], mp.mpf(x[0]), mp.mpf(x[1]))


def main() -> None:
    """Write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    args = ap.parse_args()
    seen = fixture_rows()
    today = dt.datetime.now(dt.UTC).date().isoformat()
    upstream = "given" if args.upstream_src else "none"
    lines = [
        (f"# generator: tools/sverif/fresh_points.py {today} "
         f"mpmath {mp.__version__} upstream {upstream}"),
        "function\ta1\ta2\toracle\toracle_f32\tupstream",
    ]
    for fn, x in points():
        if any(input_key(fn, *x, kind) in seen for kind in ("f", "d")):
            continue
        x32 = tuple(struct.unpack("f", struct.pack("f", v))[0] for v in x)
        o, o32 = (mp.nstr(oracle(fn, a), 17) for a in (x, x32))
        lines.append(f"{fn}\t{x[0]!r}\t{x[1]!r}\t{o}\t{o32}\t-")
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
