"""Derivatives of the part 3 functions at 50 digits, the `p3:` rows of uncertain_reference.tsv.

The shell, series and flow effectiveness come from tools/oracle/formulas.py (mpmath, route O) and
from the closed forms below; every derivative is mpmath numerical differentiation at 50 digits, and
the derivative of an inverse is the implicit one: dn/de = 1 / f_n and dn/dc = -f_c / f_n. The
temperature profiles solve the two energy balances along the exchanger. Nothing here reads the
Rust derivatives. Row columns: key `p3:function:variant:output`, inputs and gradient, each comma
separated.
"""

import importlib
import pathlib
import sys
from collections.abc import Callable
from functools import partial

import mpmath as mp

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")

DIGITS = 50
Fn = Callable[..., mp.mpf]
FORWARD_POINTS = [("0.5", "0.5"), ("2", "0.3"), ("3", "0.8"), ("1.2", "0.0")]
INVERSE_POINTS = [("0.3", "0.5"), ("0.5", "0.25"), ("0.2", "0.8")]
SERIES_PARALLEL_POINTS = [("0.3", "0.5"), ("0.2", "0.8"), ("0.4", "0.25")]
TEMPERATURE_POINTS = [
    ["100", "20", "2", "3", "4", "0.4"],
    ["100", "20", "3", "2", "4", "0.4"],
    ["90", "30", "1.5", "4", "2.5", "0.7"],
]
RATE_POINTS = [["100", "20", "2", "3", "4"], ["100", "20", "5", "3", "4"]]


def partials(f: Fn, x: list[mp.mpf]) -> list[mp.mpf]:
    """Return all first partial derivatives of f at x."""
    point = tuple(x)
    return [
        mp.diff(f, point, tuple(1 if j == i else 0 for j in range(len(x))))
        for i in range(len(x))
    ]


def row3(key: str, x: list[str], g: list[mp.mpf]) -> list[str]:
    """Return a row: the key, the inputs and the gradient, comma separated."""
    return [key, ",".join(x), ",".join(mp.nstr(v, DIGITS) for v in g)]


def series_parallel(e: mp.mpf, c: mp.mpf, n: int) -> mp.mpf:
    """Return the effectiveness of n units in parallel-series: (1 - (1 - e s)^n) / s."""
    s = 1 + c
    return (1 - (1 - e * s) ** n) / s


def inverse_gradient(fwd: Fn, x: mp.mpf, c: mp.mpf) -> list[mp.mpf]:
    """Return the implicit derivatives of the inverse of fwd(x, c) at the unit value x."""
    fx = mp.diff(fwd, (x, c), (1, 0))
    fc = mp.diff(fwd, (x, c), (0, 1))
    return [1 / fx, -fc / fx]


def flow_rows() -> list[list[str]]:
    """Return the rows of the counterflow, parallel-flow and phase-change effectiveness."""
    out = []
    for name, f in (
        ("counterflow_effectiveness", fm.cf_eff),
        ("parallel_flow_effectiveness", fm.pf_eff),
    ):
        out.extend(
            row3(f"p3:{name}:-:-", [a, b], partials(f, [mp.mpf(a), mp.mpf(b)]))
            for a, b in FORWARD_POINTS
        )
    out.extend(
        row3("p3:phase_change_effectiveness:-:-", [a], [mp.exp(-mp.mpf(a))])
        for a in ("0.2", "1.5", "4")
    )
    return out


def shell_rows() -> list[list[str]]:
    """Return the rows of the shell-and-tube effectiveness and NTU."""
    out = []
    for n in (1, 2, 4):
        fwd = partial(fm.shell_eff, N=n)
        for a, b in FORWARD_POINTS:
            out.append(
                row3(f"p3:shell_tube_effectiveness:{n}:-", [a, b], partials(fwd, [mp.mpf(a), mp.mpf(b)]))
            )
        for a, b in INVERSE_POINTS:
            e, c = mp.mpf(a), mp.mpf(b)
            x = mp.findroot(lambda t, c=c, e=e, fwd=fwd: fwd(t, c) - e, mp.mpf("0.5"))
            out.append(row3(f"p3:shell_tube_ntu:{n}:-", [a, b], inverse_gradient(fwd, x, c)))
    return out


