"""Generate stream temperature profile references; run with --date YYYY-MM-DD."""

import argparse
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import numpy as np
from formulas import mp

NAMES = ["counterflow_temperatures_at", "parallel_flow_temperatures_at"]
HEADER = [
    "function",
    "a1",
    "a2",
    "a3",
    "a4",
    "a5",
    "a6",
    "error",
    "o_h",
    "o_c",
    "scale",
    "k",
    "x_h",
    "x_c",
]
TH, TC = 100.0, 20.0


def references(kind: int, th, tc, ch, cc, ua, z) -> list[mp.mpf]:
    """Route O (closed forms of the linear ODEs) and route X (matrix exponential)."""
    if kind == 1:
        mean = (ch * th + cc * tc) / (ch + cc)
        d = (th - tc) * mp.exp(-ua * (1 / ch + 1 / cc) * z)
        o = [mean + d * cc / (ch + cc), mean - d * ch / (ch + cc)]
    else:
        a = ua * (1 / ch - 1 / cc)
        psi = (lambda w: w) if a == 0 else (lambda w: -mp.expm1(-a * w) / a)
        d0 = (th - tc) / (ua * psi(1) / ch + mp.exp(-a))
        hot = th - ua * d0 * psi(z) / ch
        o = [hot, hot - d0 * mp.exp(-a * z)]
    s = 1 if kind == 0 else -1
    m = mp.matrix([[-ua / ch, ua / ch], [-s * ua / cc, s * ua / cc]])
    tc0 = (tc - mp.expm(m)[1, 0] * th) / mp.expm(m)[1, 1] if kind == 0 else tc
    y = mp.expm(m * z) * mp.matrix([th, tc0])
    return [*o, y[0], y[1]]


def mirror(kind: int, args: tuple, dtype: type) -> tuple[float, float]:
    """Measure the Rust operation order with numpy arithmetic of the requested type."""
    th, tc, ch, cc, ua, z = (dtype(v) for v in args)
    one = dtype(1)
    a, dt = ua * (one / ch - one / cc), th - tc
    if kind == 1:
        a, anchor, w, sign = -ua * (one / ch + one / cc), dt, z, 1
    else:
        cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
        cr, ntu = cmin / cmax, ua / cmin
        d = one - cr
        ex = np.expm1(-(ntu * d))
        eff = ntu / (one + ntu) if d == 0 else -ex / (d - cr * ex)
        th_out = th - (eff * (cmin / ch)) * dt
        tc_out = tc + (eff * (cmin / cc)) * dt
        sign = 1 if a >= 0 else -1
        anchor = th - tc_out if a >= 0 else th_out - tc
        w = z if a >= 0 else one - z
        a = a if a >= 0 else -a
    s = a * w if kind == 0 else -a * w
    p = one if s == 0 else -np.expm1(-s) / s
    q = anchor * ua * w * p
    base = (th, tc_out) if kind == 0 and sign > 0 else (th_out, tc) if kind == 0 else (th, tc)
    if kind == 0 and sign < 0:
        return float(base[0] + q / ch), float(base[1] + q / cc)
    return float(base[0] - q / ch), float((tc if kind else tc_out) + (q if kind else -q) / cc)


def generate(date: str, dtype: type) -> str:
    """Emit O/X rows and a per-function power-of-two mirror tolerance."""
    nan, inf = float("nan"), float("inf")
    rows = []
    for kind in range(2):
        for c in ((1, 1), (1, 2), (2, 1), (1, 1 + 1e-9)):
            for ua in (0, 0.5, 3, 30):
                for z in (0, 0.25, 0.5, 1):
                    rows.append(record(kind, (TH, TC, *c, ua, z), dtype))
        for bad in (
            (nan, TC, 1, 1, 1, 0.5),
            (TH, TH + 1, 1, 1, 1, 0.5),
            (TH, TC, 0, 1, 1, 0.5),
            (TH, TC, 1, -1, 1, 0.5),
            (TH, TC, 1, 1, -1, 2),
            (TH, TC, 1, 1, inf, 0.5),
            (TH, TC, 1, 1, 1, 1.5),
            (TH, TC, 1, 1, 1, -0.1),
            (TH, TC, 1, 1, 1, nan),
        ):
            rows.append(record(kind, bad, dtype))
    for name in NAMES:
        group = [r for r in rows if r[0] == name and r[7] == "-"]
        k = max(int(r[11]) for r in group)
        for row in group:
            row[11] = str(k)
    note = (
        f"# gen_flow_profiles.py v1.0; {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; 50 dps; O: closed forms; "
        "X: matrix exponential (counterflow solves the inlet pair); scale=max of inlet "
        "temperatures; k=2^j >= 4 times maximum mirror error/eps/scale per function "
        "and type; bound=k eps scale; X bound adds abs(x-o)."
    )
    return "\n".join([note, "\t".join(HEADER), *("\t".join(r) for r in rows), ""])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    cli = parser.parse_args()
    with mp.workdps(50), np.errstate(over="ignore", invalid="ignore"):
        for suffix, rounded in (("", np.float64), ("_f32", np.float32)):
            path = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
            (path / f"flow_profiles{suffix}.tsv").write_text(
                generate(cli.date, rounded), encoding="utf-8"
            )
