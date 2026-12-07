"""Generate SVERIF oracle samples; upstream comparison is not implemented."""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import math
import sys
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

fm = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")
# mpmath loads at run time, so its mpf class is not a static type here.
Mpf = Any

TAGS = {
    "counterflow_effectiveness": "counterflow",
    "parallel_flow_effectiveness": "parallel_flow",
    "crossflow_unmixed_effectiveness": "crossflow_unmixed",
    "crossflow_cmax_mixed_effectiveness": "crossflow_cmax_mixed",
    "crossflow_cmin_mixed_effectiveness": "crossflow_cmin_mixed",
    "crossflow_both_mixed_effectiveness": "crossflow_both_mixed",
}
INVERSE_TAGS = {
    "counterflow_ntu": "counterflow",
    "parallel_flow_ntu": "parallel_flow",
    "crossflow_unmixed_ntu": "crossflow_unmixed",
    "crossflow_cmax_mixed_ntu": "crossflow_cmax_mixed",
    "crossflow_cmin_mixed_ntu": "crossflow_cmin_mixed",
}
ARRANGEMENTS = (
    "counterflow",
    "parallel_flow",
    "shell_tube_2",
    "crossflow_unmixed",
    "crossflow_cmax_mixed",
    "crossflow_cmin_mixed",
    "crossflow_both_mixed",
)
SHELLS = (1, 2, 3, 5, 8)
GOLDEN = (math.sqrt(5.0) - 1.0) / 2.0

Point = tuple[str, str, tuple[float, ...]]
Oracle = Callable[[str, tuple[float, ...]], object]


def f32(x: float) -> float:
    """Round one value to binary32 (overflow gives an infinity)."""
    with fm.np.errstate(over="ignore"):
        return float(fm.np.float32(x))


def weyl(seed: int, count: int) -> Iterator[float]:
    """Return a deterministic low-discrepancy sequence in [0, 1)."""
    for k in range(count):
        yield ((seed + k + 1) * GOLDEN) % 1.0


def log_uniform(u: float, lo: float, hi: float) -> float:
    """Map u in [0, 1) to a log-uniform value in [lo, hi]."""
    return float(lo * (hi / lo) ** u)


def key(fn: str, variant: str, args: tuple[float, ...], *, single: bool) -> tuple[object, ...]:
    """Round a row's inputs to the indicated binary float type."""
    return (fn, variant, *(f32(a) if single else a for a in args))


def fixture_rows() -> set[tuple[object, ...]]:
    """Every input of values.tsv and values_f32.tsv in both roundings."""
    seen: set[tuple[object, ...]] = set()
    for name in ("values.tsv", "values_f32.tsv"):
        lines = [
            x
            for x in (ROOT / "tests" / "fixtures" / name).read_text().splitlines()
            if not x.startswith("#")
        ]
        head = lines[0].split("\t")
        cols = [head.index(c) for c in ("a1", "a2", "a3", "a4", "a5") if c in head]
        for line in lines[1:]:
            f = line.split("\t")
            args = tuple(float(f[c]) for c in cols if f[c] != "-")
            for single in (False, True):
                with fm.np.errstate(over="ignore"):
                    seen.add(key(f[0], f[1], args, single=single))
    return seen


def cr_values(seed: int, count: int) -> list[float]:
    """Return Cr values in [0, 1], including 0 and a value within 1e-9 of 1."""
    out = [0.0, 1.0 - 5e-10]
    out.extend(round(u, 6) for u in weyl(seed + 7, count - 2))
    return out


