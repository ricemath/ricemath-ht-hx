"""Generate independent equal-unit series references; run with --date YYYY-MM-DD."""
import argparse
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import numpy as np
from formulas import combine_shells, mp, scipy

NAMES = ["series_counterflow_effectiveness", "series_counterflow_unit_effectiveness",
         "series_parallel_effectiveness", "series_parallel_unit_effectiveness"]
HEADER = ["function", "arrangement", "a1", "a2", "a3", "a4", "a5", "a6",
          "error", "o", "scale", "k", "x"]


def oracle(x: mp.mpf, cr: mp.mpf, n: int, kind: int) -> mp.mpf:
    """Evaluate the textbook power relations at 70 digits, independent of Rust."""
    if n == 1 or x in (0, 1):
        return x
    if kind >= 2:
        power = mp.mpf(1) / n if kind == 3 else n
        return (1 - (1 - x * (1 + cr)) ** power) / (1 + cr)
    if cr == 1:
        return x / (n - (n - 1) * x) if kind == 1 else n * x / (1 + (n - 1) * x)
    if kind == 1:
        q = (1 - x * cr) / (1 - x)
        q = q ** (mp.mpf(1) / n)
        return (q - 1) / (q - cr)
    return combine_shells(x, cr, n)


def mirror(x: float, cr: float, n: int, kind: int, dtype: type) -> float:
    """Measure the stable method with numpy arithmetic of the requested type."""
    x, cr, count, one = dtype(x), dtype(cr), dtype(n), dtype(1)
    if n == 1 or x == 0 or (kind < 2 and x == 1):
        return float(x)
    if kind >= 2:
        z = np.log1p(-x * (one + cr))
        return float(-np.expm1(z / count if kind == 3 else z * count) / (one + cr))
    d = one - cr
    if kind == 1:
        if d == 0:
            return float(x / (count - (count - one) * x))
        h = np.expm1(np.log1p(x * d / (one - x)) / count)
        return float(h / (h + d))
    w = x / (one - x)
    if d == 0:
        return float(count * w / (count * w + one))
    return float(one / (one + d / np.expm1(count * np.log1p(w * d))))


def record(kind: int, args: tuple[float, float, int], dtype: type) -> list[str]:
    """Build one reference or error row after rounding inputs to their target type."""
    x, cr, n = args
    error = "-"
    if not np.isfinite(x) or not 0 <= x <= 1:
        error = "InvalidInput:" + ("effectiveness" if kind % 2 else "unit_effectiveness")
    elif not np.isfinite(cr) or not 0 <= cr <= 1:
        error = "InvalidInput:cr"
    elif n == 0:
        error = "InvalidInput:units"
    elif kind >= 2 and x >= float(dtype(1) / (dtype(1) + dtype(cr))):
        error = "NoValue"
    fields = [NAMES[kind], "pf" if kind >= 2 else "cf", repr(x), repr(cr), str(n),
              "-", "-", "-", error]
    if error != "-":
        return [*fields, "-", "-", "-", "-"]
    o = float(oracle(mp.mpf(x), mp.mpf(cr), n, kind))
    scale = abs(o) if o else 1.0
    measured = abs(mirror(x, cr, n, kind, dtype) - o) / (np.finfo(dtype).eps * scale)
    k = 2 ** max(0, int(np.ceil(np.log2(max(1.0, 4 * measured)))))
    # Route X uses float64 forward values and scipy brentq for inverses.
    if kind % 2 == 0 or x in (0, 1):
        crosscheck = mirror(x, cr, n, kind, np.float64)
    else:
        upper = np.nextafter(1 / (1 + cr), 0) if kind == 3 else 1.0
        crosscheck = scipy.optimize.brentq(
            lambda u: mirror(u, cr, n, kind - 1, np.float64) - x,
            0.0, upper, xtol=1e-30, rtol=1e-15)
    return [*fields, repr(o), repr(scale), str(k), repr(crosscheck)]


def generate(date: str, dtype: type) -> str:
    """Emit O/X rows and a per-function power-of-two mirror tolerance."""
    rows = []
    for kind in range(4):
        for n in (1, 2, 3, 4, 8, 32):
            for cr in (0.0, 0.5, 1 - 2 ** -20, 1.0):
                rows.extend(record(kind, (float(dtype(x)), float(dtype(cr)), n), dtype)
                            for x in (0.0, 1e-6, 0.01, 0.25, 0.49, 0.75, 0.99, 1.0))
        for x, cr, n in ((0.2, 0.5, 0), (1.2, 0.5, 2), (0.2, -1.0, 2),
                         (float("nan"), 0.5, 0), (0.2, float("inf"), 0)):
            rows.append(record(kind, (float(dtype(x)), float(dtype(cr)), n), dtype))
    for name in NAMES:
        group = [r for r in rows if r[0] == name and r[8] == "-"]
        k = max(int(r[11]) for r in group)
        for row in group:
            row[11] = str(k)
    note = (f"# gen_series_units.py v1.0; {date}; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            "70 dps; O: textbook power relations; X: float64 forward and brentq inverse; "
            "scale=abs(o), or 1 at zero; k=2^j >= 4 times maximum mirror error/eps/scale "
            "per function and type; bound=k eps scale; X bound adds abs(x-o).")
    return "\n".join([note, "\t".join(HEADER), *("\t".join(r) for r in rows), ""])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70), np.errstate(over="ignore"):
        for suffix, rounded in (("", np.float64), ("_f32", np.float32)):
            path = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
            (path / f"series_units{suffix}.tsv").write_text(
                generate(args.date, rounded), encoding="utf-8")
