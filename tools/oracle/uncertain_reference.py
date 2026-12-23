"""Derivatives of the part 1 functions at 50 digits, for tests/data/uncertain_reference.tsv.

Run `python3 -I tools/oracle/uncertain_reference.py` to write the file. The derivatives come from
the effectiveness formulas of tools/oracle/formulas.py (mpmath, route O), by mpmath numerical
differentiation at 50 digits; the derivative of an inverse (NTU from effectiveness) is the implicit
one: dn/de = 1 / E_n and dn/dcr = -E_cr / E_n. Nothing here reads the Rust derivatives.
Columns: function, x0, x1 (empty for one input), g0, g1 (empty for one input).
"""

import importlib
import pathlib
import sys

import mpmath as mp

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")

DIGITS = 50
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"

FORWARD = {
    "crossflow_cmax_mixed_effectiveness": "crossflow_cmax_mixed",
    "crossflow_cmin_mixed_effectiveness": "crossflow_cmin_mixed",
    "crossflow_both_mixed_effectiveness": "crossflow_both_mixed",
    "crossflow_unmixed_effectiveness": "crossflow_unmixed",
}
INVERSE = {
    "counterflow_ntu": "counterflow",
    "parallel_flow_ntu": "parallel_flow",
    "crossflow_cmax_mixed_ntu": "crossflow_cmax_mixed",
    "crossflow_cmin_mixed_ntu": "crossflow_cmin_mixed",
    "crossflow_both_mixed_ntu": "crossflow_both_mixed",
    "crossflow_unmixed_ntu": "crossflow_unmixed",
}
FORWARD_POINTS = [("0.5", "0.5"), ("1.5", "0.8"), ("3", "0.25"), ("2", "1")]
INVERSE_POINTS = [("0.3", "0.5"), ("0.5", "0.8"), ("0.2", "0.25"), ("0.4", "1")]


