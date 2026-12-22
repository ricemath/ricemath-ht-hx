"""Generate independent mpmath reference values of the both-mixed crossflow F factor.

Run with --date YYYY-MM-DD. Route O: findroot of the both-mixed effectiveness (formulas.py)
and the counterflow NTU in closed form. Route S: the same root by bisection on a different
bracket, compared at 40 digits. Shares no code with the crate.
"""
import argparse
import pathlib
import platform
import sys
from collections.abc import Callable
from typing import Any

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
from formulas import both_mixed_eff as eff


def peak(cr: mp.mpf) -> mp.mpf:
    """Zero of d eps / d NTU for cr > 0, found by bisection on the numeric derivative."""
    def d(n: mp.mpf) -> mp.mpf:
        return mp.diff(lambda t: eff(t, cr), n)
    hi = mp.mpf(2)
    while d(hi) > 0:
        hi *= 2
    return mp.findroot(d, (hi / 2, hi), solver="bisect", maxsteps=300)


def counter_ntu(v: mp.mpf, cr: mp.mpf) -> mp.mpf:
    """Counterflow NTU from the effectiveness."""
    if cr == 1:
        return v / (1 - v)
    return mp.log((1 - cr * v) / (1 - v)) / (1 - cr)


def generate(date: str, rounded: Callable[..., Any]) -> str:
    """Return the whole TSV text for one run date."""
    rows: list[str] = [(f"# gen_both_mixed_f.py v1.0; {date}; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; 70 dps; "
            "O: findroot on both_mixed_eff; S: bisection; F = NTU_counter/NTU_both_mixed."),
            "function\tvariant\tp\tr\terror\to\to_dec"]
    fn = "crossflow_both_mixed_correction_factor"
    for r in (0.0, 0.25, 0.5, 1.0, 2.0, 4.0):
        rf = float(rounded(r))
        cr = mp.mpf(rf) if rf <= 1 else 1 / mp.mpf(rf)
        n_peak = peak(cr) if cr else mp.mpf(40)
        top = eff(n_peak, cr) if cr else mp.mpf(1)
        for frac in (mp.mpf("1e-4"), mp.mpf("0.05"), mp.mpf("0.2"), mp.mpf("0.5"), mp.mpf("0.8")):
            ntu = n_peak * frac
            v0 = eff(ntu, cr)
            p = float(rounded(float(v0 if rf <= 1 else v0 / rf)))
            v = mp.mpf(p) if rf <= 1 else mp.mpf(p) * mp.mpf(rf)
            if v >= top or v >= 1:
                continue
            def g(t: mp.mpf, cr: mp.mpf = cr, v: mp.mpf = v) -> mp.mpf:
                return eff(t, cr) - v

            o = mp.findroot(g, (0, n_peak), solver="bisect", maxsteps=300)
            s = mp.findroot(g, (o / 2, min(o * 2, n_peak)), solver="bisect", maxsteps=300)
            assert abs(o - s) < mp.mpf("1e-40") * o
            f = counter_ntu(v, cr) / o
            rows.append(f"{fn}\tvalue\t{p!r}\t{rf!r}\t-\t{float(f)!r}\t{mp.nstr(f, 72)}")
        if cr:
            above = float(rounded(float(top))) if rf <= 1 else float(rounded(float(top / rf)))
            if mp.mpf(above) * max(1, rf) <= top:
                above = float(np.nextafter(rounded(above), rounded(2)))
            if above <= 1:
                rows.append(f"{fn}\tpeak\t{above!r}\t{rf!r}\tNoValue\t-\t-")
    rows.extend((
        f"{fn}\tzero\t0.0\t0.5\t-\t1.0\t1",
        f"{fn}\torder\t-1.0\t-1.0\tInvalidInput:p\t-\t-",
        f"{fn}\torder\t0.5\t-1.0\tInvalidInput:r\t-\t-",
    ))
    return "\n".join([*rows, ""])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70):
        for suffix, rounded in (("", np.float64), ("_f32", np.float32)):
            root = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
            (root / f"both_mixed_f{suffix}.tsv").write_text(generate(args.date, rounded),
                                                           encoding="utf-8")