def forward_points() -> list[Point]:
    """Return 20 points per two-argument effectiveness, NTU log-uniform in 1e-9 to 1e4."""
    out: list[Point] = []
    for i, fn in enumerate(TAGS):
        crs = cr_values(i, 20)
        ns = [log_uniform(u, 1e-9, 1e4) for u in weyl(100 + i, 20)]
        out.extend((fn, "-", (n, c)) for n, c in zip(ns, crs, strict=True))
    out.extend(("crossflow_both_mixed_effectiveness", "-", (0.125 * u, 0.5)) for u in weyl(300, 4))
    out.extend(
        ("phase_change_effectiveness", "-", (n,))
        for n in (log_uniform(u, 1e-9, 1e4) for u in weyl(200, 20))
    )
    for u, v in zip(weyl(400, 20), weyl(401, 20), strict=True):
        out.append(("crossflow_unmixed_effectiveness_approx", "-", (50.0 * u, round(v, 6))))
    # D2.4: crossflow unmixed NTU up to the range end 1e6.
    big = [1e6, *(log_uniform(u, 1e4, 1e6) for u in weyl(450, 4))]
    out.extend(
        ("crossflow_unmixed_effectiveness", "-", (n, round(v, 6)))
        for n, v in zip(big, weyl(451, 5), strict=True)
    )
    out.extend(
        ("crossflow_unmixed_effectiveness_approx", "grid", (2.5 * i, round(j / 9, 6)))
        for i in range(1, 21)
        for j in range(10)
    )
    return out


def inverse_points() -> list[Point]:
    """Return NTU-function points: effectiveness from a moderate NTU, rounded to binary32."""
    out: list[Point] = []
    for i, (fn, tag) in enumerate(INVERSE_TAGS.items()):
        crs = cr_values(20 + i, 20)
        ns = [log_uniform(u, 1e-3, 5.0) for u in weyl(500 + i, 20)]
        for n, c in zip(ns, crs, strict=True):
            e = f32(float(fm.arrangement_eff(tag, mp.mpf(n), mp.mpf(c))))
            out.append((fn, "-", (e, c)))
    out.extend(
        ("phase_change_ntu", "-", (f32(-math.expm1(-n)),))
        for n in (log_uniform(u, 1e-3, 5.0) for u in weyl(600, 20))
    )
    for i, c in enumerate(round(u, 6) for u in weyl(700, 10)):
        out.extend(("crossflow_both_mixed_peak", str(j), (c,)) for j in (0, 1))
        n = 0.3 + 0.1 * i
        e = f32(float(fm.both_mixed_eff(mp.mpf(n), mp.mpf(c))))
        out.append(("crossflow_both_mixed_ntu", "-", (e, c)))
    return out


def shell_points() -> list[Point]:
    """Return shell-and-tube, series and correction points with N in 1, 2, 3, 5, 8."""
    out: list[Point] = []
    for i, big_n in enumerate(SHELLS):
        crs = cr_values(30 + i, 4)
        ns = [log_uniform(u, 1e-3, 20.0) for u in weyl(800 + i, 4)]
        for n, c in zip(ns, crs, strict=True):
            out.append(("shell_tube_effectiveness", str(big_n), (n, c)))
            e = f32(float(fm.shell_eff(mp.mpf(min(n, 5.0)), mp.mpf(c), big_n)))
            out.append(("shell_tube_ntu", str(big_n), (e, c)))
    for i, big_n in enumerate((1, 2, 3)):
        out.extend(
            ("shell_tube_max_p", str(big_n), (r,))
            for r in (round(4.0 * u, 6) for u in weyl(900 + i, 4))
        )
    rs = [1.0 + 5e-10, 2.5, 0.37, 1.6, 0.81]
    for i, big_n in enumerate(SHELLS[:4]):
        for r, u in zip(rs, weyl(1000 + i, 5), strict=True):
            p = round((0.2 + 0.7 * u) * float(fm.max_p(mp.mpf(r), big_n)), 6)
            out.append(("shell_tube_correction_factor", str(big_n), (p, r)))
    series = (
        "series_counterflow_effectiveness",
        "series_counterflow_unit_effectiveness",
        "series_parallel_effectiveness",
        "series_parallel_unit_effectiveness",
    )
    for i, fn in enumerate(series):
        for k, (u, v) in enumerate(zip(weyl(1100 + i, 10), weyl(1200 + i, 10), strict=True)):
            c = round(v, 6)
            top = 1.0 / (1.0 + c) if "parallel" in fn else 1.0
            out.append((fn, str(2 + k % 4), (round(0.05 + 0.9 * u * top, 6), c)))
    return out


