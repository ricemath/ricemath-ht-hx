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


def references(kind: int, args: tuple) -> list[mp.mpf]:
    """Route O (closed forms of the linear ODEs) and route X (matrix exponential)."""
    th, tc, ch, cc, ua, z = args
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
    one, dt = dtype(1), th - tc
    a = ua * (one / ch - one / cc)
    if kind == 1:
        a, anchor, w, bh, sh, bc, sc = ua * (one / ch + one / cc), dt, z, th, -1, tc, 1
    else:
        cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
        cr, ntu = cmin / cmax, ua / cmin
        d = one - cr
        ex = np.expm1(-(ntu * d))
        eff = ntu / (one + ntu) if d == 0 else -ex / (d - cr * ex)
        th_out, tc_out = th - (eff * (cmin / ch)) * dt, tc + (eff * (cmin / cc)) * dt
        if a >= 0:
            anchor, w, bh, sh, bc, sc = th - tc_out, z, th, -1, tc_out, -1
        else:
            a, anchor, w, bh, sh, bc, sc = -a, th_out - tc, one - z, th_out, 1, tc, 1
    s = a * w
    q = anchor * ua * w * (one if s == 0 else -np.expm1(-s) / s)
    return float(bh + sh * q / ch), float(bc + sc * q / cc)


def generate(date: str, dtype: type) -> str:
    """Emit O/X rows and a per-function power-of-two mirror tolerance."""
    nan, inf = float("nan"), float("inf")
    cases = []
    for kind in range(2):
        for c in ((1, 1), (1, 2), (2, 1), (1, 1 + 1e-9)):
            for ua in (0, 0.5, 3, 30):
                cases += [(kind, (TH, TC, *c, ua, z)) for z in (0, 0.25, 0.5, 1)]
        cases += [
            (kind, bad)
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
            )
        ]
    rows = []
    for kind, raw in cases:
        args = tuple(float(dtype(v)) for v in raw)
        th, tc, ch, cc, ua, z = args
        checks = [
            ("t_hot_in", np.isfinite(th)),
            ("t_cold_in", np.isfinite(tc) and not tc > th),
            ("c_hot", np.isfinite(ch) and ch > 0),
            ("c_cold", np.isfinite(cc) and cc > 0),
            ("ua", np.isfinite(ua) and ua >= 0),
            ("z", np.isfinite(z) and 0 <= z <= 1),
        ]
        error = next((f"InvalidInput:{n}" for n, ok in checks if not ok), "-")
        row = [NAMES[kind], *map(repr, args), error]
        if error != "-":
            rows.append([*row, *["-"] * 6])
            continue
        r = references(kind, tuple(map(mp.mpf, args)))
        m = mirror(kind, args, dtype)
        scale = max(abs(th), abs(tc))
        err = max(abs(m[i] - float(r[i])) for i in range(2))
        k = 2 ** max(
            0, int(np.ceil(np.log2(max(1.0, 4 * err / (np.finfo(dtype).eps * scale)))))
        )
        rows.append(
            [
                *row,
                *map(repr, map(float, r[:2])),
                repr(scale),
                str(k),
                *map(repr, map(float, r[2:])),
            ]
        )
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