def series_rows() -> list[list[str]]:
    """Return the rows of the series counterflow and series parallel functions."""
    out = []
    for n in (2, 3):
        fwd = partial(fm.combine_shells, N=n)
        for a, b in INVERSE_POINTS:
            e, c = mp.mpf(a), mp.mpf(b)
            key = f"p3:series_counterflow_effectiveness:{n}:-"
            out.append(row3(key, [a, b], partials(fwd, [e, c])))
            e1 = mp.findroot(lambda t, c=c, e=e, fwd=fwd: fwd(t, c) - e, e * mp.mpf("0.8"))
            key = f"p3:series_counterflow_unit_effectiveness:{n}:-"
            out.append(row3(key, [a, b], inverse_gradient(fwd, e1, c)))
        par = partial(series_parallel, n=n)
        for a, b in SERIES_PARALLEL_POINTS:
            e, c = mp.mpf(a), mp.mpf(b)
            key = f"p3:series_parallel_effectiveness:{n}:-"
            out.append(row3(key, [a, b], partials(par, [e, c])))
            e1 = (1 - (1 - e * (1 + c)) ** (mp.mpf(1) / n)) / (1 + c)
            key = f"p3:series_parallel_unit_effectiveness:{n}:-"
            out.append(row3(key, [a, b], inverse_gradient(par, e1, c)))
    return out


def profile_output(*x: mp.mpf, parallel: bool, k: int) -> mp.mpf:
    """Return the hot (k = 0) or cold (k = 1) temperature at z from the energy balances."""
    thi, tci, ch, cc, ua, z = x
    dt = thi - tci
    if parallel:
        b = ua * (1 / ch + 1 / cc)
        w = (1 - mp.exp(-b * z)) / b
        return (thi - ua / ch * dt * w, tci + ua / cc * dt * w)[k]
    cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
    tco = tci + fm.cf_eff(ua / cmin, cmin / cmax) * cmin / cc * dt
    a = ua * (1 / ch - 1 / cc)
    w = (1 - mp.exp(-a * z)) / a
    return (thi - ua / ch * (thi - tco) * w, tco - ua / cc * (thi - tco) * w)[k]


def profile_rows() -> list[list[str]]:
    """Return the rows of the two temperature profiles."""
    out = []
    for parallel, name in (
        (False, "counterflow_temperatures_at"),
        (True, "parallel_flow_temperatures_at"),
    ):
        for p in TEMPERATURE_POINTS:
            for k, label in enumerate(("hot", "cold")):
                f = partial(profile_output, parallel=parallel, k=k)
                out.append(row3(f"p3:{name}:-:{label}", p, partials(f, [mp.mpf(v) for v in p])))
    return out


def rate_output(*x: mp.mpf, tag: str, k: int) -> mp.mpf:
    """Return the duty (k = 0), the hot (1) or the cold (2) outlet temperature."""
    thi, tci, ch, cc, ua = x
    cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
    e = fm.arrangement_eff(tag, ua / cmin, cmin / cmax)
    dt = thi - tci
    return (e * cmin * dt, thi - e * cmin / ch * dt, tci + e * cmin / cc * dt)[k]


def size_counterflow(*x: mp.mpf) -> mp.mpf:
    """Return the UA of a counterflow exchanger from the duty."""
    thi, tci, ch, cc, duty = x
    cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
    e = duty / (cmin * (thi - tci))
    cr = cmin / cmax
    return cmin * mp.log((1 - cr * e) / (1 - e)) / (1 - cr)


def rating_rows() -> list[list[str]]:
    """Return the rows of rate and size_ua."""
    out = []
    for arr, tag in (
        ("counterflow", "counterflow"),
        ("shell2", "shell_tube_2"),
        ("crossflow_unmixed", "crossflow_unmixed"),
    ):
        for p in RATE_POINTS:
            for k, label in enumerate(("duty", "t_hot_out", "t_cold_out")):
                f = partial(rate_output, tag=tag, k=k)
                out.append(row3(f"p3:rate:{arr}:{label}", p, partials(f, [mp.mpf(v) for v in p])))
    for p in (["100", "20", "2", "3", "100"], ["100", "20", "5", "3", "120"]):
        out.append(
            row3("p3:size_ua:counterflow:-", p, partials(size_counterflow, [mp.mpf(v) for v in p]))
        )
    return out


def rows3() -> list[list[str]]:
    """Return all part 3 rows."""
    mp.mp.dps = DIGITS
    return flow_rows() + shell_rows() + series_rows() + profile_rows() + rating_rows()
