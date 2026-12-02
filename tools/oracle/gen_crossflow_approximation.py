"""Generate comparison rows for the both-unmixed crossflow approximation."""

from __future__ import annotations

import argparse
import datetime as dt
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

GRID_NTU = [0, 1e-6, 0.01, 0.1, 0.5, 1, 2, 5, 10, 20, 50]
GRID_CR = [0, 1e-6, 0.25, 0.5, 0.75, 1]


def approximation(x: mp.mpf, cr: mp.mpf) -> mp.mpf:
    """Return the closed-form approximation at high precision."""
    if x == 0:
        return mp.mpf(0)
    if cr == 0:
        return 1 - mp.exp(-x)
    return 1 - mp.exp((x**mp.mpf("0.22") / cr) * (mp.exp(-cr * x**mp.mpf("0.78")) - 1))


def exact(x: mp.mpf, cr: mp.mpf) -> mp.mpf:
    """Return the series from regularized incomplete gamma functions."""
    if x == 0:
        return mp.mpf(0)
    if cr == 0:
        return 1 - mp.exp(-x)
    y = cr * x

    def term(n: mp.mpf) -> mp.mpf:
        index = int(n)
        p = mp.gammainc(index + 1, 0, x, regularized=True)
        q = mp.gammainc(index + 1, 0, y, regularized=True)
        return p * q / y

    return mp.nsum(term, [0, mp.inf])


def render(dtype: type[np.floating], date: str) -> str:
    """Format one TSV file for the requested numpy float type."""
    eps = float(np.finfo(dtype).eps)
    name = np.dtype(dtype).name
    header = (
        f"# gen_crossflow_approximation.py 1.0; {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
        f"50 dps; eps {eps}; rounded inputs {name}; O approximation, X exact series; "
        "bound k eps |o|"
    )
    lines = [header, "function\tvariant\ta1\ta2\terror\to\to_dec\tscale\tk\tx"]
    with mp.workdps(50):
        for raw_x in GRID_NTU:
            for raw_c in GRID_CR:
                x, cr = float(dtype(raw_x)), float(dtype(raw_c))
                x_mp, cr_mp = mp.mpf(x), mp.mpf(cr)
                o, series = approximation(x_mp, cr_mp), exact(x_mp, cr_mp)
                if abs(o - series) > mp.mpf("0.04"):
                    message = f"error {abs(o - series)} exceeds 0.04 at {x}, {cr}"
                    raise ValueError(message)
                fields = [
                    "crossflow_unmixed_effectiveness_approx", "default", repr(x), repr(cr),
                    "-", repr(float(o)), mp.nstr(o, 30), repr(float(abs(o))), "128",
                    repr(float(series)),
                ]
                lines.append("\t".join(fields))
    lines.extend([
        "crossflow_unmixed_effectiveness_approx\tntu_negative\t-1\t0\tInvalidInput:ntu\t-\t-\t-\t128\t-",
        "crossflow_unmixed_effectiveness_approx\tcr_above_one\t1\t1.1\tInvalidInput:cr\t-\t-\t-\t128\t-",
    ])
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write the f64 and f32 generated tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(tz=dt.UTC).date().isoformat())
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[2]
    (root / "tests/data/crossflow_approximation.tsv").write_text(render(np.float64, args.date))
    (root / "tests/data/crossflow_approximation_f32.tsv").write_text(render(np.float32, args.date))


if __name__ == "__main__":
    main()
