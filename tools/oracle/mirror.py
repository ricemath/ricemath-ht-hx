"""A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs.

Each function here follows the method that the module doc of its Rust module states, step by
step, in the type of the file (numpy float64 or float32). The generator measures the largest
error of the mirror against the oracle and sets the tolerance factor k of each forward
fixture row from it (k = the smallest power of two at least 4 times that error, at least
16). This is not code under test, and the crate does not call it.

The inverse functions have no mirror: their k is fixed (256) and not measured.
"""

from __future__ import annotations

import numpy as np

Scalar = np.float32 | np.float64
DType = type[np.float32] | type[np.float64]


def _c(D: DType, v: Scalar) -> Scalar:
    return D(v)


def counterflow(D: DType, n: Scalar, c: Scalar) -> Scalar:
    """Return counterflow effectiveness in the requested precision."""
    one = D(1)
    d = one - c
    if d == 0:
        return n / (one + n)
    e = np.expm1(-(n * d))
    return -e / (d - c * e)


def parallel_flow(D: DType, n: Scalar, c: Scalar) -> Scalar:
    """Return parallel-flow effectiveness in the requested precision."""
    s = D(1) + c
    return -np.expm1(-(n * s)) / s


def phase_change(D: DType, n: Scalar) -> Scalar:
    """Return phase-change effectiveness in the precision of n."""
    del D  # Keep the common dtype argument; these formulas use no typed constants.
    return -np.expm1(-n)


def _combine(D: DType, e1: Scalar, c: Scalar, N: int) -> Scalar:
    """Combine N shells (or N one-shell P values) in counterflow series, R = c."""
    one = D(1)
    nn = D(N)
    d = one - c
    w = e1 / (one - e1)
    if d == 0:
        return (nn * w) / (nn * w + one)
    g = np.expm1(nn * np.log1p(w * d))
    return one / (one + d / g)


def shell_tube(D: DType, n: Scalar, c: Scalar, N: int) -> Scalar:
    """Return effectiveness for N shells in counterflow series."""
    one, two = D(1), D(2)
    if n == 0:
        return D(0)
    if c == 0:
        return -np.expm1(-n)
    nn = D(N)
    n1 = n / nn
    s = np.sqrt(one + c * c)
    e = np.expm1(-(n1 * s))
    e1 = (-two * e) / (s * (two + e) - (one + c) * e)
    if N == 1:
        return e1
    return _combine(D, e1, c, N)


def _window(D: DType, z: Scalar) -> tuple[int, int, Scalar, Scalar]:
    """Return a window of relative Poisson weights around mode floor(z).

    Return (lo, hi, r_hi, total), with r_m <= EPSILON^2 at both ends (or lo = 0).
    """
    eps2 = np.finfo(D).eps * np.finfo(D).eps
    m0 = int(np.floor(z))
    r = D(1)
    m = m0
    total = D(1)
    while True:
        r = r * z / D(m + 1)
        m += 1
        total = total + r
        if r <= eps2:
            break
    hi, r_hi = m, r
    r = D(1)
    m = m0
    while m > 0:
        r = r * D(m) / z
        m -= 1
        total = total + r
        if r <= eps2:
            break
    return m, hi, r_hi, total


def crossflow_unmixed(D: DType, n: Scalar, c: Scalar) -> Scalar:
    """Return both-unmixed crossflow effectiveness using Poisson tails."""
    if n == 0:
        return D(0)
    if c == 0:
        return -np.expm1(-n)
    x = n
    y = c * n
    lo_x, hi_x, rx, tot_x = _window(D, x)
    lo_y, hi_y, ry, tot_y = _window(D, y)
    top = max(hi_x, hi_y)
    floor_n = min(lo_x, lo_y)
    tx = D(0)
    ty = D(0)
    s = D(0)
    m = top
    while m > floor_n:
        # r_m of x and of y (m in their windows), added to the tails; then the term n = m - 1.
        if m <= hi_x and m >= lo_x:
            tx = tx + rx
            rx = rx * D(m) / x
        if m <= hi_y and m >= lo_y:
            ty = ty + ry
            ry = ry * D(m) / y
        s = s + (tx / tot_x) * (ty / tot_y)
        m -= 1
    s = s + D(floor_n)
    return s / y


def cmax_mixed(D: DType, n: Scalar, c: Scalar) -> Scalar:
    """Return crossflow effectiveness with the maximum-capacity stream mixed."""
    del D  # Keep the common dtype argument; these formulas use no typed constants.
    a = -np.expm1(-n)
    if c == 0:
        return a
    return -np.expm1(-(c * a)) / c


def cmin_mixed(D: DType, n: Scalar, c: Scalar) -> Scalar:
    """Return crossflow effectiveness with the minimum-capacity stream mixed."""
    del D  # Keep the common dtype argument; these formulas use no typed constants.
    if c == 0:
        return -np.expm1(-n)
    b = -np.expm1(-(c * n))
    return -np.expm1(-(b / c))


def _h(D: DType, t: Scalar) -> Scalar:
    one = D(1)
    if t < D(0.125):
        t2 = t * t
        c9 = one / D(47900160)
        c7 = one / D(1209600)
        c5 = one / D(30240)
        c3 = one / D(720)
        c1 = one / D(12)
        return ((((c9 * t2 - c7) * t2 + c5) * t2 - c3) * t2 + c1) * t + D(0.5)
    return one / (-np.expm1(-t)) - one / t