def lmtd_points() -> list[Point]:
    """Return LMTD points, including ratios at most 2 and within 1e-9 of 1."""
    out: list[Point] = []
    for i, u in enumerate(weyl(1300, 20)):
        b = log_uniform(u, 1e-3, 1e3)
        ratio = (1.0 + 1e-10 * (i + 1)) if i < 3 else (1.0 + 2.0 * u if i < 10 else 1.0 + 50 * u)
        out.append(("log_mean_temperature_difference", "-", (b * ratio, b)))
    for fn in ("counterflow_lmtd", "parallel_flow_lmtd"):
        for i, (u, v) in enumerate(zip(weyl(1400, 20), weyl(1401, 20), strict=True)):
            thi = round(200.0 + 100.0 * u, 4)
            tci = round(10.0 + 50.0 * v, 4)
            span = thi - tci
            tho = round(thi - span * (0.1 + 0.3 * v), 4)
            tco = round(tci + span * (0.05 + 0.2 * u) + (1e-7 if i == 0 else 0.0), 4)
            out.append((fn, "-", (thi, tho, tci, tco)))
    return out


def rating_points() -> list[Point]:
    """Return rating, sizing, P and R, and mean-difference points per arrangement."""
    out: list[Point] = []
    for i, tag in enumerate(ARRANGEMENTS):
        for u, v in zip(weyl(1500 + i, 5), weyl(1600 + i, 5), strict=True):
            thi, tci = round(150.0 + 100.0 * u, 3), round(10.0 + 40.0 * v, 3)
            ch, cc = round(1.0 + 4.0 * v, 3), round(1.0 + 4.0 * u, 3)
            ua = round(0.2 + 3.0 * u * min(ch, cc), 3)
            out.extend(
                ("rate", f"{tag}/{f}", (thi, tci, ch, cc, ua))
                for f in ("duty", "t_hot_out", "t_cold_out")
            )
            r = fm.rate(tag, *(mp.mpf(x) for x in (thi, tci, ch, cc, ua)))
            duty = round(float(r["duty"]), 3)
            out.append(("size_ua", tag, (thi, tci, ch, cc, duty)))
            if tag == "crossflow_both_mixed":
                continue
            tho = round(float(r["t_hot_out"]), 3)
            tco = round(float(r["t_cold_out"]), 3)
            out.append(("mean_temperature_difference", tag, (thi, tho, tci, tco)))
            out.append(("ua_from_temperatures", tag, (thi, tho, tci, tco, duty)))
            out.extend(("p_and_r", str(j), (tci, tco, thi, tho)) for j in (0, 1))
    for i, tag in enumerate(ARRANGEMENTS):
        for k, u in enumerate(weyl(1700 + i, 10)):
            r = (0.1 + 0.85 * u) if k % 2 == 0 else (1.2 + 2.0 * u)
            cr = r if r <= 1 else 1.0 / r
            v = float(fm.arrangement_eff(tag, mp.mpf(0.2 + 1.5 * u), mp.mpf(cr)))
            p = v if r <= 1 else v / r
            out.append(("correction_factor", tag, (round(p, 6), round(r, 6))))
    return out


PROFILES = ("counterflow_temperatures_at", "parallel_flow_temperatures_at")
PROFILE_Z = ("0.1", "0.5", "0.9")
BAD_ARRANGEMENT = "InvalidInput:arrangement"


