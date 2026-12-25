"""Scenarios for the uncertain-number path of the Python package (no pytest, no network).

Run: python3 -I check.py <repo root>. Each scenario prints `PASS <name>` or raises.
Test class `U` has `nominal`, `std_dev`, the operators + - * and `covariance`.
"""
from __future__ import annotations

import ctypes
import importlib
import inspect
import math
import struct
import sys
import warnings
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import SimpleNamespace

ROOT = Path(sys.argv[1])
sys.path.insert(0, str(ROOT / "python"))
hx = importlib.import_module("pyrmathhthx")

_ids = iter(range(10**9))


class U:
    """Linear form over independent atoms: keeps correlation between results."""

    def __init__(
        self, nominal: float, std: float = 0.0, terms: dict[int, tuple[float, float]] | None = None
    ) -> None:
        """Make a form from a nominal value and a standard deviation, or from its terms."""
        self.nominal = float(nominal)
        if terms is None:
            k = next(_ids)
            terms = {k: (1.0, float(std))}
        self.terms = terms

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of the form."""
        return math.sqrt(sum((c * s) ** 2 for c, s in self.terms.values()))

    def covariance(self, other: U) -> float:
        """Return the covariance with another form."""
        return sum(
            c * other.terms[k][0] * s * s for k, (c, s) in self.terms.items() if k in other.terms
        )

    def _lin(self, other: U | float, a: float, b: float) -> U:
        o = other if isinstance(other, U) else U(other, 0.0, {})
        t = {}
        for k, (c, s) in self.terms.items():
            t[k] = (a * c, s)
        for k, (c, s) in o.terms.items():
            t[k] = (t[k][0] + b * c, s) if k in t else (b * c, s)
        return U(a * self.nominal + b * o.nominal, 0.0, t)

    def __add__(self, o: U | float) -> U:
        """Return the sum."""
        return self._lin(o, 1.0, 1.0)

    __radd__ = __add__

    def __sub__(self, o: U | float) -> U:
        """Return the difference."""
        return self._lin(o, 1.0, -1.0)

    def __rsub__(self, o: U | float) -> U:
        """Return the reversed difference."""
        return self._lin(o, -1.0, 1.0)

    def __mul__(self, k: float) -> U:
        """Return the product with a plain number."""
        terms = {i: (c * k, s) for i, (c, s) in self.terms.items()}
        return U(self.nominal * k, 0.0, terms)

    __rmul__ = __mul__


class Raw:
    """A number with a std_dev that is not a valid input."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Keep the two fields."""
        self.nominal, self.std_dev = nominal, std_dev


def ok(name: str) -> None:
    """Print the pass line of a scenario."""
    print("PASS", name)


def bits(x: float) -> bytes:
    """Return the bytes of a double."""
    return struct.pack("<d", x)


def raised(
    kinds: type[BaseException] | tuple[type[BaseException], ...],
    fn: Callable[..., object],
    *args: object,
) -> BaseException:
    """Call fn and return the exception of one of the kinds that it raises."""
    try:
        fn(*args)
    except kinds as e:
        return e
    msg = f"{getattr(fn, '__name__', 'call')} raised nothing"
    raise AssertionError(msg)


REF = []
for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
    f = line.split("\t")
    if line and not f[0].startswith("p3:") and len(f) == 5 and all(f[1:]):
        REF.append((f[0], *map(float, f[1:3]), *map(float, f[3:5])))


def plain_unchanged() -> None:
    """Check that the plain call keeps its signature, type and error."""
    assert "pyrmathuncertain" not in sys.modules
    sig = inspect.signature(hx.counterflow_effectiveness)
    assert str(sig) == "(ntu: float, cr: float) -> float", sig
    assert type(hx.counterflow_effectiveness(1.5, 0.5)) is float
    plain = hx.counterflow_effectiveness(1.5, 0.5)
    assert plain == hx.counterflow_effectiveness(ntu=1.5, cr=0.5)
    e = raised(hx.InvalidInputError, hx.counterflow_effectiveness, -1.0, 0.5)
    assert getattr(e, "name", None) == "ntu", e
    assert "pyrmathuncertain" not in sys.modules
    ok("python_uncertain_plain: plain call unchanged")


def value_equals_plain() -> None:
    """Check that the value of an uncertain call has the bits of the plain call."""
    for name, a, b, _, _ in REF:
        fn = getattr(hx, name)
        want = fn(a, b)
        for args in ((U(a), b), (a, U(b)), (U(a), U(b))):
            got = fn(*args)
            assert bits(got.nominal) == bits(want), (name, got.nominal, want)
            assert got.std_dev == 0.0, (name, got.std_dev)
    ok("python_uncertain_value: value equals plain")