def both_mixed(D: DType, n: Scalar, c: Scalar) -> Scalar:
    """Return crossflow effectiveness with both streams mixed."""
    one = D(1)
    if n == 0:
        return D(0)
    y = c * n
    ct = one / n if y == 0 else c / (-np.expm1(-y))
    return one / (_h(D, n) + ct)


def _log_mean(D: DType, a: Scalar, b: Scalar) -> Scalar:
    lo, hi = (a, b) if a <= b else (b, a)
    if hi == lo:
        return hi
    r = hi / lo
    if r <= D(2):
        return (hi - lo) / np.log1p((hi - lo) / lo)
    if np.isfinite(r):
        return (hi - lo) / np.log(r)
    return (hi - lo) / (np.log(hi) - np.log(lo))


def log_mean(D: DType, a: Scalar, b: Scalar) -> Scalar:
    """Return the stable log mean of two positive differences."""
    return _log_mean(D, a, b)


def counterflow_lmtd(D: DType, thi: Scalar, tho: Scalar, tci: Scalar, tco: Scalar) -> Scalar:
    """Return the counterflow log mean from four end temperatures."""
    return _log_mean(D, thi - tco, tho - tci)


def parallel_flow_lmtd(D: DType, thi: Scalar, tho: Scalar, tci: Scalar, tco: Scalar) -> Scalar:
    """Return the parallel-flow log mean from four end temperatures."""
    return _log_mean(D, thi - tci, tho - tco)


def _p_one_shell(D: DType, p: Scalar, r: Scalar, N: int) -> Scalar:
    one = D(1)
    if N == 1:
        return p
    nn = D(N)
    d = one - r
    if d == 0:
        return p / (nn - (nn - one) * p)
    h = np.expm1(np.log1p(p * d / (one - p)) / nn)
    return h / (h + d)


def correction_factor(D: DType, p: Scalar, r: Scalar, N: int) -> Scalar:
    """Return the shell-and-tube log mean correction factor."""
    one, two = D(1), D(2)
    if p == 0 or r == 0:
        return one
    p1 = _p_one_shell(D, p, r, N)
    s = np.sqrt(one + r * r)
    lo = two - p1 * (r + one + s)
    d = one - r
    num = p1 / (one - p1) if d == 0 else np.log1p(-(p1 * d) / (one - p1 * r)) / (-d)
    den = np.log1p(two * p1 * s / lo)
    return s * num / den


def max_p(D: DType, r: Scalar, N: int) -> Scalar:
    """Return the largest shell-and-tube P for N shells."""
    one, two = D(1), D(2)
    if r == 0:
        return one
    s = np.sqrt(one + r * r)
    p1 = two / (one + r + s)
    if N == 1:
        return p1
    return _combine(D, p1, r, N)


EFF = {
    "counterflow": counterflow,
    "parallel_flow": parallel_flow,
    "crossflow_unmixed": crossflow_unmixed,
    "crossflow_cmax_mixed": cmax_mixed,
    "crossflow_cmin_mixed": cmin_mixed,
    "crossflow_both_mixed": both_mixed,
}


def effectiveness(D: DType, tag: str, n: Scalar, c: Scalar) -> Scalar:
    """Return effectiveness for an arrangement tag."""
    if tag.startswith("shell_tube_"):
        return shell_tube(D, n, c, int(tag.rsplit("_", 1)[1]))
    return EFF[tag](D, n, c)


def rate(D: DType, tag: str, *inputs: Scalar) -> dict[str, Scalar]:
    """Return duty and outlet temperatures for an arrangement tag."""
    thi, tci, ch, cc, ua = inputs
    cmin = min(ch, cc)
    cmax = max(cc, ch)
    c = cmin / cmax
    n = ua / cmin
    e = effectiveness(D, tag, n, c)
    dt = thi - tci
    q = (e * cmin) * dt
    th = thi - (e * (cmin / ch)) * dt
    tc = tci + (e * (cmin / cc)) * dt
    return {"duty": q, "t_hot_out": th, "t_cold_out": tc}


# Functions whose fixture arguments can be forwarded without variant conversion.
_DIRECT = {
    "counterflow_effectiveness": counterflow,
    "parallel_flow_effectiveness": parallel_flow,
    "phase_change_effectiveness": phase_change,
    "crossflow_unmixed_effectiveness": crossflow_unmixed,
    "crossflow_cmax_mixed_effectiveness": cmax_mixed,
    "crossflow_cmin_mixed_effectiveness": cmin_mixed,
    "crossflow_both_mixed_effectiveness": both_mixed,
    "log_mean_temperature_difference": log_mean,
    "counterflow_lmtd": counterflow_lmtd,
    "parallel_flow_lmtd": parallel_flow_lmtd,
}


def mirror(name: str, D: DType, variant: str, *args: Scalar) -> Scalar:
    """Return the mirror value of one fixture row with arguments already of type D."""
    with np.errstate(all="ignore"):
        if name in _DIRECT:
            return _DIRECT[name](D, *args)
        return _variant_mirror(name, D, variant, args)


def _variant_mirror(name: str, D: DType, variant: str, args: tuple[Scalar, ...]) -> Scalar:
    if name == "shell_tube_effectiveness":
        return shell_tube(D, args[0], args[1], int(variant))
    if name == "shell_tube_correction_factor":
        return correction_factor(D, args[0], args[1], int(variant))
    if name == "shell_tube_max_p":
        return max_p(D, args[0], int(variant))
    if name == "effectiveness":
        return effectiveness(D, variant, *args)
    if name == "rate":
        tag, field = variant.split("/")
        return rate(D, tag, *args)[field]
    raise KeyError(name)
