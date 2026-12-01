"""Generate both-mixed inverse reference data without calling the Rust crate."""

import argparse
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import brentq, minimize_scalar

PREFIX = "crossflow_both_mixed_"


def effectiveness(n: mp.mpf, cr: mp.mpf) -> mp.mpf:
    """Evaluate the textbook reciprocal relation at high precision."""
    if n == 0:
        return mp.mpf(0)
    if cr == 0:
        return -mp.expm1(-n)
    return 1 / (1 / (-mp.expm1(-n)) + cr / (-mp.expm1(-cr * n)) - 1 / n)


def peak(cr: mp.mpf) -> mp.mpf:
    """Find the derivative zero, and independently check it with mp.diff."""
    def derivative(n: mp.mpf) -> mp.mpf:
        h1 = 1 / (cr * n)**2 - 1 / (mp.expm1(cr * n) * (-mp.expm1(-cr * n)))
        return cr**2 * h1 - 1 / (mp.expm1(n) * (-mp.expm1(-n)))

    # Bracket the first derivative zero before using the root finder.
    hi = mp.mpf(2)
    while derivative(hi) < 0:
        hi *= 2
    n = mp.findroot(derivative, (hi / 2, hi), solver="bisect", maxsteps=260)
    independent = mp.findroot(lambda t: mp.diff(lambda u: effectiveness(u, cr), t),
                              (n * mp.mpf("0.9"), n * mp.mpf("1.1")),
                              solver="bisect", maxsteps=260)
    assert abs(n - independent) < mp.mpf("1e-45") * n
    return n


def mirror(n: float, cr: float) -> float:
    """Evaluate the float64 relation for the independent SciPy route."""
    if n == 0:
        return 0.0
    if cr == 0:
        return float(-np.expm1(-n))
    return float(1 / (1 / (-np.expm1(-n)) + cr / (-np.expm1(-cr * n)) - 1 / n))


def row(function: str, variant: str, args: list[float], error: str = "-",
        values: tuple[mp.mpf, mp.mpf, float | None] | None = None) -> str:
    """Serialize the existing values.tsv column layout."""
    fields = [PREFIX + function, variant, *[repr(a) for a in args]]
    fields += ["-"] * (7 - len(fields))
    fields.append(error)
    if values is None:
        fields += ["-"] * 5
    else:
        oracle, scale, other = values
        fields += [repr(float(oracle)), mp.nstr(oracle, 72), repr(float(scale)), "256",
                   "-" if other is None else repr(other)]
    return "\t".join([*fields, "-"])


def inverse_rows(cr_float: float, epsilon: float, rounded: type,
                 n: mp.mpf) -> list[str]:
    """Make eight inverse inputs, rounded before solving and conditioning."""
    cr = mp.mpf(cr_float)
    top = effectiveness(n, cr)
    rows = []
    for ntu in [mp.mpf("1e-8"), mp.mpf("1e-4"), mp.mpf("0.01"), mp.mpf("0.1"),
                n / 4, n / 2, n * mp.mpf("0.9"), n * mp.mpf("0.99")]:
        v = float(rounded(float(effectiveness(ntu, cr))))
        if v >= top:
            v = float(np.nextafter(rounded(float(top)), rounded(0.0)))
        vm = mp.mpf(v)
        if cr == 0:
            oracle = -mp.log1p(-vm)
        else:
            oracle = mp.findroot(lambda t, vm=vm: effectiveness(t, cr) - vm, (0, n),
                                 solver="bisect", maxsteps=260)
        d1 = mp.diff(lambda t: effectiveness(t, cr), oracle)
        d2 = mp.diff(lambda t: effectiveness(t, cr), oracle, 2)
        condition = abs(vm / d1)
        if d2:
            condition = min(condition, mp.sqrt(2 * abs(vm) / (epsilon * abs(d2))))
        scale = abs(oracle) + condition
        other = brentq(lambda t, v=v: mirror(t, cr_float) - v, 0, float(n),
                       xtol=1e-30, rtol=1e-14)
        rows.append(row("ntu", "rising", [v, cr_float],
                        values=(oracle, scale, other)))
    # The peak rounded upward is the first representable input at/above the peak.
    ceiling = rounded(float(top)) if cr else rounded(1.0)
    if mp.mpf(float(ceiling)) < top:
        ceiling = np.nextafter(ceiling, rounded(np.inf))
    rows += [row("ntu", "peak", [float(ceiling), cr_float], "NoValue"),
             row("ntu", "above", [1.0, cr_float], "NoValue"),
             row("ntu", "zero", [0.0, cr_float], values=(mp.mpf(0), mp.mpf(0), 0.0))]
    return rows


def generate(date: str, rounded: type) -> str:
    """Build both peak fields, inverse roots, and input error rows."""
    epsilon = float(np.finfo(rounded).eps)
    rows = []
    for c in [0.0, 1e-6, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0]:
        cf = float(rounded(c))
        cr = mp.mpf(cf)
        n = peak(cr) if cr else mp.mpf(10)
        if cr:
            other = minimize_scalar(lambda t, cf=cf: -mirror(t, cf), bounds=(1, float(n * 2)),
                                    method="bounded").x
            e = effectiveness(n, cr)
            curvature = mp.diff(lambda t, cr=cr: effectiveness(t, cr), n, 2)
            mixed = mp.diff(lambda r, n=n: mp.diff(lambda t: effectiveness(t, r), n), cr)
            ns = abs(n) + abs(cr * mixed / curvature)
            es = e + abs(cr * mp.diff(lambda r, n=n: effectiveness(n, r), cr))
            rows += [row("peak", "ntu", [cf], values=(n, ns, float(other))),
                     row("peak", "effectiveness", [cf], values=(e, es, mirror(other, cf)))]
        else:
            rows.append(row("peak", "ntu", [cf], "NoValue"))
        rows += inverse_rows(cf, epsilon, rounded, n)
    for bad in [-1.0, 2.0, float("nan"), float("inf"), -float("inf")]:
        rows += [row("peak", "ntu", [bad], "InvalidInput:cr"),
                 row("ntu", "invalid", [bad, 0.5], "InvalidInput:effectiveness"),
                 row("ntu", "invalid", [0.5, bad], "InvalidInput:cr")]
    rows.append(row("ntu", "order", [-1.0, -1.0], "InvalidInput:effectiveness"))
    header = ["# generator: tools/oracle/gen_both_mixed_inverse.py version 1.0",
              (f"# Python {platform.python_version()}, mpmath {mp.__version__}, "
              f"numpy {np.__version__}, scipy {scipy.__version__}; date {date}; 70 digits"),
              "# O: mpmath roots; S: mp.diff peak; X: SciPy minimize_scalar/brentq.",
              "# Bound |y-o| <= 256 eps scale; inverse scale = |o| + min(|v/e'|,",
              "# sqrt(2 |v|/(eps |e''|))); peak scale = |o| + |cr do/dcr|.",
              "# X: |y-x| <= bound + |x-o|; peak error input rounds the peak upward.",
              "function\tvariant\ta1\ta2\ta3\ta4\ta5\terror\to\to_dec\tscale\tk\tx\tmono"]
    return "\n".join([*header, *rows, ""])


def main() -> None:
    """Write only the two task-owned data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 70
    out = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
    out.mkdir(exist_ok=True)
    for suffix, rounded in [("", np.float64), ("_f32", np.float32)]:
        (out / f"both_mixed_inverse{suffix}.tsv").write_text(
            generate(args.date, rounded), encoding="utf-8")


if __name__ == "__main__":
    main()
