"""Generate independent O/S/X both-mixed data; run with --date YYYY-MM-DD."""
import argparse
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]
from formulas import both_mixed_eff as effectiveness
from mirror import both_mixed
from scipy.optimize import brentq, minimize_scalar  # pyright: ignore[reportMissingImports]


def peak(cr: mp.mpf) -> mp.mpf:
    """Find the analytic derivative zero and check independently with mp.diff."""
    def derivative(n: mp.mpf) -> mp.mpf:
        return 1 / n**2 - cr**2 / (mp.expm1(cr*n) * -mp.expm1(-cr*n)) - (
            1 / (mp.expm1(n) * -mp.expm1(-n)))
    hi = mp.mpf(2)
    while derivative(hi) < 0:
        hi *= 2
    n = mp.findroot(derivative, (hi/2, hi), solver="bisect", maxsteps=260)
    s = mp.findroot(lambda t: mp.diff(lambda u: effectiveness(u, cr), t),
                    (n*mp.mpf("0.9"), n*mp.mpf("1.1")), solver="bisect", maxsteps=260)
    assert abs(n-s) < mp.mpf("1e-45")*n
    return n

def mirror(n: float, cr: float) -> float:
    """Use the existing float64 forward route with SciPy solvers."""
    return float(both_mixed(np.float64, n, cr))

def generate(date: str, rounded: type) -> str:
    """Round inputs first; emit roots, condition scales and representative errors."""
    rows = [(f"# gen_both_mixed_inverse.py v1.1; {date}; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; 70 dps"),
            "# O: findroot; S: mp.diff; X: minimize_scalar/brentq; bound: 256 eps scale.",
            "# inverse scale=|o|+min(|v/e'|,sqrt(2|v|/(eps|e''|))); peak=|o|+|cr do/dcr|.",
            "function\tvariant\ta1\ta2\ta3\ta4\ta5\terror\to\to_dec\tscale\tk\tx\tmono"]
    def emit(fn: str, variant: str, args: list[float], error: str = "-", *,
             o: mp.mpf = 0, scale: mp.mpf = 0, x: float = 0) -> None:
        fields = ["crossflow_both_mixed_"+fn, variant, *map(repr, args)]
        fields += ["-"] * (7-len(fields)) + [error]
        fields += ([repr(float(o)), mp.nstr(o, 72), repr(float(scale)), "256", repr(float(x))]
                   if error == "-" else ["-"]*5)
        rows.append("\t".join([*fields, "-"]))
    for c in (0.0, 1e-6, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0):
        cf = float(rounded(c))
        cr = mp.mpf(cf)
        n = peak(cr) if cr else mp.mpf(10)
        top = effectiveness(n, cr) if cr else mp.mpf(1)
        if cr:
            x = minimize_scalar(lambda t, cf=cf: -mirror(t, cf), bounds=(1, float(n*2)),
                                method="bounded").x
            curvature = mp.diff(lambda t, cr=cr: effectiveness(t, cr), n, 2)
            mixed = mp.diff(lambda r, n=n: mp.diff(lambda t: effectiveness(t, r), n), cr)
            emit("peak", "ntu", [cf], o=n, scale=n+abs(cr*mixed/curvature), x=x)
        else:
            emit("peak", "ntu", [cf], "NoValue")
        for ntu in (mp.mpf("1e-8"), mp.mpf("1e-4"), mp.mpf("0.01"), mp.mpf("0.1"),
                    n/4, n/2, n*mp.mpf("0.9"), n*mp.mpf("0.99")):
            v = float(rounded(float(effectiveness(ntu, cr))))
            if v >= top:
                v = float(np.nextafter(rounded(float(top)), rounded(0)))
            vm = mp.mpf(v)
            o = (-mp.log1p(-vm) if not cr else mp.findroot(
                lambda t, vm=vm, cr=cr: effectiveness(t, cr)-vm, (0, n), solver="bisect", maxsteps=260))
            d1 = mp.diff(lambda t, cr=cr: effectiveness(t, cr), o)
            d2 = mp.diff(lambda t, cr=cr: effectiveness(t, cr), o, 2)
            scale = abs(o)+min(abs(vm/d1), mp.sqrt(2*abs(vm)/(np.finfo(rounded).eps*abs(d2))))
            x = brentq(lambda t, v=v, cf=cf: mirror(t, cf)-v, 0, float(n), xtol=1e-30, rtol=1e-14)
            emit("ntu", "rising", [v, cf], o=o, scale=scale, x=x)
        ceiling = rounded(float(top))
        if mp.mpf(float(ceiling)) < top:
            ceiling = np.nextafter(ceiling, rounded(np.inf))
        emit("ntu", "peak", [float(ceiling), cf], "NoValue")
        if cr:
            emit("ntu", "above", [1.0, cf], "NoValue")
    emit("peak", "invalid", [float("nan")], "InvalidInput:cr")
    emit("ntu", "order", [-1.0, -1.0], "InvalidInput:effectiveness")
    return "\n".join([*rows, ""])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70):
        for suffix, rounded in (("", np.float64), ("_f32", np.float32)):
            root = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
            path = root / f"both_mixed_inverse{suffix}.tsv"
            path.write_text(generate(args.date, rounded), encoding="utf-8")
