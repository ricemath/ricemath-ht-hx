"""Scenarios for the uncertain-number path of the Python package (no pytest, no network).

Run: python3 -I check.py <repo root>. Each scenario prints `PASS <name>` or raises.
Test class `U` has `nominal`, `std_dev`, the operators + - * and `covariance`.
"""
import ctypes
import importlib
import inspect
import math
import sys
import warnings
from pathlib import Path
from typing import Any

ROOT = Path(sys.argv[1])
sys.path.insert(0, str(ROOT / "python"))
hx = importlib.import_module("pyrmathhthx")

_ids = iter(range(10**9))


class U:
    """Linear form over independent atoms: keeps correlation between results."""

    def __init__(self, nominal, std=0.0, terms=None):
        self.nominal = float(nominal)
        if terms is None:
            k = next(_ids)
            terms = {k: (1.0, float(std))}
        self.terms = terms

    @property
    def std_dev(self):
        return math.sqrt(sum((c * s) ** 2 for c, s in self.terms.values()))

    def covariance(self, other):
        return sum(c * other.terms[k][0] * s * s for k, (c, s) in self.terms.items() if k in other.terms)

    def _lin(self, other, a, b):
        o = other if isinstance(other, U) else U(other, 0.0, {})
        t = {}
        for k, (c, s) in self.terms.items():
            t[k] = (a * c, s)
        for k, (c, s) in o.terms.items():
            t[k] = (t[k][0] + b * c, s) if k in t else (b * c, s)
        return U(a * self.nominal + b * o.nominal, 0.0, t)

    def __add__(self, o): return self._lin(o, 1.0, 1.0)
    __radd__ = __add__
    def __sub__(self, o): return self._lin(o, 1.0, -1.0)
    def __rsub__(self, o): return self._lin(o, -1.0, 1.0)
    def __mul__(self, k): return U(self.nominal * k, 0.0, {i: (c * k, s) for i, (c, s) in self.terms.items()})
    __rmul__ = __mul__


class Raw:
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev


def ok(name):
    print("PASS", name)


def bits(x):
    import struct
    return struct.pack("<d", x)


REF = []
for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
    f = line.split("\t")
    if line and not f[0].startswith("p3:") and len(f) == 5 and all(f[1:]):
        REF.append((f[0], *map(float, f[1:3]), *map(float, f[3:5])))


def plain_unchanged():
    assert "pyrmathuncertain" not in sys.modules
    sig = inspect.signature(hx.counterflow_effectiveness)
    assert str(sig) == "(ntu: float, cr: float) -> float", sig
    assert type(hx.counterflow_effectiveness(1.5, 0.5)) is float
    assert hx.counterflow_effectiveness(1.5, 0.5) == hx.counterflow_effectiveness(ntu=1.5, cr=0.5)
    try:
        hx.counterflow_effectiveness(-1.0, 0.5)
    except hx.InvalidInputError as e:
        assert e.name == "ntu", e.name
    else:
        raise AssertionError("plain error missing")
    assert "pyrmathuncertain" not in sys.modules
    ok("python_uncertain_plain: plain call unchanged")


def value_equals_plain():
    for name, a, b, _, _ in REF:
        fn = getattr(hx, name)
        want = fn(a, b)
        for args in ((U(a), b), (a, U(b)), (U(a), U(b))):
            got = fn(*args)
            assert bits(got.nominal) == bits(want), (name, got.nominal, want)
            assert got.std_dev == 0.0, (name, got.std_dev)
    ok("python_uncertain_value: value equals plain")


def variance_matches_reference():
    for name, a, b, g0, g1 in REF:
        fn = getattr(hx, name)
        for r in (0.0, 0.6):
            ua, ub = 0.01 * a, 0.02 * b
            x = U(a, ua)
            y = U(b, ub)
            if r:
                # y shares a part of x: covariance r*ua*ub; keep the std of y at ub
                shared = r * ub
                k = shared / ua
                y = U(b, 0.0, {**{i: (k * c, s) for i, (c, s) in x.terms.items()},
                               **U(b, math.sqrt(ub * ub - shared * shared)).terms})
            got = fn(x, y).std_dev
            want = math.sqrt((g0 * ua) ** 2 + (g1 * ub) ** 2 + 2 * g0 * g1 * ua * ub * r)
            assert abs(got - want) <= 1e-8 * max(want, 1e-300), (name, r, got, want)
    ok("python_uncertain_variance: variance matches reference")