def grad(tag: str, n: mp.mpf, c: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Partial derivatives of the forward effectiveness with respect to NTU and Cr."""
    f = fm.EFF[tag]
    return mp.diff(f, (n, c), (1, 0)), mp.diff(f, (n, c), (0, 1))


def both_mixed_ntu(e: mp.mpf, c: mp.mpf) -> mp.mpf:
    """NTU on the rising branch of the both-mixed relation, from a small starting NTU."""
    return mp.findroot(lambda x: fm.EFF["crossflow_both_mixed"](x, c) - e, mp.mpf("0.6"))


def rows() -> list[list[str]]:
    """All rows of the reference file."""
    mp.mp.dps = DIGITS
    out: list[list[str]] = []
    for name, tag in FORWARD.items():
        for a, b in FORWARD_POINTS:
            n, c = mp.mpf(a), mp.mpf(b)
            g = grad(tag, n, c)
            out.append([name, a, b, mp.nstr(g[0], DIGITS), mp.nstr(g[1], DIGITS)])
    for name, tag in INVERSE.items():
        for a, b in INVERSE_POINTS:
            e, c = mp.mpf(a), mp.mpf(b)
            if tag == "crossflow_both_mixed" and e >= mp.mpf("0.6"):
                continue
            # no max_eff entry for the both-mixed peak: solve on the rising branch.
            n = both_mixed_ntu(e, c) if tag == "crossflow_both_mixed" else fm.inverse(tag, e, c)
            en, ec = grad(tag, n, c)
            out.append([name, a, b, mp.nstr(1 / en, DIGITS), mp.nstr(-ec / en, DIGITS)])
    for a in ("0.1", "0.5", "0.9"):
        e = mp.mpf(a)
        # NTU = -ln(1 - e) at Cr = 0; derivative 1 / (1 - e).
        out.append(["phase_change_ntu", a, "", mp.nstr(1 / (1 - e), DIGITS), ""])
    return out


def partials(f, x: list[mp.mpf]) -> list[mp.mpf]:
    """All first partial derivatives of f at x, by mpmath numerical differentiation."""
    out = []
    for i in range(len(x)):
        order = tuple(1 if j == i else 0 for j in range(len(x)))
        out.append(mp.diff(f, tuple(x), order))
    return out


def row3(key: str, x: list[str], g: list[mp.mpf]) -> list[str]:
    """A part 3 row: key `p3:function:variant:output`, inputs and gradient, comma separated."""
    return [key, ",".join(x), ",".join(mp.nstr(v, DIGITS) for v in g)]


def series_parallel(e: mp.mpf, c: mp.mpf, n: int) -> mp.mpf:
    """Effectiveness of n units in parallel-series: (1 - (1 - e s)^n) / s with s = 1 + Cr."""
    s = 1 + c
    return (1 - (1 - e * s) ** n) / s


def implicit(fwd, e: mp.mpf, c: mp.mpf, x0: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Derivatives of the inverse n(e, c) of e = fwd(n, c): 1 / f_n and -f_c / f_n."""
    n = mp.findroot(lambda t: fwd(t, c) - e, x0)
    fn = mp.diff(fwd, (n, c), (1, 0))
    fc = mp.diff(fwd, (n, c), (0, 1))
    return 1 / fn, -fc / fn


def rows3() -> list[list[str]]:
    """The rows of part 3."""
    mp.mp.dps = DIGITS
    out: list[list[str]] = []
    mpf = mp.mpf
    fpts = [("0.5", "0.5"), ("2", "0.3"), ("3", "0.8"), ("1.2", "0.0")]
    ipts = [("0.3", "0.5"), ("0.5", "0.25"), ("0.2", "0.8")]
    for name, f in (("counterflow_effectiveness", fm.cf_eff), ("parallel_flow_effectiveness", fm.pf_eff)):
        for a, b in fpts:
            out.append(row3(f"p3:{name}:-:-", [a, b], partials(lambda n, c: f(n, c), [mpf(a), mpf(b)])))
    for a in ("0.2", "1.5", "4"):
        out.append(row3("p3:phase_change_effectiveness:-:-", [a], [mp.exp(-mpf(a))]))
    for n in (1, 2, 4):
        for a, b in fpts:
            g = partials(lambda x, c: fm.shell_eff(x, c, n), [mpf(a), mpf(b)])
            out.append(row3(f"p3:shell_tube_effectiveness:{n}:-", [a, b], g))
        for a, b in ipts:
            e, c = mpf(a), mpf(b)
            g = implicit(lambda x, cc: fm.shell_eff(x, cc, n), e, c, mpf("0.5"))
            out.append(row3(f"p3:shell_tube_ntu:{n}:-", [a, b], list(g)))
    for n in (2, 3):
        for a, b in ipts:
            e, c = mpf(a), mpf(b)
            out.append(row3(f"p3:series_counterflow_effectiveness:{n}:-", [a, b],
                            partials(lambda x, cc: fm.combine_shells(x, cc, n), [e, c])))
            # inverse: e1 with combine_shells(e1, c, n) = e, implicit derivative
            e1 = mp.findroot(lambda t: fm.combine_shells(t, c, n) - e, e * mpf("0.8"))
            fe = mp.diff(lambda t, cc: fm.combine_shells(t, cc, n), (e1, c), (1, 0))
            fc = mp.diff(lambda t, cc: fm.combine_shells(t, cc, n), (e1, c), (0, 1))
            out.append(row3(f"p3:series_counterflow_unit_effectiveness:{n}:-", [a, b], [1 / fe, -fc / fe]))
    for n in (2, 3):
        for a, b in (("0.3", "0.5"), ("0.2", "0.8"), ("0.4", "0.25")):
            e, c = mpf(a), mpf(b)
            out.append(row3(f"p3:series_parallel_effectiveness:{n}:-", [a, b],
                            partials(lambda x, cc: series_parallel(x, cc, n), [e, c])))
            s = 1 + c
            e1 = (1 - (1 - e * s) ** (mpf(1) / n)) / s
            fe = mp.diff(lambda t, cc: series_parallel(t, cc, n), (e1, c), (1, 0))
            fc = mp.diff(lambda t, cc: series_parallel(t, cc, n), (e1, c), (0, 1))
            out.append(row3(f"p3:series_parallel_unit_effectiveness:{n}:-", [a, b], [1 / fe, -fc / fe]))

    def hot_cold(parallel: bool, x: list[mp.mpf]) -> list[mp.mpf]:
        """Hot and cold temperature at z, from the two energy balances along the exchanger."""
        thi, tci, ch, cc, ua, z = x
        cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
        cr = cmin / cmax
        dt = thi - tci
        if parallel:
            b = ua * (1 / ch + 1 / cc)
            k = (1 - mp.exp(-b * z)) / b
            return [thi - ua / ch * dt * k, tci + ua / cc * dt * k]
        e = fm.cf_eff(ua / cmin, cr)
        tco = tci + e * cmin / cc * dt
        a = ua * (1 / ch - 1 / cc)
        k = (1 - mp.exp(-a * z)) / a
        return [thi - ua / ch * (thi - tco) * k, tco - ua / cc * (thi - tco) * k]

    pts = [["100", "20", "2", "3", "4", "0.4"], ["100", "20", "3", "2", "4", "0.4"], ["90", "30", "1.5", "4", "2.5", "0.7"]]
    for parallel, name in ((False, "counterflow_temperatures_at"), (True, "parallel_flow_temperatures_at")):
        for p in pts:
            x = [mpf(v) for v in p]
            for k, label in enumerate(("hot", "cold")):
                out.append(row3(f"p3:{name}:-:{label}", p,
                                partials(lambda *t: hot_cold(parallel, list(t))[k], x)))

    def rate_out(arr: str, x: list[mp.mpf]) -> list[mp.mpf]:
        """Duty and the two outlet temperatures."""
        thi, tci, ch, cc, ua = x
        cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
        e = fm.arrangement_eff(arr, ua / cmin, cmin / cmax)
        dt = thi - tci
        return [e * cmin * dt, thi - e * cmin / ch * dt, tci + e * cmin / cc * dt]

    for arr, tag in (("counterflow", "counterflow"), ("shell2", "shell_tube_2"), ("crossflow_unmixed", "crossflow_unmixed")):
        for p in (["100", "20", "2", "3", "4"], ["100", "20", "5", "3", "4"]):
            x = [mpf(v) for v in p]
            for k, label in enumerate(("duty", "t_hot_out", "t_cold_out")):
                out.append(row3(f"p3:rate:{arr}:{label}", p, partials(lambda *t: rate_out(tag, list(t))[k], x)))

    def size(x: list[mp.mpf]) -> mp.mpf:
        """UA of a counterflow exchanger from the duty."""
        thi, tci, ch, cc, duty = x
        cmin, cmax = (ch, cc) if ch <= cc else (cc, ch)
        e = duty / (cmin * (thi - tci))
        cr = cmin / cmax
        return cmin * mp.log((1 - cr * e) / (1 - e)) / (1 - cr)

    for p in (["100", "20", "2", "3", "100"], ["100", "20", "5", "3", "120"]):
        x = [mpf(v) for v in p]
        out.append(row3("p3:size_ua:counterflow:-", p, partials(lambda *t: size(list(t)), x)))
    return out


def main() -> None:
    """Write the reference file."""
    lines = ["\t".join(r) for r in rows() + rows3()]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
