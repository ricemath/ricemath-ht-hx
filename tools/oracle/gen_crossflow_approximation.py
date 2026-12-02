"""Generate approximation comparison rows under tests/data/.

Route O is the closed form at 50 decimal digits. Route X is the exact
crossflow series evaluated as a sum of regularized incomplete gamma products.
"""
import argparse
import datetime
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np
import scipy

GRID_NTU = [0, 1e-6, 0.01, 0.1, 0.5, 1, 2, 5, 10, 20, 50]
GRID_CR = [0, 1e-6, 0.25, 0.5, 0.75, 1]


def approximation(x, cr):
    if x == 0:
        return mp.mpf(0)
    if cr == 0:
        return 1 - mp.exp(-x)
    return 1 - mp.exp((x**mp.mpf("0.22") / cr) * (mp.exp(-cr*x**mp.mpf("0.78")) - 1))


def exact(x, cr):
    if x == 0:
        return mp.mpf(0)
    if cr == 0:
        return 1 - mp.exp(-x)
    y = cr*x
    def term(n):
        n = int(n)
        p = mp.gammainc(n+1, 0, x, regularized=True)
        q = mp.gammainc(n+1, 0, y, regularized=True)
        return p*q/y
    return mp.nsum(term, [0, mp.inf])


def render(dtype, date):
    eps = float(np.finfo(dtype).eps)
    name = np.dtype(dtype).name
    lines = [f"# gen_crossflow_approximation.py 1.0; {date}; Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; 50 dps; rounded inputs {name}; O approximation, X exact series; bound k eps |o|", "function\tvariant\ta1\ta2\terror\to\to_dec\tscale\tk\tx"]
    with mp.workdps(50):
        for raw_x in GRID_NTU:
            for raw_c in GRID_CR:
                x, c = float(dtype(raw_x)), float(dtype(raw_c))
                xx, cc = mp.mpf(x), mp.mpf(c)
                o, series = approximation(xx, cc), exact(xx, cc)
                if abs(o-series) > mp.mpf("0.04"):
                    raise ValueError(f"approximation error {abs(o-series)} exceeds 0.04 at {x}, {c}")
                scale = abs(o)
                k = 128
                lines.append("\t".join(["crossflow_unmixed_effectiveness_approx", "default", repr(x), repr(c), "-", repr(float(o)), mp.nstr(o, 30), repr(float(scale),), str(k), repr(float(series))]))
        lines += ["crossflow_unmixed_effectiveness_approx\tntu_negative\t-1\t0\tInvalidInput:ntu\t-\t-\t-\t128\t-", "crossflow_unmixed_effectiveness_approx\tcr_above_one\t1\t1.1\tInvalidInput:cr\t-\t-\t-\t128\t-"]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[2]
    (root / "tests/data/crossflow_approximation.tsv").write_text(render(np.float64, args.date))
    (root / "tests/data/crossflow_approximation_f32.tsv").write_text(render(np.float32, args.date))


if __name__ == "__main__":
    main()
