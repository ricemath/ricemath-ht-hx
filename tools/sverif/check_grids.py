# Copyright (c) 2026 Kevin J. Rice
"""Check every remaining C10 grid using generated oracle rows, never the crate."""

from __future__ import annotations

import csv
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def check(single: bool) -> None:
    """Check inverse targets, LMTD ratios, correction grids and rating cases."""

    def rounded(x: float) -> float:
        return struct.unpack("f", struct.pack("f", x))[0] if single else x

    path = ROOT / "tests/fixtures" / ("values_f32.tsv" if single else "values.tsv")
    with path.open() as source:
        rows = list(
            csv.DictReader(
                (line for line in source if not line.startswith("#")), delimiter="\t"
            )
        )
    eps = 2 ** (-23 if single else -52)
    names = {row["function"] for row in rows}
    assert len(names) == 22
    get = lambda fn: [r for r in rows if r["function"] == fn]
    inverse = {fn: get(fn) for fn in names if fn.endswith("_ntu")}
    checked, omitted = 0, 0
    for fn, targets in inverse.items():
        forward = fn.removesuffix("_ntu") + "_effectiveness"
        for row in get(forward):
            n = float(row["a1"])
            if row["error"] != "-" or n == 0 or n > 50:
                continue
            c = float(row["a2"]) if row["a2"] != "-" else 0
            if fn == "crossflow_unmixed_ntu" and (
                n not in (rounded(1e-8), rounded(0.01), 0.5, 1, 3, 10, 50)
                or c not in tuple(map(rounded, (0, 0.25, 0.5, 0.9, 1 - 2**-20, 1)))
            ):
                continue
            # Inverse targets use the original NTU grid before rounding to f32;
            # forward f32 fixtures round NTU first. The two target roundings can
            # differ by one f32 ulp. The grid check accepts that adjacent target.
            expected = rounded(float(row["o"]))
            exists = any(
                t["variant"] == row["variant"]
                and (
                    float(t["a1"]) == expected
                    or single
                    and abs(float(t["a1"]) - expected) <= 2**-23 * abs(expected)
                )
                and (t["a2"] == row["a2"] or fn == "phase_change_ntu")
                for t in targets
            )
            if not exists:
                # Relative root sensitivity diverges at a horizontal asymptote.
                # Test the omitted target against the documented 1024 eps cutoff.
                if fn == "parallel_flow_ntu":
                    limit = 1 / (1 + c)
                elif fn == "crossflow_cmax_mixed_ntu":
                    limit = -math.expm1(-c) / c if c else 1
                elif fn == "crossflow_cmin_mixed_ntu":
                    limit = -math.expm1(-1 / c) if c else 1
                elif fn == "shell_tube_ntu":
                    count = int(row["variant"])
                    e = 2 / (1 + c + math.sqrt(1 + c * c))
                    if c == 0:
                        limit = 1.0
                    elif count == 1 or c == 1:
                        limit = count * e / (1 + (count - 1) * e) if c == 1 else e
                    else:
                        d = 1 - c
                        rho_minus_one = math.expm1(count * math.log1p(e / (1 - e) * d))
                        limit = rho_minus_one / (rho_minus_one + d)
                else:
                    limit = 1
                assert abs(expected - limit) <= 1024 * eps * max(1, abs(limit)), (
                    path.name,
                    fn,
                    n,
                    c,
                    expected,
                    limit,
                )
                omitted += 1
            checked += 1
        for c in {r["a2"] for r in targets if r["error"] == "-"}:
            for boundary in (0, 1):
                assert any(
                    r["a2"] == c and float(r["a1"]) == boundary for r in targets
                ), (fn, c, boundary)
    for a in (1e-3, 1, 50, 1e6):
        for ratio in (1, 1 + 2**-30, 1 + 1e-6, 1.001, 1.5, 2, 2.5, 10, 1e4):
            assert any(
                float(r["a1"]) == rounded(a) and float(r["a2"]) == rounded(a * ratio)
                for r in get("log_mean_temperature_difference")
            ), (a, ratio)
    corrections = get("shell_tube_correction_factor")
    # The independent max-P limit uses the stable shell combination, then checks
    # each P fraction named in C10 and the generator, including the no-value edge.
    for count in (1, 2, 4):
        for r in (0, 0.25, 0.5, 1 - 2**-20, 1, 1 + 2**-20, 2, 4):
            rr = rounded(r)
            e = 2 / (1 + rr + math.sqrt(1 + rr * rr))
            if rr == 0:
                limit = 1.0
            elif rr == 1:
                limit = count * e / (1 + (count - 1) * e)
            else:
                d = 1 - rr
                rho_minus_one = math.expm1(count * math.log1p(e / (1 - e) * d))
                limit = rho_minus_one / (rho_minus_one + d)
            subset = [
                row
                for row in corrections
                if row["variant"] == str(count) and float(row["a2"]) == rr
            ]
            assert subset, (count, r)
            for fraction in (0, 1e-6, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99, 1 - 2**-16, 1.001):
                expected = rounded(
                    min(limit * fraction, 1) if fraction <= 1 else limit * fraction
                )
                assert any(
                    abs(float(row["a1"]) - expected) <= 8 * eps * abs(expected)
                    for row in subset
                ), (count, r, fraction, expected)
            assert any(
                row["error"] in ("NoValue", "InvalidInput:p") for row in subset
            ), (count, r)
    ratings = get("rate")
    for tag in (
        "counterflow",
        "parallel_flow",
        "shell_tube_1",
        "shell_tube_2",
        "crossflow_unmixed",
        "crossflow_cmax_mixed",
        "crossflow_cmin_mixed",
        "crossflow_both_mixed",
    ):
        for field in ("duty", "t_hot_out", "t_cold_out"):
            assert sum(row["variant"] == f"{tag}/{field}" for row in ratings) >= 9, (
                tag,
                field,
            )
    print(
        f"{path.name}: C10 inverse targets {checked}, near-limit omissions {omitted}; LMTD/correction/rating grids present"
    )


if __name__ == "__main__":
    check(False)
    check(True)
