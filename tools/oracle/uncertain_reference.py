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
p3 = importlib.import_module("uncertain_reference_p3")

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


def main() -> None:
    """Write the reference file."""
    lines = ["\t".join(r) for r in rows() + p3.rows3()]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
