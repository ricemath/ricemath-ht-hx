"""The oracle of the fixtures: routes O, S and X of every function of the plan.

Route O: the closed form of each relation in mpmath (70 digits, at least 60 correct); the
crossflow with both fluids unmixed by its exact series (the Poisson tails summed to
convergence); for an inverse function the root of the route O forward function, found by a
bracketing solver in mpmath.
Route S: a second calculation in mpmath that does not use the closed form of route O:
- counterflow, parallel flow, Cr = 0: mpmath.quad of the temperature difference along the
  exchanger (the solution of the defining ODEs) and the energy balance;
- 1-shell-pass shell-and-tube: the three ODEs of the shell stream and the two tube passes,
  solved as a linear boundary value problem with the matrix exponential (mpmath.expm); N
  shells: the N shells in series, solved as a linear system of their outlet temperatures;
- crossflow, both fluids unmixed: the same series with the regularized incomplete gamma
  function of mpmath (mpmath.gammainc) in place of the Poisson tails;
- crossflow, one fluid mixed: mpmath.quad of the ODE of the mixed stream;
- crossflow, both fluids mixed: the textbook form at 120 digits (no independent derivation
  route: PLAN.md);
- log mean temperature difference: mpmath.quad of a^(1 - t) b^t over [0, 1];
- correction factor F: the ratio of the counterflow NTU to the shell-and-tube NTU at the
  same P and R, both found by root finding on the P-NTU relations;
- inverse functions: the closed form where one exists, else Newton steps from another start;
  always the residual of the forward function at the root.
Route X: numpy float64 of the textbook form of each formula, scipy.special.gammainc for the
crossflow series, scipy.optimize.brentq where no closed form exists: a coarse check only.

No code of another heat-exchanger library was read or copied: the formulas are written from
the effectiveness-NTU and LMTD relations (PROVENANCE.md).
"""

from __future__ import annotations

import math
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

import mpmath as mp
import numpy as np
import scipy.optimize
import scipy.special

mp.mp.dps = 70


class NoValueError(Exception):
    """The inputs are valid, but no value exists (the function must return NoValue)."""


NoValue = NoValueError

_ONE = mp.mpf(1)


# ----------------------------------------------------------------------------------------
# Solvers in mpmath


def mp_bisect(f: Callable[[mp.mpf], mp.mpf], lo: mp.mpf, hi: mp.mpf, iters: int = 300) -> mp.mpf:
    """Find a bracketed root by bisection in mpmath."""
    flo = f(lo)
    if flo == 0:
        return lo
    fhi = f(hi)
    if fhi == 0:
        return hi
    if (flo > 0) == (fhi > 0):
        message = "no sign change"
        raise NoValue(message)
    for _ in range(iters):
        mid = (lo + hi) / 2
        fm = f(mid)
        if fm == 0:
            return mid
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
        if hi - lo <= abs(hi) * mp.mpf(10) ** -68:
            break
    return (lo + hi) / 2


def mp_solve(f: Callable[[mp.mpf], mp.mpf], lo: mp.mpf, hi: mp.mpf) -> mp.mpf:
    """Root of f in [lo, hi]: mpmath anderson with the bracket, checked; bisection else."""
    try:
        x = mp.findroot(f, (lo, hi), solver="anderson", tol=mp.mpf(10) ** -66, maxsteps=400)
        if lo <= x <= hi and abs(f(x)) <= mp.mpf(10) ** -58 * (1 + abs(f(lo)) + abs(f(hi))):
            return x
    except (ValueError, ZeroDivisionError):
        pass
    return mp_bisect(f, lo, hi)


def invert_rising(f: Callable[[mp.mpf], mp.mpf], v: mp.mpf, hi: mp.mpf = _ONE) -> mp.mpf:
    """X >= 0 with f(x) = v for f rising from f(0) = 0; the bracket [0, hi] doubles."""
    if v == 0:
        return mp.mpf(0)
    lo = mp.mpf(0)
    while f(hi) < v:
        lo, hi = hi, 2 * hi
        if hi > mp.mpf(10) ** 30:
            message = "no root"
            raise NoValue(message)
    return mp_solve(lambda x: f(x) - v, lo, hi)