def profile_points() -> list[Point]:
    """Return 5 cases per profile function at z = 0.1, 0.5, 0.9; variant is z/field."""
    out: list[Point] = []
    for i, fn in enumerate(PROFILES):
        for k, (u, v) in enumerate(zip(weyl(1800 + i, 5), weyl(1900 + i, 5), strict=True)):
            thi, tci = round(120.0 + 150.0 * u, 3), round(5.0 + 60.0 * v, 3)
            ch = round(0.5 + 4.0 * v, 3)
            cc = ch if k == 0 else round(0.5 + 4.0 * u, 3)
            ua = round(0.1 + 6.0 * u * v + 0.2 * k, 3)
            out.extend((fn, f"{z}/{j}", (thi, tci, ch, cc, ua)) for z in PROFILE_Z for j in (0, 1))
    return out


def points() -> list[Point]:
    """Return every fresh input."""
    return [
        *forward_points(),
        *inverse_points(),
        *shell_points(),
        *lmtd_points(),
        *rating_points(),
        *profile_points(),
    ]


def profile_s(fn: str, variant: str, x: tuple[Mpf, ...]) -> Mpf:
    """Route S: integrate the stream ODE with mpmath.quad (no closed form of the crate).

    The difference d = Th - Tc obeys d' = -s d along z with s = UA (1/Ch + 1/Cc) for
    parallel flow and s = UA (1/Ch - 1/Cc) for counterflow (the cold stream enters at z = 1),
    so d(z) = d0 exp(-s z) and Th(z) = Th,in - (UA/Ch) d0 quad(exp(-s t), 0, z).
    Counterflow finds d0 from Tc(1) = Tc,in.
    """
    thi, tci, ch, cc, ua = x
    z_text, field = variant.split("/")
    z = mp.mpf(z_text)
    parallel = fn == "parallel_flow_temperatures_at"
    s = ua * (1 / ch + 1 / cc) if parallel else ua * (1 / ch - 1 / cc)
    area = mp.quad(lambda t: mp.exp(-s * t), [0, z])
    if parallel:
        d0 = thi - tci
    else:
        d0 = (thi - tci) / (1 + ua / cc * mp.quad(lambda t: mp.exp(-s * t), [0, 1]))
    th = thi - ua / ch * d0 * area
    return th if field == "0" else th - d0 * mp.exp(-s * z)


def single_variant(fn: str, variant: str) -> str:
    """Return the variant with z rounded to binary32 for a profile row."""
    if fn not in PROFILES:
        return variant
    z, field = variant.split("/")
    return f"{f32(float(z))!r}/{field}"


def both_peak(c: Mpf) -> tuple[Mpf, Mpf]:
    """Maximize the both-mixed effectiveness over NTU by golden-section search."""
    lo, hi = mp.mpf(0), mp.mpf(60)
    g = (mp.sqrt(5) - 1) / 2
    for _ in range(260):
        a, b = hi - g * (hi - lo), lo + g * (hi - lo)
        if fm.both_mixed_eff(a, c) < fm.both_mixed_eff(b, c):
            lo = a
        else:
            hi = b
    n = (lo + hi) / 2
    return n, fm.both_mixed_eff(n, c)


def shell_tag(variant: str) -> str:
    """Return the arrangement tag of a shell variant."""
    return f"shell_tube_{variant}"


def cf_ratio(tag: str, p: Mpf, r: Mpf) -> Mpf:
    """Return NTU_counterflow / NTU_arrangement with the R > 1 swap."""
    v, c = (p, r) if r <= 1 else (p * r, 1 / r)
    return fm.inverse("counterflow", v, c) / fm.inverse(tag, v, c)


def series_value(fn: str, e: Mpf, c: Mpf, n: int) -> Mpf:
    """Return the series-unit forms of spec/series_units.yaml."""
    if fn == "series_counterflow_effectiveness":
        q = (1 - e * c) / (1 - e)
        return (q**n - 1) / (q**n - c)
    if fn == "series_parallel_effectiveness":
        return (1 - (1 - e * (1 + c)) ** n) / (1 + c)
    if fn == "series_counterflow_unit_effectiveness":
        q = ((1 - e * c) / (1 - e)) ** (mp.mpf(1) / n)
        return (q - 1) / (q - c)
    return (1 - (1 - e * (1 + c)) ** (mp.mpf(1) / n)) / (1 + c)


