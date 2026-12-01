"""Generate O/X rows of the NTU dispatcher and of UA sizing; run with --date YYYY-MM-DD."""
import argparse
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]
from formulas import arrangement_eff, mp_bisect
from mirror import effectiveness as mirror_effectiveness
from scipy.optimize import brentq  # pyright: ignore[reportMissingImports]

TAGS = {"cf": "counterflow", "pf": "parallel_flow", "st1": "shell_tube_1",
        "st2": "shell_tube_2", "cu": "crossflow_unmixed", "cmaxm": "crossflow_cmax_mixed",
        "cminm": "crossflow_cmin_mixed"}
HEADER = ["function", "arrangement", "a1", "a2", "a3", "a4", "a5", "a6", "error",
          "o", "scale", "k", "x"]


def mp_ntu(tag: str, eps: mp.mpf, cr: mp.mpf) -> mp.mpf:
    """Route O: bisection on the forward effectiveness at 70 digits."""
    if eps == 0:
        return mp.mpf(0)

    def gap(n: mp.mpf) -> mp.mpf:
        return arrangement_eff(tag, n, cr) - eps

    hi = mp.mpf(1)
    while gap(hi) < 0:
        hi *= 2
    return mp_bisect(gap, mp.mpf("1e-40"), hi)


def x_ntu(tag: str, eps: float, cr: float) -> float:
    """Route X: scipy brentq on the float64 mirror."""
    def gap(n: float) -> float:
        return mirror_effectiveness(np.float64, tag, n, cr) - eps
    return brentq(gap, 1e-12, 200.0, xtol=1e-30, rtol=1e-15)


def generate(date: str, rounded: type) -> str:
    """Emit the header, the ntu rows, the UA rows and the error rows."""
    note = (f"# gen_sizing.py v1.0; {date}; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            "70 dps; O: bisection on the forward effectiveness; X: scipy brentq on the mirror; "
            "bound: 256 eps scale; ntu scale=|o|+|v/e'|; ua scale=|o|+cmin|v/e'|.")
    rows = [note]
    rows.append("\t".join(HEADER))

    def emit(fn: str, code: str, args: list[float], error: str = "-",
             values: tuple[mp.mpf, mp.mpf, float] | None = None) -> None:
        fields = [fn, code] + [repr(float(a)) for a in args]
        fields += ["-"] * (6 - len(args)) + [error]
        if values is None:
            fields += ["-", "-", "256", "-"]
        else:
            o, scale, x = values
            fields += [repr(float(o)), repr(float(scale)), "256", repr(float(x))]
        rows.append("\t".join(fields))

    for code, tag in TAGS.items():
        for cr0 in (0.0, 0.5, 1.0):
            cr = float(rounded(cr0))
            crm = mp.mpf(cr)
            for ntu0 in (0.1, 1.0, 3.0):
                e = float(rounded(float(arrangement_eff(tag, mp.mpf(ntu0), crm))))
                o = mp_ntu(tag, mp.mpf(e), crm)
                slope = mp.diff(lambda t, tag=tag, crm=crm: arrangement_eff(tag, t, crm), o)
                scale = abs(o) + abs(mp.mpf(e) / slope)
                emit("ntu", code, [e, cr], values=(o, scale, x_ntu(tag, e, cr)))
    emit("ntu", "both", [0.5, 0.5], "InvalidInput:arrangement")
    emit("ntu", "pf", [0.9, 0.5], "NoValue")
    emit("ntu", "cf", [1.0, 0.5], "NoValue")
    emit("ntu", "cf", [-1.0, 0.5], "InvalidInput:effectiveness")
    emit("ntu", "cf", [0.5, 2.0], "InvalidInput:cr")

    temps = [(100.0, 20.0), (150.0, 30.0), (90.0, 10.0)]
    flows = [(2.0, 3.0), (3.0, 2.0), (1.0, 1.0), (0.5, 4.0)]
    cases = [(t, f, eps) for t in temps for f in flows for eps in (0.3, 0.8)]
    for (th0, tc0), (ch0, cc0), eps0 in cases[:20]:
        th, tc, ch, cc = (float(rounded(v)) for v in (th0, tc0, ch0, cc0))
        cmin, cmax = min(ch, cc), max(ch, cc)
        cr = float(rounded(cmin / cmax))
        dt = th - tc
        duty = float(rounded(eps0 * cmin * dt))
        code = "cf"
        e = mp.mpf(duty) / (mp.mpf(cmin) * mp.mpf(dt))
        o_ntu = mp_ntu(TAGS[code], e, mp.mpf(cr))
        cr_mp = mp.mpf(cr)
        slope = mp.diff(lambda t, tag=TAGS[code], cr=cr_mp: arrangement_eff(tag, t, cr), o_ntu)
        scale = abs(o_ntu * cmin) + abs(cmin * e / slope)
        x = x_ntu(TAGS[code], duty / (cmin * dt), cr) * cmin
        emit("size_ua", code, [th, tc, ch, cc, duty], values=(o_ntu * mp.mpf(cmin), scale, x))
    emit("size_ua", "cf", [100.0, 20.0, 2.0, 3.0, 0.0], values=(0.0, 1.0, 0.0))
    emit("size_ua", "both", [100.0, 20.0, 2.0, 3.0, 50.0], "InvalidInput:arrangement")
    emit("size_ua", "cf", [20.0, 100.0, 2.0, 3.0, 50.0], "InvalidInput:t_cold_in")
    emit("size_ua", "cf", [100.0, 100.0, 2.0, 3.0, 50.0], "NoValue")
    emit("size_ua", "cf", [100.0, 20.0, 0.0, 3.0, 50.0], "InvalidInput:c_hot")
    emit("size_ua", "cf", [100.0, 20.0, 2.0, 3.0, -1.0], "InvalidInput:duty")
    emit("size_ua", "cf", [100.0, 20.0, 2.0, 3.0, 1000.0], "InvalidInput:effectiveness")
    return "\n".join([*rows, ""])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70):
        for suffix, rounded in (("", np.float64), ("_f32", np.float32)):
            root = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
            path = root / f"sizing{suffix}.tsv"
            path.write_text(generate(args.date, rounded), encoding="utf-8")
