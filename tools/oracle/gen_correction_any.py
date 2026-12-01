"""Generate LMTD correction factor data for any arrangement.

Writes tests/data/correction_any*.tsv.

Route O: mpmath at 70 digits, using formulas.py. Route X: numpy closed forms from formulas.py.
Scale: |o| + |p do/dp| + |R do/dR|. k = 256 (the inverse convention, not measured).

Run with the oracle Python and --date YYYY-MM-DD.
"""

import argparse
import pathlib
import platform
import sys
from typing import Any

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fm
import mirror as mr
import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]

ARRANGEMENTS = [
    ("Counterflow", "counterflow", mr.counterflow),
    ("ParallelFlow", "parallel_flow", mr.parallel_flow),
    ("CrossflowUnmixed", "crossflow_unmixed", mr.crossflow_unmixed),
    ("CrossflowCmaxMixed", "crossflow_cmax_mixed", mr.cmax_mixed),
    ("CrossflowCminMixed", "crossflow_cmin_mixed", mr.cmin_mixed),
]
RATIOS = [0.25, 0.5, 1 - 2**-20, 1.0, 1 + 2**-20, 2.0, 4.0]
K = 256


def generate(date: str, dtype: Any) -> str:
    """Generate fixture text for one floating-point type."""
    eps = float(np.finfo(dtype).eps)
    rows = [
        (f"# gen_correction_any.py 1.0; {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
        f"70 dps; eps {eps!r}; inputs rounded to {np.dtype(dtype).name}; "
        "O: formulas.py; X: numpy closed forms; "
        "bound: k eps scale, k 256, scale |o| + |p do/dp| + |R do/dR|"),
        "function\tarrangement\ta1\ta2\terror\to\to_dec\tscale\tk\tx",
    ]

    def emit(row: tuple[Any, ...]) -> None:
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
                    v, cr = (mp.mpf(pf), mp.mpf(rr)) if rr <= 1 else (mp.mpf(pf * rr), 1 / mp.mpf(rr))
                    try:
                        if v >= 1:
                            raise fm.NoValue("P R at or above 1")
                        o = (mp.mpf(1) if tag == "counterflow" else
                             fm.inverse("counterflow", v, cr) / fm.inverse(tag, v, cr))
                    except fm.NoValue:
                        continue
                    pressure = mp.mpf(pf)
                    dp = mp.diff(lambda q, name=tag, ratio=rr:
                                 fm.inverse("counterflow", q if ratio <= 1 else q * ratio,
                                            ratio if ratio <= 1 else 1 / ratio) /
                                 fm.inverse(name, q if ratio <= 1 else q * ratio,
                                            ratio if ratio <= 1 else 1 / ratio), mp.mpf(pf))
                    dr = mp.diff(lambda q, name=tag, pressure=pressure:
                                 fm.inverse("counterflow", pressure if q <= 1 else pressure * q,
                                            q if q <= 1 else 1 / q) /
                                 fm.inverse(name, pressure if q <= 1 else pressure * q,
                                            q if q <= 1 else 1 / q), mp.mpf(rr))
                    scale = abs(o) + abs(mp.mpf(pf) * dp) + abs(mp.mpf(rr) * dr)
                    if cr == 0:
                        x = np.float64(1)
                    else:
                        xc = fm.np_inverse("counterflow", float(v), float(cr))
                        xa = fm.np_inverse(tag, float(v), float(cr))
                        assert xc is not None and xa is not None
                        x = float(xc) / float(xa)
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