def correlation():
    x = U(1.5, 0.05)
    d = hx.counterflow_effectiveness(x, 0.5) - hx.counterflow_effectiveness(x, 0.5)
    assert d.std_dev < 1e-15, d.std_dev
    y = U(1.5, 0.05)
    assert (hx.counterflow_effectiveness(x, 0.5) - hx.counterflow_effectiveness(y, 0.5)).std_dev > 1e-4
    ok("python_uncertain_correlation: x minus x style")


def near_limit():
    with warnings.catch_warnings(record=True) as w:
        warnings.simplefilter("always")
        r = hx.crossflow_both_mixed_effectiveness(U(0.01, 0.01), 0.5)
    hits = [x for x in w if issubclass(x.category, hx.NearLimitWarning)]
    assert hits and "ntu" in str(hits[0].message), [str(x.message) for x in w]
    assert math.isfinite(r.nominal)
    try:
        hx.counterflow_effectiveness(U(-1.0, 0.1), 0.5)
    except hx.InvalidInputError:
        pass
    else:
        raise AssertionError("range error missing")
    ok("python_uncertain_warning: near_limit")


def seam():
    # corner: counterflow_effectiveness at cr = 1; the step is far below 0.01 u
    with warnings.catch_warnings(record=True) as w:
        warnings.simplefilter("always")
        r = hx.counterflow_effectiveness(2.0, U(1.0, 0.01))
    assert any(issubclass(x.category, hx.NearLimitWarning) for x in w)
    plain = hx.counterflow_effectiveness(2.0, U(0.9999, 0.01)).std_dev
    assert math.isfinite(r.std_dev) and abs(r.std_dev - plain) < 1e-4, (r.std_dev, plain)
    ok("python_uncertain_seam: corner")
    # jump: no real input of the library gives one in this sandbox, so a stand-in for the
    # C call writes note kind 2 (unavailable) for the second output, as the ABI says.
    mod: Any = importlib.import_module("pyrmathhthx._uncertain")
    real = mod._propagate

    def fake(spec):
        m = mod._OUTPUTS[spec.out_kind]

        def call(*args):
            ov, os_, on, og = args[-5:-1][0], args[-5:-1][1], args[-5:-1][2], args[-5:-1][3]
            for k in range(m):
                ov[k], os_[k] = (0.5, 0.1) if k == 0 and m > 1 else (math.nan, math.nan)
                on[k] = 0 if k == 0 and m > 1 else 2
            for i in range(len(og)):
                og[i] = 1.0
            return 0

        return call, real(spec)[1]

    mod._propagate = fake
    try:
        r = hx.crossflow_both_mixed_peak(U(0.5, 0.01))
        assert r[1] is None and set(r.unavailable) == {"effectiveness"}, r.unavailable
        assert "unavailable" in repr(r) and "effectiveness" in repr(r)
        try:
            hx.phase_change_ntu(U(0.5, 0.01))
        except hx.NoValueError:
            pass
        else:
            raise AssertionError("function with no output left must raise")
    finally:
        mod._propagate = real
    ok("python_uncertain_seam: jump")


def errors():
    for bad in (-0.1, math.inf, math.nan):
        try:
            hx.counterflow_effectiveness(Raw(1.5, bad), 0.5)
        except (hx.HtHxError, ValueError) as e:
            assert "std_dev" in str(e), str(e)
        else:
            raise AssertionError(f"std_dev {bad} accepted")
    try:
        hx.shell_tube_effectiveness(1.0, 0.5, U(2, 0.1))
    except TypeError as e:
        assert "shell_passes" in str(e), str(e)
    else:
        raise AssertionError("uncertain count accepted")
    try:  # the plain path is unchanged for an array
        hx.counterflow_effectiveness([1.0, 2.0], 0.5)
    except ctypes.ArgumentError as e:
        assert "list" in str(e), str(e)
    else:
        raise AssertionError("array accepted")
    ok("python_uncertain_errors: invalid input")


def stub():
    text = (ROOT / "python/pyrmathhthx/__init__.pyi").read_text()
    i = text.index("def counterflow_effectiveness(")
    assert "@overload" in text[max(0, i - 40):i], "plain signature must be first overload"
    j = text.index("def counterflow_effectiveness(", i + 10)
    assert "Uncertain" in text[j:j + 200]
    ok("python_uncertain_stub: stub overload order")


for scenario in (plain_unchanged, value_equals_plain, variance_matches_reference, correlation,
                 near_limit, seam, errors, stub):
    scenario()