def mean_td(tag: str, x: tuple[Mpf, ...]) -> Mpf:
    """Return the correction factor times the counterflow LMTD."""
    thi, tho, tci, tco = x
    p = (tco - tci) / (thi - tci)
    r = (thi - tho) / (tco - tci)
    return cf_ratio(tag, p, r) * fm.cf_lmtd(thi, tho, tci, tco)


def size_ua(variant: str, x: tuple[Mpf, ...]) -> Mpf | str:
    """Route O value of size_ua (both-mixed: the spec error)."""
    if variant == "crossflow_both_mixed":
        return BAD_ARRANGEMENT
    thi, tci, ch, cc, duty = x
    cmin, cmax = min(ch, cc), max(ch, cc)
    return fm.inverse(variant, duty / (cmin * (thi - tci)), cmin / cmax) * cmin


def p_and_r(variant: str, x: tuple[Mpf, ...]) -> Mpf:
    """Route O value of p_and_r."""
    t_in, t_out, o_in, o_out = x
    return ((t_out - t_in) / (o_in - t_in), (o_in - o_out) / (t_out - t_in))[int(variant)]


def rate(variant: str, x: tuple[Mpf, ...]) -> Mpf:
    """Route O value of rate."""
    tag, field = variant.split("/")
    return fm.rate(tag, *x)[field]


def both_mixed_ntu(x: tuple[Mpf, ...]) -> Mpf:
    """Route O value of crossflow_both_mixed_ntu."""
    peak = both_peak(x[1])[0]
    return fm.invert_rising(lambda n: fm.both_mixed_eff(n, x[1]), x[0], peak)


ROUTES = {
    "crossflow_unmixed_effectiveness_approx": lambda _v, x: fm.cu_eff(*x),
    "phase_change_effectiveness": lambda _v, x: fm.pc_eff(x[0]),
    "phase_change_ntu": lambda _v, x: -mp.log1p(-x[0]),
    "crossflow_both_mixed_peak": lambda v, x: both_peak(x[0])[int(v)],
    "crossflow_both_mixed_ntu": lambda _v, x: both_mixed_ntu(x),
    "shell_tube_effectiveness": lambda v, x: fm.shell_eff(x[0], x[1], int(v)),
    "shell_tube_ntu": lambda v, x: fm.inverse(shell_tag(v), *x),
    "shell_tube_max_p": lambda v, x: fm.max_p(x[0], int(v)),
    "shell_tube_correction_factor": lambda v, x: fm.f_factor(x[0], x[1], int(v)),
    "log_mean_temperature_difference": lambda _v, x: fm.lmtd(*x),
    "counterflow_lmtd": lambda _v, x: fm.cf_lmtd(*x),
    "parallel_flow_lmtd": lambda _v, x: fm.pf_lmtd(*x),
    "rate": rate,
    "size_ua": size_ua,
    "p_and_r": p_and_r,
    "mean_temperature_difference": mean_td,
    "ua_from_temperatures": lambda v, x: x[4] / mean_td(v, x[:4]),
    "correction_factor": lambda v, x: (BAD_ARRANGEMENT if v == "crossflow_both_mixed"
                                       else cf_ratio(v, *x)),
    "counterflow_temperatures_at": lambda v, x: profile_s("counterflow_temperatures_at", v, x),
    "parallel_flow_temperatures_at": lambda v, x: profile_s("parallel_flow_temperatures_at", v, x),
}


