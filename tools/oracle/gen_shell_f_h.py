"""Generate reference rows for the TEMA F shell (two tube passes, longitudinal baffle).

The rows come from the differential energy balances of the two shell passes, solved with the
matrix exponential of the linear balance system (mpmath). No crate code and no closed form
of the crate is used. Convention: shell fluid is side 1; ntu1 = UA / Cs, r = Cs / Ct;
p = (shell inlet - shell outlet) / (shell inlet - tube inlet).
"""

from __future__ import annotations

import argparse
import datetime as dt
import pathlib
import platform

import mpmath as mp

GRID_NTU = [0, 1e-8, 1e-4, 0.01, 0.1, 0.5, 1, 2, 5, 10]
GRID_R = [0, 1e-6, 0.25, 0.5, 1, 1.5, 2, 3, 10]


def segment(
    kind: str, n_s: mp.mpf, n_t: mp.mpf, s_in: mp.mpf, t_in: mp.mpf
) -> tuple[mp.mpf, mp.mpf]:
    """Solve one segment of unit length along the tube; return (shell out, tube out).

    Balances along x (the tube flows toward +x): dt/dx = n_t (s - t); the shell stream flows
    toward -x in counterflow (ds/dx = n_s (s - t)) or toward +x in parallel flow
    (ds/dx = -n_s (s - t)). Counterflow is a boundary value problem: s(1) = s_in, t(0) = t_in.
    """
    sign = 1 if kind == "counter" else -1
    m = mp.expm(mp.matrix([[sign * n_s, -sign * n_s], [n_t, -n_t]]))
    if kind == "counter":
        s0 = (s_in - m[0, 1] * t_in) / m[0, 0]
        return s0, m[1, 0] * s0 + m[1, 1] * t_in
    return m[0, 0] * s_in + m[0, 1] * t_in, m[1, 0] * s_in + m[1, 1] * t_in


def f_shell_p(ntu: mp.mpf, r: mp.mpf) -> mp.mpf:
    """P of the F shell: shell pass A then B; the tube fluid meets B first, then A."""
    n_s, n_t = ntu / 2, ntu * r / 2

    def tube_out(u: mp.mpf) -> mp.mpf:
        s_a, _ = segment("counter", n_s, n_t, mp.mpf(1), u)
        _, t_b = segment("counter", n_s, n_t, s_a, mp.mpf(0))
        return t_b

    f0, f1 = tube_out(mp.mpf(0)), tube_out(mp.mpf(1))
    u = f0 / (1 - (f1 - f0))
    s_a, _ = segment("counter", n_s, n_t, mp.mpf(1), u)
    s_b, _ = segment("counter", n_s, n_t, s_a, mp.mpf(0))
    return 1 - s_b


def counter_ntu(p: mp.mpf, r: mp.mpf) -> mp.mpf:
    """NTU1 of pure counterflow for p and r (textbook form, reference only)."""
    if r == 1:
        return p / (1 - p)
    return mp.log((1 - r * p) / (1 - p)) / (1 - r)


def rows() -> list[str]:
    """Return the data rows."""
    out = []
    with mp.workdps(40):
        for ntu in GRID_NTU:
            for r in GRID_R:
                x, rr = mp.mpf(float(ntu)), mp.mpf(float(r))
                p = f_shell_p(x, rr)
                out.append(f"shell_f_p\t{ntu!r}\t{r!r}\t{mp.nstr(p, 30)}\t64")
                pmax = min(mp.mpf(1), 1 / rr) if rr > 0 else mp.mpf(1)
                if 0 < ntu <= 5 and p < pmax * mp.mpf("0.999"):
                    pf = float(p)
                    pf_mp = mp.mpf(pf)
                    # inverse rows: the argument is the rounded p; the value is the grid NTU1
                    # that made it (the ODE solution), and F = counterflow NTU1 / NTU1
                    out.append(f"shell_f_ntu1\t{pf!r}\t{r!r}\t{mp.nstr(x, 30)}\t1000000")
                    f_val = counter_ntu(pf_mp, rr) / x
                    row = f"shell_f_correction_factor\t{pf!r}\t{r!r}\t{mp.nstr(f_val, 30)}\t1000000"
                    out.append(row)
    return out


def main() -> None:
    """Write tests/data/shell_f_h.tsv."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(tz=dt.UTC).date().isoformat())
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[2]
    header = (
        f"# gen_shell_f_h.py 1.0; {args.date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; 40 dps; ODE balances by matrix exponential; bound k eps |o|"
    )
    text = "\n".join([header, "function\ta1\ta2\to\tk", *rows()]) + "\n"
    (root / "tests/data/shell_f_h.tsv").write_text(text)


if __name__ == "__main__":
    main()