def variance_matches_reference() -> None:
    """Check the standard deviation against the reference gradients."""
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
                linked = {i: (k * c, s) for i, (c, s) in x.terms.items()}
                own = U(b, math.sqrt(ub * ub - shared * shared)).terms
                y = U(b, 0.0, {**linked, **own})
            got = fn(x, y).std_dev
            want = math.sqrt((g0 * ua) ** 2 + (g1 * ub) ** 2 + 2 * g0 * g1 * ua * ub * r)
            assert abs(got - want) <= 1e-8 * max(want, 1e-300), (name, r, got, want)
    ok("python_uncertain_variance: variance matches reference")


def correlation() -> None:
    """Check that x minus x has no spread."""
    x = U(1.5, 0.05)
    d = hx.counterflow_effectiveness(x, 0.5) - hx.counterflow_effectiveness(x, 0.5)
    assert d.std_dev < 1e-15, d.std_dev
    y = U(1.5, 0.05)
    spread = hx.counterflow_effectiveness(x, 0.5) - hx.counterflow_effectiveness(y, 0.5)
    assert spread.std_dev > 1e-4
    ok("python_uncertain_correlation: x minus x style")


def near_limit() -> None:
    """Check the near-limit warning and the range error."""
    with warnings.catch_warnings(record=True) as w:
        warnings.simplefilter("always")
        r = hx.crossflow_both_mixed_effectiveness(U(0.01, 0.01), 0.5)
    hits = [x for x in w if issubclass(x.category, hx.NearLimitWarning)]
    assert hits, [str(x.message) for x in w]
    assert "ntu" in str(hits[0].message), [str(x.message) for x in w]
    assert math.isfinite(r.nominal)
    raised(hx.InvalidInputError, hx.counterflow_effectiveness, U(-1.0, 0.1), 0.5)
    ok("python_uncertain_warning: near_limit")


def seam() -> None:
    """Check the corner and the jump seams."""
    # corner: counterflow_effectiveness at cr = 1; the step is far below 0.01 u
    with warnings.catch_warnings(record=True) as w:
        warnings.simplefilter("always")
        r = hx.counterflow_effectiveness(2.0, U(1.0, 0.01))
    assert any(issubclass(x.category, hx.NearLimitWarning) for x in w)
    plain = hx.counterflow_effectiveness(2.0, U(0.9999, 0.01)).std_dev
    assert math.isfinite(r.std_dev), r.std_dev
    assert abs(r.std_dev - plain) < 1e-4, (r.std_dev, plain)
    ok("python_uncertain_seam: corner")
    # jump: no real input of the library gives one in this sandbox, so a stand-in for the
    # C call writes note kind 2 (unavailable) for the second output, as the ABI says.
    mod: Any = importlib.import_module("pyrmathhthx._uncertain")
    members = vars(mod)
    real = members["_propagate"]

    def fake(spec: SimpleNamespace) -> tuple[Any, Any]:
        m = members["_OUTPUTS"][spec.out_kind]

        def call(*args: list[Any]) -> int:
            ov, os_, on, og = args[-5:-1]
            for k in range(m):
                ov[k], os_[k] = (0.5, 0.1) if k == 0 and m > 1 else (math.nan, math.nan)
                on[k] = 0 if k == 0 and m > 1 else 2
            for i in range(len(og)):
                og[i] = 1.0
            return 0

        return call, real(spec)[1]

    members["_propagate"] = fake
    try:
        r = hx.crossflow_both_mixed_peak(U(0.5, 0.01))
        assert r[1] is None, r
        assert set(r.unavailable) == {"effectiveness"}, r.unavailable
        assert "unavailable" in repr(r), repr(r)
        assert "effectiveness" in repr(r), repr(r)
        raised(hx.NoValueError, hx.phase_change_ntu, U(0.5, 0.01))
    finally:
        members["_propagate"] = real
    ok("python_uncertain_seam: jump")


def errors() -> None:
    """Check the errors of an invalid std_dev, a count and an array."""
    for bad in (-0.1, math.inf, math.nan):
        e = raised((hx.HtHxError, ValueError), hx.counterflow_effectiveness, Raw(1.5, bad), 0.5)
        assert "std_dev" in str(e), str(e)
    e = raised(TypeError, hx.shell_tube_effectiveness, 1.0, 0.5, U(2, 0.1))
    assert "shell_passes" in str(e), str(e)
    # the plain path is unchanged for an array
    e = raised(ctypes.ArgumentError, hx.counterflow_effectiveness, [1.0, 2.0], 0.5)
    assert "list" in str(e), str(e)
    ok("python_uncertain_errors: invalid input")


def stub() -> None:
    """Check the order of the overloads in the stub file."""
    text = (ROOT / "python/pyrmathhthx/__init__.pyi").read_text()
    i = text.index("def counterflow_effectiveness(")
    assert "@overload" in text[max(0, i - 40):i], "plain signature must be first overload"
    j = text.index("def counterflow_effectiveness(", i + 10)
    assert "Uncertain" in text[j:j + 200]
    ok("python_uncertain_stub: stub overload order")


for scenario in (
    plain_unchanged,
    value_equals_plain,
    variance_matches_reference,
    correlation,
    near_limit,
    seam,
    errors,
    stub,
):
    scenario()
