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


def oracle(
    kind: int, th: mp.mpf, tc: mp.mpf, ch: mp.mpf, cc: mp.mpf, ua: mp.mpf, z: mp.mpf
) -> tuple[mp.mpf, mp.mpf]:
    """Route O: closed forms of the two linear ODEs at 50 digits."""
    if kind == 1:
        mean = (ch * th + cc * tc) / (ch + cc)
        decay = mp.exp(-ua * (1 / ch + 1 / cc) * z)
        d = (th - tc) * decay
        return mean + d * cc / (ch + cc), mean - d * ch / (ch + cc)
    a = ua * (1 / ch - 1 / cc)

    def psi(w):
        return w if a == 0 else -mp.expm1(-a * w) / a

    d0 = (th - tc) / (ua * psi(1) / ch + mp.exp(-a))
    hot = th - ua * d0 * psi(z) / ch
    return hot, hot - d0 * mp.exp(-a * z)


def crosscheck(kind: int, th, tc, ch, cc, ua, z) -> tuple[mp.mpf, mp.mpf]:
    """Route X: matrix exponential of the stream equations (s = 1 or -1)."""
    s = 1 if kind == 0 else -1
    m = mp.matrix([[-ua / ch, ua / ch], [-s * ua / cc, s * ua / cc]])
    if kind == 0:
        e = mp.expm(m)
        tc0 = (tc - e[1, 0] * th) / e[1, 1]
    else:
        tc0 = tc
    y = mp.expm(m * z) * mp.matrix([th, tc0])
    return y[0], y[1]


def phi(s, dtype):
    return dtype(1) if s == 0 else -np.expm1(-s) / s


def mirror(kind: int, args: tuple, dtype: type) -> tuple[float, float]:
    """Measure the Rust operation order with numpy arithmetic of the requested type."""
    th, tc, ch, cc, ua, z = (dtype(v) for v in args)
    one = dtype(1)
    if kind == 1:
        q = (th - tc) * ua * z * phi(ua * (one / ch + one / cc) * z, dtype)
        return float(th - q / ch), float(tc + q / cc)
    cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
    cr, ntu = cmin / cmax, ua / cmin
    d = one - cr
    if d == 0:
        eff = ntu / (one + ntu)
    else:
        ex = np.expm1(-(ntu * d))
        eff = -ex / (d - cr * ex)
    dt = th - tc
    th_out = th - (eff * (cmin / ch)) * dt
    tc_out = tc + (eff * (cmin / cc)) * dt
    a = ua * (one / ch - one / cc)
    if a >= 0:
        q = (th - tc_out) * ua * z * phi(a * z, dtype)
        return float(th - q / ch), float(tc_out - q / cc)
    w = one - z
    q = (th_out - tc) * ua * w * phi(-a * w, dtype)
    return float(th_out + q / ch), float(tc + q / cc)


def error_of(args: tuple) -> str:
    """Name the first failed check in the order of rating::rate, then z."""
    th, tc, ch, cc, ua, z = args
    checks = [
        ("t_hot_in", np.isfinite(th)),
        ("t_cold_in", np.isfinite(tc)),
        ("t_cold_in", not tc > th),
        ("c_hot", np.isfinite(ch) and ch > 0),
        ("c_cold", np.isfinite(cc) and cc > 0),
        ("ua", np.isfinite(ua) and ua >= 0),
        ("z", np.isfinite(z) and 0 <= z <= 1),
    ]
    for name, ok in checks:
        if not ok:
            return f"InvalidInput:{name}"
    return "-"


def record(kind: int, args: tuple, dtype: type) -> list[str]:
    """Build one reference or error row from inputs rounded to the target type."""
    args = tuple(float(dtype(v)) for v in args)
    error = error_of(args)
    fields = [NAMES[kind], *map(repr, args), error]
    if error != "-":
        return [*fields, "-", "-", "-", "-", "-", "-"]
    exact = [mp.mpf(v) for v in args]
    o = oracle(kind, *exact)
    x = crosscheck(kind, *exact)
    m = mirror(kind, args, dtype)
    scale = max(abs(args[0]), abs(args[1]))
    measured = max(abs(m[i] - float(o[i])) for i in range(2)) / (
        np.finfo(dtype).eps * scale
    )
    k = 2 ** max(0, int(np.ceil(np.log2(max(1.0, 4 * measured)))))
    return [
        *fields,
        repr(float(o[0])),
        repr(float(o[1])),
        repr(scale),
        str(k),
        repr(float(x[0])),
        repr(float(x[1])),
    ]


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