def newton_from(f: Callable[[mp.mpf], mp.mpf], v: mp.mpf, x0: mp.mpf, steps: int = 80) -> mp.mpf:
    """Route S of an inverse function: Newton steps on f(x) - v from x0."""
    x = mp.mpf(x0)
    for _ in range(steps):
        d = mp.diff(f, x)
        if d == 0:
            message = "zero derivative"
            raise ZeroDivisionError(message)
        nx = x - (f(x) - v) / d
        if abs(nx - x) <= abs(nx) * mp.mpf(10) ** -66:
            return nx
        x = nx
    return x


# ----------------------------------------------------------------------------------------
# Effectiveness, route O


def cf_eff(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Return counterflow effectiveness by route O."""
    if n == 0:
        return mp.mpf(0)
    if c == 1:
        return n / (1 + n)
    e = mp.expm1(-n * (1 - c))
    return -e / ((1 - c) - c * e)


def pf_eff(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Return parallel-flow effectiveness by route O."""
    return -mp.expm1(-n * (1 + c)) / (1 + c)


def pc_eff(n: mp.mpf) -> mp.mpf:
    """Return phase-change effectiveness by route O."""
    return -mp.expm1(-n)


def shell1_eff(n1: mp.mpf, c: mp.mpf) -> mp.mpf:
    """One shell pass, 2, 4, ... tube passes, at the NTU of one shell (any R >= 0)."""
    if n1 == 0:
        return mp.mpf(0)
    s = mp.sqrt(1 + c * c)
    x = n1 * s
    coth = 1 / mp.tanh(x / 2) if x < 10**6 else mp.mpf(1)
    return 2 / (1 + c + s * coth)


def combine_shells(e1: mp.mpf, c: mp.mpf, N: int) -> mp.mpf:
    """N equal shells in counterflow series, from the effectiveness e1 of one shell."""
    if N == 1:
        return e1
    if c == 1:
        return N * e1 / (1 + (N - 1) * e1)
    rho = (1 - e1 * c) / (1 - e1)
    rn = rho**N
    return (rn - 1) / (rn - c)


def shell_eff(n: mp.mpf, c: mp.mpf, N: int) -> mp.mpf:
    """Return the effectiveness of N shells by route O."""
    if c == 0:
        return pc_eff(n)
    return combine_shells(shell1_eff(n / N, c), c, N)


def poisson_tails(z: mp.mpf, top: int) -> list[mp.mpf]:
    """Sum Poisson upper tails from the far end without cancellation.

    [P(n + 1, z) for n = 0 .. top]: the Poisson upper tails Pr[X > n], X ~ Poisson(z),
    summed from the far end (no cancellation).
    """
    m_end = int(max(top, float(z)) + 40 * math.sqrt(float(z) + 1) + 200)
    p = [mp.exp(-z)]
    for m in range(1, m_end + 1):
        p.append(p[-1] * z / m)
    tails = [mp.mpf(0)] * (top + 1)
    acc = mp.mpf(0)
    for m in range(m_end, 0, -1):
        acc += p[m]
        if m - 1 <= top:
            tails[m - 1] = acc
    return tails


def cu_eff(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Crossflow, both fluids unmixed: (1 / (Cr NTU)) sum_n P(n + 1, NTU) P(n + 1, Cr NTU)."""
    if n == 0:
        return mp.mpf(0)
    if c == 0:
        return pc_eff(n)
    x, y = n, c * n
    top = int(float(y) + 30 * math.sqrt(float(y) + 1) + 120)
    tx, ty = poisson_tails(x, top), poisson_tails(y, top)
    return mp.fsum(a * b for a, b in zip(tx, ty, strict=True)) / y


def cmax_mixed_eff(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Return crossflow effectiveness with Cmax mixed by route O."""
    a = -mp.expm1(-n)
    if c == 0:
        return a
    return -mp.expm1(-c * a) / c


def cmin_mixed_eff(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Return crossflow effectiveness with Cmin mixed by route O."""
    if c == 0:
        return pc_eff(n)
    b = -mp.expm1(-c * n)
    return -mp.expm1(-b / c)


def both_mixed_eff(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Return crossflow effectiveness with both fluids mixed by route O."""
    if n == 0:
        return mp.mpf(0)
    a = -mp.expm1(-n)
    ct = 1 / n if c == 0 else c / (-mp.expm1(-c * n))
    return 1 / (1 / a + ct - 1 / n)


EFF = {
    "counterflow": cf_eff,
    "parallel_flow": pf_eff,
    "crossflow_unmixed": cu_eff,
    "crossflow_cmax_mixed": cmax_mixed_eff,
    "crossflow_cmin_mixed": cmin_mixed_eff,
    "crossflow_both_mixed": both_mixed_eff,
}


def arrangement_eff(tag: str, n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Dispatch an arrangement to its route O effectiveness."""
    if tag.startswith("shell_tube_"):
        return shell_eff(n, c, int(tag.rsplit("_", 1)[1]))
    return EFF[tag](n, c)


# ----------------------------------------------------------------------------------------
# Effectiveness, route S


def _quad(f: Callable[[mp.mpf], mp.mpf], b: mp.mpf) -> mp.mpf:
    pts = [mp.mpf(0)]
    t = mp.mpf("0.125")
    while t < b:
        pts.append(t)
        t *= 4
    pts.append(b)
    return mp.quad(f, pts)


def cf_eff_s(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Integrate the counterflow temperature difference.

    Hot stream = Cmin, unit inlet difference. The difference theta(xi) = theta0
    exp(-(1 - Cr) xi) along the exchanger; epsilon = theta0 I, theta0 = 1 - Cr epsilon.
    """
    if n == 0:
        return mp.mpf(0)
    i = _quad(lambda t: mp.exp(-(1 - c) * t), n)
    return i / (1 + c * i)


def pf_eff_s(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Integrate parallel-flow effectiveness by route S."""
    if n == 0:
        return mp.mpf(0)
    return _quad(lambda t: mp.exp(-(1 + c) * t), n)


def pc_eff_s(n: mp.mpf) -> mp.mpf:
    """Integrate phase-change effectiveness by route S."""
    if n == 0:
        return mp.mpf(0)
    return _quad(lambda t: mp.exp(-t), n)


def shell1_eff_s(n1: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Solve the three-stream shell boundary value problem.

    1-2 shell: shell stream Cmin (capacity 1), tube stream capacity 1 / Cr, UA = n1 split
    equally over the two tube passes. y = (T_shell, t_pass1, t_pass2) along x in [0, 1];
    the shell and pass 1 flow to +x, pass 2 to -x; t_pass2(1) = t_pass1(1).
    """
    if n1 == 0:
        return mp.mpf(0)
    h = n1 / 2
    ct = 1 / c
    A = mp.matrix([[-2 * h, h, h], [h / ct, -h / ct, 0], [-h / ct, 0, h / ct]])
    M = mp.expm(A)
    # y(0) = (1, 0, u); condition (M y0)[2] - (M y0)[1] = 0, linear in u.
    k0 = M[2, 0] - M[1, 0]
    k1 = M[2, 2] - M[1, 2]
    u = -k0 / k1
    t_shell_out = M[0, 0] + M[0, 2] * u
    return 1 - t_shell_out


def shell_eff_s(n: mp.mpf, c: mp.mpf, N: int) -> mp.mpf:
    """Solve outlet temperatures of N shells as one linear system.

    N shells in counterflow series, each the route S one-shell result: the outlet
    temperatures of the N shells are solved as one linear system.
    """
    if c == 0:
        return pc_eff_s(n)
    e1 = shell1_eff_s(n / N, c)
    if N == 1:
        return e1
    # Unknowns: hot outlet h_i of shell i (hot enters shell 1 at 1), cold outlet k_i of shell
    # i (cold enters shell N at 0 and flows N -> 1). Hot = Cmin (capacity 1), cold 1 / c.
    # Shell i: hot in H_{i-1}, cold in K_{i+1}; duty q = e1 (H_{i-1} - K_{i+1});
    # H_i = H_{i-1} - q; K_i = K_{i+1} + c q.
    size = 2 * N
    A = mp.zeros(size, size)
    b = mp.zeros(size, 1)
    for i in range(N):
        hi, ki = i, N + i
        # H_i - (1 - e1) H_{i-1} - e1 K_{i+1} = 0
        A[hi, hi] = 1
        if i == 0:
            b[hi] += (1 - e1) * 1
        else:
            A[hi, i - 1] = -(1 - e1)
        if i < N - 1:
            A[hi, N + i + 1] = -e1
        # K_i - (1 - c e1) K_{i+1} - c e1 H_{i-1} = 0
        A[ki, ki] = 1
        if i < N - 1:
            A[ki, N + i + 1] = -(1 - c * e1)
        if i == 0:
            b[ki] += c * e1 * 1
        else:
            A[ki, i - 1] = -c * e1
    sol = mp.lu_solve(A, b)
    return 1 - sol[N - 1]


def cu_eff_s(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Sum the incomplete-gamma crossflow series by route S."""
    if n == 0:
        return mp.mpf(0)
    if c == 0:
        return pc_eff_s(n)
    x, y = n, c * n
    s = mp.mpf(0)
    k = 0
    while True:
        t = mp.gammainc(k + 1, 0, x, regularized=True) * mp.gammainc(k + 1, 0, y, regularized=True)
        s += t
        k += 1
        if k > y + 30 and t <= s * mp.mpf(10) ** -66:
            break
    return s / y


def cu_eff_quad(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Integrate the crossflow kernel at 40 digits.

    The double integral of the crossflow kernel exp(-a - b) I0(2 sqrt(a b)) (slow: a few
    points only, at 40 digits).
    """
    with mp.workdps(40):
        x, y = mp.mpf(n), mp.mpf(c) * n

        def f(a: mp.mpf, b: mp.mpf) -> mp.mpf:
            return mp.exp(-a - b) * mp.besseli(0, 2 * mp.sqrt(a * b))

        return mp.quad(f, [0, x], [0, y]) / y


def cmax_mixed_eff_s(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Integrate the mixed-stream temperature difference.

    Cmin unmixed (strips of NTU each), Cmax mixed: the mixed stream's difference theta(eta)
    obeys theta' = -Cr a theta, a = 1 - exp(-NTU); epsilon = integral of a theta.
    """
    a = -mp.expm1(-n)
    return mp.quad(lambda t: a * mp.exp(-c * a * t), [0, 1])


def cmin_mixed_eff_s(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Integrate crossflow effectiveness with Cmin mixed by route S."""
    k = n if c == 0 else -mp.expm1(-c * n) / c
    return mp.quad(lambda t: k * mp.exp(-k * t), [0, 1])


def both_mixed_eff_s(n: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Evaluate both-mixed crossflow at 120 digits by route S."""
    if n == 0:
        return mp.mpf(0)
    with mp.workdps(120):
        n, c = mp.mpf(n), mp.mpf(c)
        a = 1 - mp.exp(-n)
        ct = 1 / n if c == 0 else c / (1 - mp.exp(-c * n))
        r = 1 / (1 / a + ct - 1 / n)
    return +r


EFF_S = {
    "counterflow": cf_eff_s,
    "parallel_flow": pf_eff_s,
    "crossflow_unmixed": cu_eff_s,
    "crossflow_cmax_mixed": cmax_mixed_eff_s,
    "crossflow_cmin_mixed": cmin_mixed_eff_s,
    "crossflow_both_mixed": both_mixed_eff_s,
}


def arrangement_eff_s(tag: str, n: mp.mpf, c: mp.mpf) -> mp.mpf | None:
    """Return route S effectiveness, or None when the route is skipped.

    None when route S is skipped (shell NTU above 20 per shell, crossflow unmixed above
    NTU 100: the S route is too slow or loses digits there).
    """
    if tag.startswith("shell_tube_"):
        N = int(tag.rsplit("_", 1)[1])
        if c != 0 and n / N > 20:
            return None
        return shell_eff_s(n, c, N)
    if tag == "crossflow_unmixed" and n > 100:
        return None
    return EFF_S[tag](n, c)


# ----------------------------------------------------------------------------------------
# Inverse functions, route O (root of the forward function) and S (closed form or Newton)


def max_eff(tag: str, c: mp.mpf) -> mp.mpf:
    """Return the supremum of effectiveness over NTU (the limit NTU -> infinity)."""
    if tag in ("counterflow", "crossflow_unmixed", "crossflow_cmin_mixed") or c == 0:
        return mp.mpf(1)
    if tag == "parallel_flow":
        return 1 / (1 + c)
    if tag == "crossflow_cmax_mixed":
        return -mp.expm1(-c) / c
    if tag.startswith("shell_tube_"):
        N = int(tag.rsplit("_", 1)[1])
        return combine_shells(2 / (1 + c + mp.sqrt(1 + c * c)), c, N)
    raise KeyError(tag)


def inverse(tag: str, v: mp.mpf, c: mp.mpf) -> mp.mpf:
    """Find NTU from effectiveness by route O."""
    if v == 0:
        return mp.mpf(0)
    if v >= max_eff(tag, c):
        message = "effectiveness at or above the largest value"
        raise NoValue(message)
    return invert_rising(lambda n: arrangement_eff(tag, n, c), v)


def _inverse_s_counterflow(v: mp.mpf, c: mp.mpf) -> mp.mpf:
    return v / (1 - v) if c == 1 else mp.log((1 - v * c) / (1 - v)) / (1 - c)


def _inverse_s_parallel_flow(v: mp.mpf, c: mp.mpf) -> mp.mpf:
    return -mp.log(1 - v * (1 + c)) / (1 + c)


def _inverse_s_crossflow_cmax_mixed(v: mp.mpf, c: mp.mpf) -> mp.mpf:
    return -mp.log(1 + mp.log(1 - v * c) / c)


def _inverse_s_crossflow_cmin_mixed(v: mp.mpf, c: mp.mpf) -> mp.mpf:
    return -mp.log(1 + c * mp.log(1 - v)) / c


def _inverse_s_shell(tag: str, v: mp.mpf, c: mp.mpf) -> mp.mpf:
    N = int(tag.rsplit("_", 1)[1])
    if N == 1:
        e1 = v
    elif c == 1:
        e1 = v / (N - (N - 1) * v)
    else:
        f = ((v * c - 1) / (v - 1)) ** (mp.mpf(1) / N)
        e1 = (f - 1) / (f - c)
    s = mp.sqrt(1 + c * c)
    E = (2 / e1 - (1 + c)) / s
    return N * mp.log((E + 1) / (E - 1)) / s


def inverse_s(tag: str, v: mp.mpf, c: mp.mpf) -> mp.mpf | None:
    """Evaluate closed forms (textbook) where they exist."""
    if v == 0:
        return mp.mpf(0)
    if c == 0 and tag != "crossflow_unmixed":
        return -mp.log(1 - v)
    if tag.startswith("shell_tube_"):
        return _inverse_s_shell(tag, v, c)
    handlers = {
        "counterflow": _inverse_s_counterflow,
        "parallel_flow": _inverse_s_parallel_flow,
        "crossflow_cmax_mixed": _inverse_s_crossflow_cmax_mixed,
        "crossflow_cmin_mixed": _inverse_s_crossflow_cmin_mixed,
    }
    handler = handlers.get(tag)
    if handler is not None:
        return handler(v, c)
    return None


# ----------------------------------------------------------------------------------------
# LMTD


def lmtd(a: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Return the logarithmic mean of positive end differences."""
    if a <= 0 or b <= 0:
        message = "an end difference is not positive"
        raise NoValue(message)
    if a == b:
        return a
    return (a - b) / mp.log(a / b)


def lmtd_s(a: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Integrate the logarithmic mean by route S."""
    if a == b:
        return a
    return mp.quad(lambda t: mp.exp((1 - t) * mp.log(a) + t * mp.log(b)), [0, mp.mpf(1) / 2, 1])


def cf_lmtd(thi: mp.mpf, tho: mp.mpf, tci: mp.mpf, tco: mp.mpf) -> mp.mpf:
    """Return counterflow LMTD from four end temperatures."""
    return lmtd(thi - tco, tho - tci)


def pf_lmtd(thi: mp.mpf, tho: mp.mpf, tci: mp.mpf, tco: mp.mpf) -> mp.mpf:
    """Return parallel-flow LMTD from four end temperatures."""
    return lmtd(thi - tci, tho - tco)


# ----------------------------------------------------------------------------------------
# Correction factor F and the P limit


def p_one_shell(p: mp.mpf, r: mp.mpf, N: int) -> mp.mpf:
    """Return the P of one shell from the P of N shells in series (same R)."""
    if N == 1:
        return p
    if r == 1:
        return p / (N - (N - 1) * p)
    x = ((1 - p * r) / (1 - p)) ** (mp.mpf(1) / N)
    return (x - 1) / (x - r)


def f_factor(p: mp.mpf, r: mp.mpf, N: int) -> mp.mpf:
    """Return the shell correction factor by route O."""
    if p == 0 or r == 0:
        return mp.mpf(1)
    if p >= 1 or p * r >= 1:
        message = "1 - P R <= 0"
        raise NoValue(message)
    p1 = p_one_shell(p, r, N)
    s = mp.sqrt(1 + r * r)
    lo = 2 - p1 * (r + 1 + s)
    if lo <= 0:
        message = "P at or above the 1-2 limit"
        raise NoValue(message)
    hi = 2 - p1 * (r + 1 - s)
    num = s * p1 / (1 - p1) if r == 1 else s * mp.log((1 - p1) / (1 - p1 * r)) / (r - 1)
    return num / mp.log(hi / lo)


def cf_p(n: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Counterflow P-NTU for any R >= 0."""
    if r == 1:
        return n / (1 + n)
    e = mp.exp(-n * (1 - r))
    return (1 - e) / (1 - r * e)


def f_factor_s(p: mp.mpf, r: mp.mpf, N: int) -> mp.mpf:
    """Find the correction factor from NTU roots by route S."""
    if p == 0 or r == 0:
        return mp.mpf(1)
    n_cf = invert_rising(lambda n: cf_p(n, r), p)
    n_sh = invert_rising(lambda n: combine_shells(shell1_eff(n / N, r), r, N), p)
    return n_cf / n_sh


def max_p(r: mp.mpf, N: int) -> mp.mpf:
    """Return the limiting shell temperature ratio by route O."""
    if r == 0:
        return mp.mpf(1)
    return combine_shells(2 / (1 + r + mp.sqrt(1 + r * r)), r, N)


def max_p_s(r: mp.mpf, N: int) -> mp.mpf:
    """Return the limiting shell temperature ratio by route S."""
    if r == 0:
        return mp.mpf(1)
    big = mp.mpf(10) ** 6
    s = mp.sqrt(1 + r * r)
    e1 = 2 / (1 + r + s * (1 + mp.exp(-big)) / (1 - mp.exp(-big)))
    if N == 1:
        return e1
    return shell_eff_lin(e1, r, N)


def shell_eff_lin(e1: mp.mpf, r: mp.mpf, N: int) -> mp.mpf:
    """N shells by the product of the 2 x 2 transfer matrices of the shells (route S)."""
    # State (hot in, cold out) of a shell in terms of (hot out, cold in): solved per shell.
    # Use the linear system of shell_eff_s with e1 given.
    size = 2 * N
    A = mp.zeros(size, size)
    b = mp.zeros(size, 1)
    for i in range(N):
        hi, ki = i, N + i
        A[hi, hi] = 1
        if i == 0:
            b[hi] += 1 - e1
        else:
            A[hi, i - 1] = -(1 - e1)
        if i < N - 1:
            A[hi, N + i + 1] = -e1
        A[ki, ki] = 1
        if i < N - 1:
            A[ki, N + i + 1] = -(1 - r * e1)
        if i == 0:
            b[ki] += r * e1
        else:
            A[ki, i - 1] = -r * e1
    sol = mp.lu_solve(A, b)
    return 1 - sol[N - 1]


# ----------------------------------------------------------------------------------------
# Rating


def rate(
    tag: str,
    *inputs: mp.mpf,
    eff: Callable[[str, mp.mpf, mp.mpf], mp.mpf | None] = arrangement_eff,
) -> dict[str, mp.mpf] | None:
    """Return duty and outlets from hot/cold inlets, hot/cold capacities, and UA.

    Unpack the five positional inputs in the same order as the generator's rating rows.
    The optional effectiveness callable selects the validation route.
    """
    thi, tci, ch, cc, ua = inputs
    cmin, cmax = min(ch, cc), max(ch, cc)
    c = cmin / cmax
    n = ua / cmin
    e = eff(tag, n, c)
    if e is None:
        return None
    dt = thi - tci
    q = e * cmin * dt
    return {"duty": q, "t_hot_out": thi - q / ch, "t_cold_out": tci + q / cc}


# ----------------------------------------------------------------------------------------
# Route X: numpy float64 of the textbook forms


def _np_eff_counterflow(n: float, c: float) -> float:
    if c == 1:
        return n / (1 + n)
    e = np.exp(-n * (1 - c))
    return (1 - e) / (1 - c * e)


def _np_eff_parallel_flow(n: float, c: float) -> float:
    return (1 - np.exp(-n * (1 + c))) / (1 + c)


def _np_eff_phase_change(n: float, _c: float) -> float:
    return 1 - np.exp(-n)


def _np_eff_shell(tag: str, n: float, c: float) -> float:
    N = int(tag.rsplit("_", 1)[1])
    if c == 0:
        return 1 - np.exp(-n)
    s = np.sqrt(1 + c * c)
    e1 = 2 / (1 + c + s / np.tanh(n / N * s / 2))
    if N == 1:
        return e1
    if c == 1:
        return N * e1 / (1 + (N - 1) * e1)
    rn = ((1 - e1 * c) / (1 - e1)) ** N
    return (rn - 1) / (rn - c)


def _np_eff_crossflow_unmixed(n: float, c: float) -> float:
    if c == 0:
        return 1 - np.exp(-n)
    y = c * n
    k = np.arange(0, int(y + 12 * np.sqrt(y) + 60))
    return float(np.sum(scipy.special.gammainc(k + 1, n) * scipy.special.gammainc(k + 1, y)) / y)


def _np_eff_crossflow_cmax_mixed(n: float, c: float) -> float:
    if c == 0:
        return 1 - np.exp(-n)
    return (1 - np.exp(-c * (1 - np.exp(-n)))) / c


def _np_eff_crossflow_cmin_mixed(n: float, c: float) -> float:
    if c == 0:
        return 1 - np.exp(-n)
    return 1 - np.exp(-(1 - np.exp(-c * n)) / c)


def _np_eff_crossflow_both_mixed(n: float, c: float) -> float:
    ct = 1 / n if c == 0 else c / (1 - np.exp(-c * n))
    return 1 / (1 / (1 - np.exp(-n)) + ct - 1 / n)


def np_eff(tag: str, n: float, c: float) -> float:
    """Return arrangement effectiveness in numpy float64 by route X."""
    n, c = np.float64(n), np.float64(c)
    with np.errstate(all="ignore"):
        if tag.startswith("shell_tube_"):
            return _np_eff_shell(tag, n, c)
        handlers = {
            "counterflow": _np_eff_counterflow,
            "parallel_flow": _np_eff_parallel_flow,
            "phase_change": _np_eff_phase_change,
            "crossflow_unmixed": _np_eff_crossflow_unmixed,
            "crossflow_cmax_mixed": _np_eff_crossflow_cmax_mixed,
            "crossflow_cmin_mixed": _np_eff_crossflow_cmin_mixed,
            "crossflow_both_mixed": _np_eff_crossflow_both_mixed,
        }
        handler = handlers.get(tag)
        if handler is not None:
            return handler(n, c)
    raise KeyError(tag)


def _np_inverse_counterflow(v: float, c: float) -> float | None:
    return v / (1 - v) if c == 1 else np.log((1 - v * c) / (1 - v)) / (1 - c)


def _np_inverse_parallel_flow(v: float, c: float) -> float | None:
    return -np.log(1 - v * (1 + c)) / (1 + c)


def _np_inverse_crossflow_cmax_mixed(v: float, c: float) -> float | None:
    return -np.log(1 + np.log(1 - v * c) / c)


def _np_inverse_crossflow_cmin_mixed(v: float, c: float) -> float | None:
    return -np.log(1 + c * np.log(1 - v)) / c


def _np_inverse_shell(tag: str, v: float, c: float) -> float | None:
    N = int(tag.rsplit("_", 1)[1])
    if N == 1:
        e1 = v
    elif c == 1:
        e1 = v / (N - (N - 1) * v)
    else:
        f = ((v * c - 1) / (v - 1)) ** (1.0 / N)
        e1 = (f - 1) / (f - c)
    s = np.sqrt(1 + c * c)
    E = (2 / e1 - (1 + c)) / s
    return N * np.log((E + 1) / (E - 1)) / s


def _np_inverse_crossflow_unmixed(tag: str, v: float, c: float) -> float | None:
    def f(n: float) -> float:
        return (np_eff(tag, n, c) if n > 0 else 0.0) - v

    hi = 1.0
    while f(hi) < 0 and hi < 1e6:
        hi *= 2
    if f(hi) < 0:
        return None
    return scipy.optimize.brentq(f, 0.0, hi, xtol=1e-300, rtol=4 * np.finfo(float).eps)


def np_inverse(tag: str, v: float, c: float) -> float | None:
    """Return NTU in numpy float64 by route X."""
    v, c = np.float64(v), np.float64(c)
    with np.errstate(all="ignore"):
        if v == 0:
            return 0.0
        if tag == "phase_change" or (c == 0 and tag != "crossflow_unmixed"):
            return -np.log(1 - v)
        if tag.startswith("shell_tube_"):
            return _np_inverse_shell(tag, v, c)
        if tag == "crossflow_unmixed":
            return _np_inverse_crossflow_unmixed(tag, v, c)
        handlers = {
            "counterflow": _np_inverse_counterflow,
            "parallel_flow": _np_inverse_parallel_flow,
            "crossflow_cmax_mixed": _np_inverse_crossflow_cmax_mixed,
            "crossflow_cmin_mixed": _np_inverse_crossflow_cmin_mixed,
        }
        handler = handlers.get(tag)
        if handler is not None:
            return handler(v, c)
    raise KeyError(tag)


def np_lmtd(a: float, b: float) -> float:
    """Return LMTD in numpy float64 by route X."""
    a, b = np.float64(a), np.float64(b)
    if a == b:
        return a
    with np.errstate(all="ignore"):
        return (a - b) / np.log(a / b)


def np_f_factor(p: float, r: float, N: int) -> float:
    """Return the shell correction factor in float64 by route X."""
    p, r = np.float64(p), np.float64(r)
    with np.errstate(all="ignore"):
        if p == 0 or r == 0:
            return 1.0
        if N == 1:
            p1 = p
        elif r == 1:
            p1 = p / (N - (N - 1) * p)
        else:
            x = ((1 - p * r) / (1 - p)) ** (1.0 / N)
            p1 = (x - 1) / (x - r)
        s = np.sqrt(1 + r * r)
        lo = 2 - p1 * (r + 1 + s)
        hi = 2 - p1 * (r + 1 - s)
        num = s * p1 / (1 - p1) if r == 1 else s * np.log((1 - p1) / (1 - p1 * r)) / (r - 1)
        return num / np.log(hi / lo)


def np_max_p(r: float, N: int) -> float:
    """Return the limiting shell temperature ratio in float64 by route X."""
    r = np.float64(r)
    if r == 0:
        return 1.0
    e1 = 2 / (1 + r + np.sqrt(1 + r * r))
    if N == 1:
        return e1
    if r == 1:
        return N * e1 / (1 + (N - 1) * e1)
    rn = ((1 - e1 * r) / (1 - e1)) ** N
    return (rn - 1) / (rn - r)


def np_rate(tag: str, *inputs: float) -> dict[str, float]:
    """Return float64 duty and outlets from the five positional rating inputs.

    Inputs are hot/cold inlet temperatures, hot/cold capacities, and UA, in that order.
    """
    thi, tci, ch, cc, ua = inputs
    cmin, cmax = min(ch, cc), max(ch, cc)
    e = np_eff(tag, ua / cmin, cmin / cmax)
    q = e * cmin * (thi - tci)
    return {"duty": q, "t_hot_out": thi - q / ch, "t_cold_out": tci + q / cc}
