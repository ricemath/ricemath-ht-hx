"""Generate reference rows for the TEMA J shell with two tube passes.

Reference route: the coupled differential energy balances of the two shell halves and the two tube
passes, solved with the matrix exponential in mpmath (shooting from the shell inlet at the middle
and the tube inlet), and checked here against a scipy float64 boundary value solution
(scipy.integrate.solve_bvp). No crate code and no closed form of the crate is used. Convention:
shell fluid is side 1; ntu1 = UA / Cs, r = Cs / Ct; p = (shell inlet - shell outlet) / (shell
inlet - tube inlet). Tube pass 1 flows toward +x, pass 2 toward -x; each pass has area UA/2; each
shell half has flow Cs/2 and meets both passes.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

import mpmath as mp
import numpy as np
from scipy.integrate import solve_bvp

GRID_NTU = [0, 1e-4, 0.01, 0.1, 0.5, 1, 2, 3, 5, 10, 20]
GRID_R = [0, 1e-6, 0.25, 0.5, 1, 1.5, 2, 3, 10]


def p_mp(ntu: mp.mpf, r: mp.mpf) -> mp.mpf:
    """P by matrix exponentials; unknown tube temperatures at the middle (x = 1/2)."""
    a = ntu * r / 2
    h = mp.mpf(1) / 2
    m_a = mp.matrix([[-a, 0, a], [0, a, -a], [-ntu, -ntu, 2 * ntu]])
    m_b = mp.matrix([[-a, 0, a], [0, a, -a], [ntu, ntu, -2 * ntu]])
    back = mp.expm(-m_a * h)
    fwd = mp.expm(m_b * h)
    mat = mp.matrix(
        [[back[0, 0], back[0, 1]], [fwd[1, 0] - fwd[0, 0], fwd[1, 1] - fwd[0, 1]]]
    )
    rhs = mp.matrix([-back[0, 2], fwd[0, 2] - fwd[1, 2]])
    t1, t2 = mp.lu_solve(mat, rhs)
    s_a = back[2, 0] * t1 + back[2, 1] * t2 + back[2, 2]
    s_b = fwd[2, 0] * t1 + fwd[2, 1] * t2 + fwd[2, 2]
    return 1 - (s_a + s_b) / 2


def p_scipy(ntu: float, r: float) -> float:
    """P by solve_bvp over x in [0, 1] with the shell stream of each half (float64 route X)."""
    a = ntu * r / 2

    # Two domains: x in [0, 1/2] (A) and [1/2, 1] (B), mapped to u in [0, 1] with 6 unknowns.
    def f(_u: np.ndarray, y: np.ndarray) -> np.ndarray:
        t1a, t2a, sa, t1b, t2b, sb = y
        da = 2 * sa - t1a - t2a
        db = 2 * sb - t1b - t2b
        h = 0.5
        return h * np.vstack(
            [
                a * (sa - t1a),
                -a * (sa - t2a),
                ntu * da,
                a * (sb - t1b),
                -a * (sb - t2b),
                -ntu * db,
            ]
        )

    def bc(ya: np.ndarray, yb: np.ndarray) -> np.ndarray:
        # ya = state at x = 0 (A) and x = 1/2 (B); yb = state at x = 1/2 (A) and x = 1 (B)
        return np.array(
            [
                ya[0],  # t1(0) = 0
                yb[2] - 1.0,  # shell A inlet at the middle
                ya[5] - 1.0,  # shell B inlet at the middle
                yb[0] - ya[3],  # t1 continuous at the middle
                yb[1] - ya[4],  # t2 continuous at the middle
                yb[4] - yb[3],  # t2(1) = t1(1)
            ]
        )

    u = np.linspace(0, 1, 201)
    y0 = np.zeros((6, u.size))
    y0[2:3] = 0.5
    y0[5:6] = 0.5
    sol = solve_bvp(f, bc, u, y0, tol=1e-10, max_nodes=200000)
    return 1 - (sol.y[2, 0] + sol.y[5, -1]) / 2


def check_scipy(points: list[tuple[float, float]]) -> None:
    """Fail if the independent float64 route disagrees with the mpmath route."""
    for ntu, r in points:
        ref = float(p_mp(mp.mpf(ntu), mp.mpf(r)))
        other = p_scipy(ntu, r)
        assert abs(ref - other) < 1e-7, (ntu, r, ref, other)


def rows(counter_ntu: Callable[[mp.mpf, mp.mpf], mp.mpf]) -> list[str]:
    """Return the data rows (forward P, inverse ntu1 and F on the rising branch).

    `counter_ntu(p, r)` is the textbook counterflow NTU1 used for the F reference.
    """
    out = []
    with mp.workdps(60):
        check_scipy([(0.5, 0.5), (1.0, 1.0), (2.0, 2.0), (5.0, 0.25)])
        for ntu in GRID_NTU:
            for r in GRID_R:
                if ntu * (1 + r) > 60:
                    continue  # outside the domain of the crate function
                x, rr = mp.mpf(ntu), mp.mpf(r)
                p = p_mp(x, rr)
                # the balances grow like exp(ntu (1 + r)): the bound k grows with that conditioning
                k = 2000 if ntu * (1 + r) <= 20 else 200000
                if 0 < ntu < 0.01:
                    k = max(k, int(20 / ntu))  # 1 - (s_a + s_b) / 2 loses about eps / ntu
                out.append(f"shell_j2_p\t{ntu!r}\t{r!r}\t{mp.nstr(p, 30)}\t{k}")
                # inverse and F only where P still rises clearly beyond ntu1 (the rising branch)
                if 0 < ntu <= 1 and p_mp(x * mp.mpf(3) / 2, rr) > p * mp.mpf("1.05"):
                    pf = float(p)
                    out.append(f"shell_j2_ntu1\t{pf!r}\t{r!r}\t{mp.nstr(x, 30)}\t1000000")
                    f_val = counter_ntu(mp.mpf(pf), rr) / x
                    val = mp.nstr(f_val, 30)
                    row = f"shell_j2_correction_factor\t{pf!r}\t{r!r}\t{val}\t1000000"
                    out.append(row)
    return out
