"""Generate reference rows for the TEMA J shell (one tube pass) and the TEMA X shell.

J rows: differential energy balances of the two halves, solved with the
matrix exponential (mpmath); X rows: exact series of the
crossflow partial differential equation (regularized incomplete gamma functions).
No crate code and no closed form of the crate is used. Convention: shell fluid is side 1;
ntu1 = UA / Cs, r = Cs / Ct;
p = (shell inlet - shell outlet) / (shell inlet - tube inlet).
"""

from __future__ import annotations

import argparse
import datetime as dt
import pathlib
import platform
from typing import TYPE_CHECKING, Any, TypeAlias

if TYPE_CHECKING:
    from collections.abc import Iterable

import mpmath as mp
from gen_crossflow_approximation import exact
from gen_shell_j2 import rows as j2_rows

# mpmath builds scalar arithmetic dynamically; its values have no static public type.
MPScalar: TypeAlias = Any

GRID_NTU = [0, 1e-8, 1e-4, 0.01, 0.1, 0.5, 1, 2, 5, 10]
GRID_R = [0, 1e-6, 0.25, 0.5, 1, 1.5, 2, 3, 10]


def segment(
    kind: str, n_s: MPScalar, n_t: MPScalar, s_in: MPScalar, t_in: MPScalar
) -> tuple[MPScalar, MPScalar]:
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


def j_shell_p(ntu: MPScalar, r: MPScalar) -> MPScalar:
    """P of the J shell, one tube pass, shell inlet at the middle nozzle.

    Each half has area UA/2 and shell flow Cs/2, so n_s = ntu and n_t = ntu r / 2. The tube
    meets the half where the shell flows against it (counter) first, then the other half
    (parallel). The shell outlet is the mixture of both halves (equal flows).
    """
    n_s, n_t = ntu, ntu * r / 2
    s_left, t_mid = segment("counter", n_s, n_t, mp.mpf(1), mp.mpf(0))
    s_right, _ = segment("parallel", n_s, n_t, mp.mpf(1), t_mid)
    return 1 - (s_left + s_right) / 2


def x_shell_p(ntu: MPScalar, r: MPScalar) -> MPScalar:
    """P of the X shell (both fluids unmixed) from the exact crossflow series."""
    if ntu == 0:
        return mp.mpf(0)
    if r == 0:
        return 1 - mp.exp(-ntu)
    if r <= 1:
        return exact(ntu, r)
    return exact(ntu * r, 1 / r) / r


def counter_ntu(p: MPScalar, r: MPScalar) -> MPScalar:
    """NTU1 of pure counterflow for p and r (textbook form, reference only)."""
    if r == 1:
        return p / (1 - p)
    return mp.log((1 - r * p) / (1 - p)) / (1 - r)


def rows() -> list[str]:
    """Return the data rows."""
    out = []
    with mp.workdps(40):
        for name, fun, grid_n, grid_r in (
            ("shell_j", j_shell_p, GRID_NTU, GRID_R),
            ("shell_x", x_shell_p, [0, 0.1, 0.5, 1, 2, 5, 10], [0, 0.25, 0.5, 1, 2, 4]),
        ):
            for ntu in grid_n:
                for r in grid_r:
                    x, rr = mp.mpf(ntu), mp.mpf(r)
                    p = fun(x, rr)
                    out.append(f"{name}_p\t{ntu!r}\t{r!r}\t{mp.nstr(p, 30)}\t64")
                    pmax = min(mp.mpf(1), 1 / rr) if rr > 0 else mp.mpf(1)
                    small = name == "shell_j" or ntu <= 2
                    if 0 < ntu <= 5 and p < pmax * mp.mpf("0.99") and small:
                        pf = float(p)
                        out.append(f"{name}_ntu1\t{pf!r}\t{r!r}\t{mp.nstr(x, 30)}\t1000000")
                        f_val = counter_ntu(mp.mpf(pf), rr) / x
                        fs = mp.nstr(f_val, 30)
                        row = f"{name}_correction_factor\t{pf!r}\t{r!r}\t{fs}\t1000000"
                        out.append(row)
    out.extend(j2_rows(counter_ntu))
    return out


def write_reference(stem: str, data: Iterable[str]) -> None:
    """Write shell reference rows with a common header and date option."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(tz=dt.UTC).date().isoformat())
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[2]
    header = (
        f"# gen_{stem}.py 1.0; {args.date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; 40 dps; ODE balances by matrix exponential; bound k eps |o|"
    )
    text = "\n".join([header, "function\ta1\ta2\to\tk", *data]) + "\n"
    (root / f"tests/data/{stem}.tsv").write_text(text)


if __name__ == "__main__":
    write_reference("shell_j_x", rows())
