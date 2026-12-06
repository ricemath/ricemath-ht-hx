"""Fresh oracle points for SVERIF-2 (a fixture generator like tools/oracle/).

Draws inputs per public function that are not in tests/fixtures/ and writes
tests/sverif/generated/fresh_points.tsv with the route O value (17 significant digits).
With `--upstream-src PATH` the upstream column is meant for route X; this version writes `-`
there. Run: python3 -I tools/sverif/fresh_points.py
"""

from __future__ import annotations

import argparse
import datetime
import random
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

import formulas as fm  # pyright: ignore[reportMissingImports]
import mpmath as mp  # pyright: ignore[reportMissingImports]

TAGS = {
    "counterflow_effectiveness": "counterflow",
    "parallel_flow_effectiveness": "parallel_flow",
    "crossflow_unmixed_effectiveness": "crossflow_unmixed",
    "crossflow_cmax_mixed_effectiveness": "crossflow_cmax_mixed",
    "crossflow_cmin_mixed_effectiveness": "crossflow_cmin_mixed",
    "crossflow_both_mixed_effectiveness": "crossflow_both_mixed",
}


def fixture_rows() -> set[tuple[str, ...]]:
    """Every fixture row of values.tsv and values_f32.tsv: function, variant, a1, a2."""
    seen = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if not line.startswith("#"):
                cols = line.split("\t")
                seen.add((cols[0], cols[2], cols[3]))
    return seen


def points(rng: random.Random) -> list[tuple[str, tuple[float, float]]]:
    """Inputs: main range, near a range end, each side of a regime change (NTU 1/8)."""
    out: list[tuple[str, tuple[float, float]]] = []
    for fn in TAGS:
        out.extend((fn, (10 ** rng.uniform(-3, 2), rng.random())) for _ in range(4))
        edge = ((1e-9, 1.0 - 2.0**-20), (0.125 * (1 - 2.0**-30), 0.5), (0.125 * (1 + 2.0**-30), 0.5))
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
    rng = random.Random(20261206)
    seen = fixture_rows()
    today = datetime.date.today().isoformat()
    upstream = "given" if args.upstream_src else "none"
    lines = [
        f"# generator: tools/sverif/fresh_points.py {today} mpmath {mp.__version__} upstream {upstream}",
        "function\ta1\ta2\toracle\tupstream",
    ]
    for fn, x in points(rng):
        if (fn, repr(x[0]), repr(x[1])) in seen:
            continue
        lines.append(f"{fn}\t{x[0]!r}\t{x[1]!r}\t{mp.nstr(oracle(fn, x), 17)}\t-")
    Path(args.out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