def oracle(fn: str, variant: str, args: tuple[float, ...]) -> object:
    """Route O value of one point."""
    x = tuple(mp.mpf(a) for a in args)
    if fn in TAGS:
        return fm.arrangement_eff(TAGS[fn], *x)
    if fn in INVERSE_TAGS:
        return fm.inverse(INVERSE_TAGS[fn], *x)
    if fn in ROUTES:
        return ROUTES[fn](variant, x)
    if fn.startswith("series_"):
        return series_value(fn, x[0], x[1], int(variant))
    raise KeyError(fn)


def route_x(fn: str, variant: str, x: tuple[float, ...]) -> float | None:
    """Route X (numpy float64 textbook forms, scipy gammainc and brentq), or None."""
    if fn in TAGS:
        return fm.np_eff(TAGS[fn], *x)
    if fn == "phase_change_effectiveness":
        return fm.np_eff("phase_change", x[0], 0.0)
    if fn == "shell_tube_effectiveness":
        return fm.np_eff(shell_tag(variant), *x)
    if fn == "crossflow_unmixed_ntu":
        return fm.np_inverse("crossflow_unmixed", *x)
    return None


def route_s(fn: str, variant: str, x: tuple[Mpf, ...]) -> Mpf | None:
    """Route S of the shell rows: the 1-2 shell matrix exponential, N shells as one system."""
    if fn == "shell_tube_effectiveness":
        return fm.arrangement_eff_s(shell_tag(variant), *x)
    if fn == "shell_tube_ntu":
        v, c = x
        start = fm.inverse_s(shell_tag(variant), v, c)
        return fm.newton_from(lambda n: fm.shell_eff_s(n, c, int(variant)), v, start, steps=40)
    return None


def digits_120(fn: str, x: tuple[Mpf, ...]) -> Mpf | None:
    """Evaluate the textbook both-mixed form and (a - b) / ln(a / b) at 120 digits."""
    if fn == "crossflow_both_mixed_effectiveness":
        return fm.both_mixed_eff_s(*x)
    pairs = {
        "log_mean_temperature_difference": lambda: (x[0], x[1]),
        "counterflow_lmtd": lambda: (x[0] - x[3], x[1] - x[2]),
        "parallel_flow_lmtd": lambda: (x[0] - x[2], x[1] - x[3]),
    }
    if fn not in pairs:
        return None
    with mp.workdps(120):
        a, b = pairs[fn]()
        r = a if a == b else (a - b) / mp.log(a / b)
    return +r


def text(v: object) -> str:
    """Write an optional value: 17 significant digits, or `-`."""
    if v is None:
        return "-"
    if isinstance(v, float | fm.np.floating):
        return repr(float(v))
    return mp.nstr(v, 17)


def main() -> None:
    """Write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    args = ap.parse_args()
    seen = fixture_rows()
    today = dt.datetime.now(dt.UTC).date().isoformat()
    upstream = "given" if args.upstream_src else "none"
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py {today} "
            f"mpmath {mp.__version__} numpy {fm.np.__version__} scipy {fm.scipy.__version__} "
            f"upstream {upstream}"
        ),
        (
            "function\tvariant\ta1\ta2\ta3\ta4\ta5\toracle\toracle_f32\tupstream"
            "\troute_x\troute_s\toracle_120"
        ),
    ]
    for fn, variant, x in points():
        if any(key(fn, variant, x, single=single) in seen for single in (False, True)):
            continue
        x32 = tuple(f32(a) for a in x)
        o, o32 = (v if isinstance(v, str) else mp.nstr(v, 17)
                  for v in (oracle(fn, variant, x),
                            oracle(fn, single_variant(fn, variant), x32)))
        cells = [repr(a) for a in x] + ["-"] * (5 - len(x))
        xm = tuple(mp.mpf(a) for a in x)
        extra = [
            text(route_x(fn, variant, x)),
            text(route_s(fn, variant, xm)),
            text(digits_120(fn, xm)),
        ]
        lines.append("\t".join([fn, variant, *cells, o, o32, "-", *extra]))
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
