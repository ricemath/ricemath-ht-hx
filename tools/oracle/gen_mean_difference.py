"""Generate temperature-derived O/X references with --date YYYY-MM-DD."""

import argparse
import importlib
import math
import pathlib
import platform
import sys
from typing import Any

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]
from scipy.optimize import brentq  # pyright: ignore[reportMissingImports]

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
mr = importlib.import_module("mirror")
TAGS = {"cf": "counterflow", "pf": "parallel_flow", "st1": "shell_tube_1",
        "st2": "shell_tube_2", "st4": "shell_tube_4", "cu": "crossflow_unmixed",
        "cmaxm": "crossflow_cmax_mixed", "cminm": "crossflow_cmin_mixed"}
DT = type[np.floating[Any]]


def references(
    tag: str, args: list[float], n: float, dtype: DT,
) -> list[tuple[str, Any, float, float]]:
    """Calculate O, X, and the numpy mirror for each scalar output."""
    thi, tho, tci, tco, duty = map(mp.mpf, args)
    p, r = (tco - tci) / (thi - tci), (thi - tho) / (tco - tci)
    e, cr = (p, r) if r <= 1 else (p * r, 1 / r)
    no = fm.inverse_s(tag, e, cr)
    if no is None:
        no = mp.findroot(lambda z: fm.arrangement_eff(tag, z, cr) - e, (n * 0.99, n * 1.01))
    mean = fm.cf_lmtd(thi, tho, tci, tco) * fm.inverse_s("counterflow", e, cr) / no
    # X: infer capacity rates from energy balances, then UA = NTU Cmin.
    cmin = float(duty / (max(tco - tci, thi - tho)))
    h, ho, c, co, q = map(dtype, args)
    pm, rm = dtype((co - c) / (h - c)), dtype((h - ho) / (co - c))
    em, cm = (pm, rm) if rm <= 1 else (dtype(pm * rm), dtype(1 / rm))
    # Keep route X in float64; use rounded P and R for the typed mirror roots.
    roots = [brentq(lambda n, dt=dt, kind=kind, ratio=ratio, target=target:
                    mr.effectiveness(dt, kind, n, ratio) - target,
                    1e-12, 100.0, xtol=1e-30,
                    rtol=max(1e-15, 2 * float(np.finfo(dt).eps)))
             for dt, kind, target, ratio in (
                 (np.float64, tag, float(e), float(cr)),
                 (dtype, "counterflow", float(em), float(cm)),
                 (dtype, tag, float(em), float(cm)))]
    ux = roots[0] * cmin
    if tag.startswith("shell_tube_"):
        factor = mr.correction_factor(dtype, pm, rm, int(tag.rsplit("_", 1)[1]))
    else:
        factor = dtype(roots[1] / roots[2])
    mm = dtype(factor * mr.counterflow_lmtd(dtype, h, ho, c, co))
    return [("p_and_r", p, float(p), float(pm)), ("p_and_r", r, float(r), float(rm)),
            ("mean_temperature_difference", mean, float(duty) / ux, float(mm)),
            ("ua_from_temperatures", duty / mean, ux, float(dtype(q / mm)))]


def generate(date: str, dtype: DT) -> str:
    """Emit references and errors with per-row measured power-of-two bounds."""
    eps = float(np.finfo(dtype).eps)
    rows = [(f"# gen_mean_difference.py v1.0; {date}; Python {platform.python_version()}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
             "70 dps; O: textbook F LMTD; X: scipy brentq, UA=NTU Cmin; "
             "scale=|o| (1 for zero); k=power of 2 >= max(256, 4 mirror error/eps/scale); "
             "a6 selects P (0) or R (1); inputs rounded independently per type"),
            "function\tarrangement\ta1\ta2\ta3\ta4\ta5\ta6\terror\to\tscale\tk\tx"]
    for code, tag in TAGS.items():
        for cr in (0.0, 0.5, 1.0):
            for n in (0.1, 0.5, 1.0, 3.0, 5.0):
                e = fm.arrangement_eff(tag, mp.mpf(n), mp.mpf(cr))
                args = [float(dtype(v)) for v in (100, 100 - 80 * e * cr, 20, 20 + 80 * e, 80 * e)]
                for i, (fn, o, x, mirror) in enumerate(references(tag, args, n, dtype)):
                    scale = float(abs(o)) or 1.0
                    units = max(1.0, 4 * abs(mirror - float(o)) / (eps * scale))
                    k = 1 << max(8, math.ceil(math.log2(units)))
                    a = [args[2], args[3], args[0], args[1], 0.0] if i < 2 else args
                    fields = [fn, code, *map(repr, a), str(i if i < 2 else 0), "-",
                              repr(float(o)), repr(scale), str(k), repr(x)]
                    rows.append("\t".join(fields))
    # Append invalid inputs, unsupported arrangements and domain boundaries.
    big = float(dtype(float(np.finfo(dtype).max) * 0.75))
    for fn in ("p_and_r", "mean_temperature_difference", "ua_from_temperatures"):
        names = ("t_in", "t_out", "t_other_in", "t_other_out") if fn == "p_and_r" else (
            "t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out")
        base = [20.0, 40.0, 100.0, 80.0, 120.0] if fn == "p_and_r" else (
            [100.0, 80.0, 20.0, 40.0, 120.0])
        cases = []
        for i, name in enumerate(names):
            a = base.copy()
            a[i] = float("nan")
            cases.append(("cf", a, f"InvalidInput:{name}"))
        cases.extend((("cf", [100.0] * 4 + [120.0], "NoValue"),
                      ("cf", [100.0, 10.0, 20.0, 110.0, 120.0], "NoValue")))
        if fn == "p_and_r":
            cases.extend(("cf", [*a, 0.0], "NoValue") for a in (
                [20.0, 20.0, 100.0, 80.0], [20.0, 40.0, 20.0, 0.0],
                [20.0, 40.0, 100.0, 120.0], [-big, big, big, 0.0]))
        else:
            cases.extend((("both", base, "InvalidInput:arrangement"),
                          ("st0", base, "InvalidInput:shell_passes")))
        if fn == "ua_from_temperatures":
            cases.extend(("cf", [*base[:4], bad], "InvalidInput:duty")
                         for bad in (-1.0, float("inf"), float("nan")))
        for code, a, error in cases:
            rows.append("\t".join([fn, code, *map(repr, a), "0", error, "-", "-", "4", "-"]))
    return "\n".join([*rows, ""])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    with mp.workdps(70):
        for suffix, dt in (("", np.float64), ("_f32", np.float32)):
            root_path = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
            path = root_path / f"mean_difference{suffix}.tsv"
            path.write_text(generate(options.date, dt), encoding="utf-8")
