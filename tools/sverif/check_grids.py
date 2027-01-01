# Copyright (c) 2026 Kevin J. Rice
"""Check every remaining C10 grid using generated oracle rows, never the crate."""

from __future__ import annotations

import csv
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def max_p(c: float, count: int) -> float:
    """Stable closed-form shell limit, independent of the crate."""
    if c == 0:
        return 1.0
    e = 2 / (1 + c + math.sqrt(1 + c * c))
    if c == 1:
        return count * e / (1 + (count - 1) * e)
    d = 1 - c
    rho_minus_one = math.expm1(count * math.log1p(e / (1 - e) * d))
    return rho_minus_one / (rho_minus_one + d)


def asymptote(fn: str, c: float, variant: str) -> float:
    """Limits explain the documented near-asymptote inverse exclusions."""
    if fn == "parallel_flow_ntu":
        return 1 / (1 + c)
    if fn == "crossflow_cmax_mixed_ntu" and c:
        return -math.expm1(-c) / c
    if fn == "crossflow_cmin_mixed_ntu" and c:
        return -math.expm1(-1 / c)
    if fn == "shell_tube_ntu":
        return max_p(c, int(variant))
    return 1.0


def inverse_row(
    fn: str, row: dict[str, str], targets: list[dict[str, str]], eps: float
) -> int | None:
    """Return one only for a missing target justified by the 1024-epsilon cutoff."""
    n = float(row["a1"])
    c = float(row["a2"]) if row["a2"] != "-" else 0
    single = eps == 2**-23

    def rounded(x: float) -> float:
        return struct.unpack("f", struct.pack("f", x))[0] if single else x

    if fn == "crossflow_unmixed_ntu":
        ns = tuple(map(rounded, (1e-8, 0.01, 0.5, 1, 3, 10, 50)))
        cs = tuple(map(rounded, (0, 0.25, 0.5, 0.9, 1 - 2**-20, 1)))
        if n not in ns or c not in cs:
            return None
    expected = rounded(float(row["o"]))
    # Forward f32 fixtures round NTU first; inverse targets use the original
    # NTU grid. The resulting target can differ by one f32 ulp.
    tolerance = eps * abs(expected) if single else 0
    present = any(
        t["variant"] == row["variant"]
        and abs(float(t["a1"]) - expected) <= tolerance
        and (t["a2"] == row["a2"] or fn == "phase_change_ntu")
        for t in targets
    )
    if present:
        return 0
    limit = asymptote(fn, c, row["variant"])
    assert abs(expected - limit) <= 1024 * eps * max(1, abs(limit)), (
        fn,
        n,
        c,
        expected,
        limit,
    )
    return 1


def inverse_grids(rows: list[dict[str, str]], eps: float) -> tuple[int, int]:
    """Check targets for every inverse, including rounded and omitted boundaries."""
    checked, omitted = 0, 0
    inverse = {r["function"] for r in rows if r["function"].endswith("_ntu")}
    for fn in sorted(inverse):
        targets = [r for r in rows if r["function"] == fn]
        forward = fn.removesuffix("_ntu") + "_effectiveness"
        for row in rows:
            if row["function"] != forward or row["error"] != "-":
                continue
            if not 0 < float(row["a1"]) <= 50:
                continue
            missing = inverse_row(fn, row, targets, eps)
            if missing is None:
                continue
            omitted += missing
            checked += 1
        for c in {r["a2"] for r in targets if r["error"] == "-"}:
            for boundary in (0, 1):
                assert any(r["a2"] == c and float(r["a1"]) == boundary for r in targets)
    return checked, omitted


def remaining_grids(rows: list[dict[str, str]], eps: float) -> None:
    """Check LMTD ratios, every correction fraction, and all rating fields."""

    def rounded(x: float) -> float:
        return struct.unpack("f", struct.pack("f", x))[0] if eps == 2**-23 else x

    lmtd = [r for r in rows if r["function"] == "log_mean_temperature_difference"]
    for a in (1e-3, 1, 50, 1e6):
        for ratio in (1, 1 + 2**-30, 1 + 1e-6, 1.001, 1.5, 2, 2.5, 10, 1e4):
            assert any(
                float(r["a1"]) == rounded(a) and float(r["a2"]) == rounded(a * ratio) for r in lmtd
            ), (a, ratio)
    correction_grid(rows, eps)
    ratings = [r for r in rows if r["function"] == "rate"]
    tags = (
        "counterflow",
        "parallel_flow",
        "shell_tube_1",
        "shell_tube_2",
        "crossflow_unmixed",
        "crossflow_cmax_mixed",
        "crossflow_cmin_mixed",
        "crossflow_both_mixed",
    )
    for tag in tags:
        for field in ("duty", "t_hot_out", "t_cold_out"):
            assert sum(row["variant"] == f"{tag}/{field}" for row in ratings) >= 9


def correction_grid(rows: list[dict[str, str]], eps: float) -> None:
    """Check every R and P fraction declared by C10 and the oracle generator."""
    corrections = [r for r in rows if r["function"] == "shell_tube_correction_factor"]
    for count in (1, 2, 4):
        for r in (0, 0.25, 0.5, 1 - 2**-20, 1, 1 + 2**-20, 2, 4):
            rr = struct.unpack("f", struct.pack("f", r))[0] if eps == 2**-23 else r
            limit = max_p(rr, count)
            subset = [
                row
                for row in corrections
                if row["variant"] == str(count) and float(row["a2"]) == rr
            ]
            assert subset, (count, r)
            for fraction in (0, 1e-6, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99, 1 - 2**-16, 1.001):
                expected = min(limit * fraction, 1) if fraction <= 1 else limit * fraction
                if eps == 2**-23:
                    expected = struct.unpack("f", struct.pack("f", expected))[0]
                assert any(
                    abs(float(row["a1"]) - expected) <= 8 * eps * abs(expected) for row in subset
                ), (count, r, fraction, expected)
            assert any(row["error"] in ("NoValue", "InvalidInput:p") for row in subset)


def check(*, single: bool) -> None:
    """Check a full precision independently of the Rust implementation."""
    path = ROOT / "tests/fixtures" / ("values_f32.tsv" if single else "values.tsv")
    with path.open() as source:
        rows = list(
            csv.DictReader((line for line in source if not line.startswith("#")), delimiter="\t")
        )
    assert len({row["function"] for row in rows}) == 22
    eps = 2 ** (-23 if single else -52)
    checked, omitted = inverse_grids(rows, eps)
    remaining_grids(rows, eps)
    print(
        f"{path.name}: C10 inverse targets {checked}, near-limit omissions {omitted}; "
        "LMTD/correction/rating grids present"
    )


if __name__ == "__main__":
    check(single=False)
    check(single=True)
