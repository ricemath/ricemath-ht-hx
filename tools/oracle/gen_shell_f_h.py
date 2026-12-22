"""Generate reference rows for the TEMA F shell (two tube passes, longitudinal baffle).

The rows come from the differential energy balances of the two shell passes, solved with the
matrix exponential of the linear balance system (mpmath). No crate code and no closed form
of the crate is used. Convention: shell fluid is side 1; ntu1 = UA / Cs, r = Cs / Ct;
p = (shell inlet - shell outlet) / (shell inlet - tube inlet).
"""

from __future__ import annotations

import mpmath as mp
from mpmath.ctx_mp_python import _mpf as MPFloat

from gen_shell_j_x import counter_ntu, segment, write_reference

GRID_NTU = [0, 1e-8, 1e-4, 0.01, 0.1, 0.5, 1, 2, 5, 10]
GRID_R = [0, 1e-6, 0.25, 0.5, 1, 1.5, 2, 3, 10]


def f_shell_p(ntu: MPFloat, r: MPFloat) -> MPFloat:
    """P of the F shell: shell pass A then B; the tube fluid meets B first, then A."""
    n_s, n_t = ntu / 2, ntu * r / 2

    def tube_out(u: MPFloat) -> MPFloat:
        s_a, _ = segment("counter", n_s, n_t, mp.mpf(1), u)
        _, t_b = segment("counter", n_s, n_t, s_a, mp.mpf(0))
        return t_b

    f0, f1 = tube_out(mp.mpf(0)), tube_out(mp.mpf(1))
    u = f0 / (1 - (f1 - f0))
    s_a, _ = segment("counter", n_s, n_t, mp.mpf(1), u)
    s_b, _ = segment("counter", n_s, n_t, s_a, mp.mpf(0))
    return 1 - s_b


def rows() -> list[str]:
    """Return the data rows."""
    out = []
    with mp.workdps(40):
        for ntu in GRID_NTU:
            for r in GRID_R:
                x, rr = mp.mpf(ntu), mp.mpf(r)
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


if __name__ == "__main__":
    write_reference("shell_f_h", rows())
