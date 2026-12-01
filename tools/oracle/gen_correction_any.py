"""Generate LMTD correction factor data for any arrangement.

Writes tests/data/correction_any*.tsv.

Route O: mpmath at 70 digits, F = NTU_counterflow(v, cr) / NTU_arrangement(v, cr) with the
inverses of formulas.py. Route X: numpy float64 effectiveness of mirror.py and scipy brentq.
Scale: |o| + |p do/dp| + |R do/dR|. k = 256 (the inverse convention, not measured).

Run with the oracle Python and --date YYYY-MM-DD.
"""

import argparse
import pathlib
import platform
import sys
from collections.abc import Callable

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fm
import mirror as mr
import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]
from scipy.optimize import brentq  # pyright: ignore[reportMissingImports]

ARRANGEMENTS = [
    ("Counterflow", "counterflow", mr.counterflow),
    ("ParallelFlow", "parallel_flow", mr.parallel_flow),
    ("CrossflowUnmixed", "crossflow_unmixed", mr.crossflow_unmixed),
    ("CrossflowCmaxMixed", "crossflow_cmax_mixed", mr.cmax_mixed),
    ("CrossflowCminMixed", "crossflow_cmin_mixed", mr.cmin_mixed),
]
RATIOS = [0.25, 0.5, 1 - 2**-20, 1.0, 1 + 2**-20, 2.0, 4.0]
K = 256


def split(p: object, r: object) -> tuple[object, object]:
    """(v, cr) of the crate method: R <= 1 keeps P; R > 1 uses P R and 1 / R."""
    return (p, r) if r <= 1 else (p * r, 1 / r)


def correction(tag: str, p: object, r: object) -> object:
    """Route O value at mp inputs; NoValue as formulas.NoValue."""
    v, cr = split(p, r)
    if v >= 1:
        msg = "P R at or above 1"
        raise fm.NoValue(msg)
    if tag == "counterflow":
        return mp.mpf(1)
    return fm.inverse("counterflow", v, cr) / fm.inverse(tag, v, cr)


def route_x(
    arrangement: tuple[str, str, Callable[..., object]],
    p: object,
    r: object,
    dtype: object,
) -> object:
    """Route X: float64 (or float32) brentq of the mirror effectiveness."""
    tag, fn = arrangement[1], arrangement[2]
    v, cr = split(dtype(p), dtype(r))
    if cr == 0:
        return dtype(1)
    # Route O supplies only a finite bracket scale. Roots still come from independent
    # float64 effectiveness functions and scipy, avoiding a 1e12 interval per row.
    vm, crm = mp.mpf(float(v)), mp.mpf(float(cr))
    hi_c = max(1.0, 2.0 * float(fm.inverse("counterflow", vm, crm)))
    hi_a = max(1.0, 2.0 * float(fm.inverse(tag, vm, crm)))
    ntu_c = brentq(lambda n: mr.counterflow(dtype, n, cr) - v, 0, hi_c, xtol=1e-12, rtol=1e-14)
    ntu_a = brentq(lambda n: fn(dtype, n, cr) - v, 0, hi_a, xtol=1e-12, rtol=1e-14)
    return ntu_c / ntu_a


def scale_of(tag: str, p: object, r: object, o: object) -> object:
    """Return scale from the value and its P and R sensitivities."""
    dp = mp.diff(lambda x: correction(tag, x, r), p)
    dr = mp.diff(lambda x: correction(tag, p, x), r)
    return abs(o) + abs(p * dp) + abs(r * dr)


def generate(date: str, dtype: object) -> str:
    """Generate fixture text for one floating-point type."""
    eps = float(np.finfo(dtype).eps)
    rows = [
        (f"# gen_correction_any.py 1.0; {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
        f"70 dps; eps {eps!r}; inputs rounded to {np.dtype(dtype).name}; "
        "O: inverses of formulas.py; X: mirror.py and brentq; "
        "bound: k eps scale, k 256, scale |o| + |p do/dp| + |R do/dR|"),
        "function\tarrangement\ta1\ta2\terror\to\to_dec\tscale\tk\tx",
    ]

    def emit(row: tuple[object, ...]) -> None:
        arr, p, r, error, o, scale, x = row
        fields = ["correction_factor", arr, repr(p), repr(r), error]
        if o is None:
            fields += ["-", "-", "-", str(K), "-"]
        else:
            assert scale is not None
            assert x is not None
            fields += [repr(float(o)), mp.nstr(o, 30), repr(float(scale)), str(K), repr(x)]
        rows.append("\t".join(fields))

    with mp.workdps(70):
        for arr, tag, fn in ARRANGEMENTS:
            for r in RATIOS:
                rr = float(dtype(r))
                cr_top = mp.mpf(rr) if rr <= 1 else mp.mpf(1) / rr
                sup = float(fm.arrangement_eff(tag, mp.mpf(3000), cr_top))
                v_top = sup if rr <= 1 else sup / rr
                for i in range(8):
                    pf = float(dtype(np.geomspace(1e-6, (1 - 2**-16) * v_top, 8)[i]))
                    if pf <= 0 or pf >= 1:
                        continue
                    if rr * pf >= 1:
                        continue
                    try:
                        o = correction(tag, mp.mpf(pf), mp.mpf(rr))
                    except fm.NoValue:
                        continue
                    scale = scale_of(tag, mp.mpf(pf), mp.mpf(rr), o)
                    x = route_x((arr, tag, fn), pf, rr, dtype)
                    emit((arr, pf, rr, "-", o, scale, float(x)))
        for arr, p, r, error in [
            ("ParallelFlow", -1.0, 0.5, "InvalidInput:p"),
            ("ParallelFlow", 1.5, 0.5, "InvalidInput:p"),
            ("ParallelFlow", 0.3, -1.0, "InvalidInput:r"),
            ("CrossflowBothMixed", 0.3, 0.5, "InvalidInput:arrangement"),
            ("ParallelFlow", 1.0, 1.0, "NoValue"),
            ("CrossflowUnmixed", 1.0, 2.0, "NoValue"),
        ]:
            emit((arr, p, r, error, None, None, None))
    return "\n".join([*rows, ""])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
        text = generate(args.date, dtype)
        (root / f"correction_any{suffix}.tsv").write_text(text, encoding="utf-8")
