"""Write the fixtures of ricemath-ht-hx and their MANIFEST.

Run from the repository root (about 1 to 3 minutes):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

After lint-only source edits, preserve verified fixture bytes and refresh source hashes:

    python3 -I tools/oracle/gen_fixtures.py --refresh-source-hashes

Denser grids for long checks off the gate (K times the points, today's points kept;
K = 1 is the default and changes nothing):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out DIR

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite value where the oracle has one, or when a row cannot be computed.
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import importlib
import itertools
import pathlib
import platform
import sys
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from typing import TypedDict, TypeVar, Unpack


def refresh_source_hashes() -> None:
    """Refresh source digests after lint-only edits; verify fixture bytes and row counts."""
    root = pathlib.Path(__file__).resolve().parents[2]
    manifest = root / "tests/fixtures/MANIFEST"
    lines = manifest.read_text(encoding="utf-8").splitlines()
    updated = []
    for line in lines:
        if not line.strip() or line.startswith("#"):
            updated.append(line)
            continue
        expected, rows, name = line.split()
        data = (root / name).read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        if name.startswith("tests/fixtures/"):
            if digest != expected:
                message = f"Refusing source refresh: fixture changed: {name}"
                raise SystemExit(message)
            # Match the gate's count: skip comments and subtract the column header.
            count = sum(not row.startswith("#") for row in data.decode("utf-8").splitlines()) - 1
            if count != int(rows):
                message = f"Refusing source refresh: fixture row count changed: {name}"
                raise SystemExit(message)
        updated.append(f"{digest}  {rows}  {name}")
    manifest.write_text("\n".join(updated) + "\n", encoding="utf-8")


# This source-only maintenance route needs no numerical packages.
if __name__ == "__main__" and sys.argv[1:] == ["--refresh-source-hashes"]:
    refresh_source_hashes()
    raise SystemExit(0)

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

formulas = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
mirror = importlib.import_module("mirror").mirror

GridValue = TypeVar("GridValue", float, tuple[float, ...])
Oracle = Callable[..., mp.mpf]
CrossCheck = Callable[..., float | None]
Group = tuple[str | int | float, ...]


@dataclass(frozen=True)
class Routes:
    """Hold the independent forward evaluation routes."""

    oracle: Oracle
    independent: Oracle | None = None
    cross_check: CrossCheck | None = None


class RowValues(TypedDict, total=False):
    """Describe optional values and validation metadata of a fixture row."""

    error: str | None
    o: mp.mpf | None
    scale: mp.mpf | None
    k: int | None
    x: float | None
    group: Group | None


class ForwardOptions(TypedDict, total=False):
    """Describe conditioning, monotonic grouping and route S tolerance."""

    scale: str
    group: Group | None
    s_tol: mp.mpf


VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
S_TOL = mp.mpf(10) ** -45  # largest relative difference of routes O and S
S_TOL_QUAD40 = mp.mpf(10) ** -30  # the 40-digit double integral of the crossflow kernel
K_INVERSE = 256
NTU_CU_MAX = 1e6

NTU = [0.0, 1e-8, 1e-4, 0.01, 0.1, 0.5, 1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 50.0, 100.0, 1e3, 1e4]
CR = [0.0, 1e-6, 0.25, 0.5, 0.75, 0.9, 1 - 2.0**-12, 1 - 2.0**-20, 1.0]
INV_NTU = [1e-8, 1e-4, 0.01, 0.1, 0.5, 1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 50.0]
CU_INV_NTU = [1e-8, 0.01, 0.5, 1.0, 3.0, 10.0, 50.0]
CU_INV_CR = [0.0, 0.25, 0.5, 0.9, 1 - 2.0**-20, 1.0]
SHELLS = [1, 2, 4]
TAGS = [
    "counterflow",
    "parallel_flow",
    "shell_tube_1",
    "shell_tube_2",
    "crossflow_unmixed",
    "crossflow_cmax_mixed",
    "crossflow_cmin_mixed",
    "crossflow_both_mixed",
]
DISPATCH_NTU = [0.0, 0.5, 2.0, 10.0]
DISPATCH_CR = [0.0, 0.5, 1.0]
LM_A = [1e-3, 1.0, 50.0, 1e6]
LM_RATIO = [1.0, 1 + 2.0**-30, 1 + 1e-6, 1.001, 1.5, 2.0, 2.5, 10.0, 1e4]
CF_LMTD = [
    (100, 60, 20, 50),
    (150, 80, 30, 100),
    (373.15, 333.15, 293.15, 313.15),
    (100, 40.000001, 20, 60),
    (90, 30, 20, 40),
    (500.0, 499.5, 499.0, 499.4),
    (100, 30, 40, 105),
    (100, 20, 20, 50),
    (1e4, 300, 290, 9e3),
    (-10, -30, -40, -20),
]
PF_LMTD = [
    (100, 60, 20, 50),
    (100, 55, 20, 54.9999),
    (373.15, 340, 293.15, 330),
    (100, 50, 20, 60),
    (100, 100, 20, 20),
    (500.0, 499.5, 499.0, 499.4),
    (1e4, 400, 20, 390),
    (-10, -25, -40, -26),
]
F_R = [0.0, 0.25, 0.5, 1 - 2.0**-20, 1.0, 1 + 2.0**-20, 2.0, 4.0]
F_P = [0.0, 1e-6, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99, 1 - 2.0**-16, 1.001]
MAXP_R = [0.0, 1e-6, 0.25, 0.5, 1 - 2.0**-20, 1.0, 1 + 2.0**-20, 2.0, 4.0, 100.0]
RATE_CASES = [
    (100, 20, 2, 1, 1.5),
    (100, 20, 1, 2, 1.5),
    (400.15, 290.15, 1000, 1000, 2000),
    (80, 20, 1, 1e6, 3),
    (60, 60, 1, 2, 1),
    (1000, -50, 5, 3, 0),
    (100, 20, 1, 3, 1000),
    (100, 20, 3, 1, 0.01),
    (300.0, 299.999, 4, 2.5, 7),
]
FIELDS = ["duty", "t_hot_out", "t_cold_out"]

COLUMNS = [
    "function",
    "variant",
    "a1",
    "a2",
    "a3",
    "a4",
    "a5",
    "error",
    "o",
    "o_dec",
    "scale",
    "k",
    "x",
    "mono",
]

# Argument rules and the values of the input error rows.
DEFAULTS = {
    "ntu": 1.0,
    "cr": 0.5,
    "effectiveness": 0.5,
    "dt_a": 10.0,
    "dt_b": 5.0,
    "t_hot_in": 100.0,
    "t_hot_out": 60.0,
    "t_cold_in": 20.0,
    "t_cold_out": 50.0,
    "p": 0.3,
    "r": 0.5,
    "c_hot": 2.0,
    "c_cold": 1.0,
    "ua": 1.5,
}
RULES = {
    "ntu": "ge0",
    "cr": "unit",
    "effectiveness": "unit",
    "dt_a": "gt0",
    "dt_b": "gt0",
    "t_hot_in": "finite",
    "t_hot_out": "finite",
    "t_cold_in": "finite",
    "t_cold_out": "finite",
    "p": "unit",
    "r": "ge0",
    "c_hot": "gt0",
    "c_cold": "gt0",
    "ua": "ge0",
}
BAD = {
    "ge0": [-1.0, float("nan"), float("inf")],
    "unit": [-0.5, 1.5, float("nan"), float("inf")],
    "gt0": [0.0, -1.0, float("nan"), float("inf")],
    "finite": [float("nan"), float("inf"), float("-inf")],
}

EFF_FUNCS = {
    "counterflow_effectiveness": "counterflow",
    "parallel_flow_effectiveness": "parallel_flow",
    "crossflow_unmixed_effectiveness": "crossflow_unmixed",
    "crossflow_cmax_mixed_effectiveness": "crossflow_cmax_mixed",
    "crossflow_cmin_mixed_effectiveness": "crossflow_cmin_mixed",
    "crossflow_both_mixed_effectiveness": "crossflow_both_mixed",
}
INV_FUNCS = {
    "counterflow_ntu": "counterflow",
    "parallel_flow_ntu": "parallel_flow",
    "crossflow_cmax_mixed_ntu": "crossflow_cmax_mixed",
    "crossflow_cmin_mixed_ntu": "crossflow_cmin_mixed",
    "crossflow_unmixed_ntu": "crossflow_unmixed",
}
NP_TAG = {
    "counterflow_effectiveness": "counterflow",
    "parallel_flow_effectiveness": "parallel_flow",
    "phase_change_effectiveness": "phase_change",
}


WIDE_SPAN = 100  # ratio above which new points are geometric
GRID_NAMES = [
    "NTU",
    "CR",
    "INV_NTU",
    "CU_INV_NTU",
    "CU_INV_CR",
    "DISPATCH_NTU",
    "DISPATCH_CR",
    "LM_A",
    "LM_RATIO",
    "F_R",
    "F_P",
    "MAXP_R",
]
CASE_NAMES = ["CF_LMTD", "PF_LMTD", "RATE_CASES"]


def _between(a: float, b: float, j: int, k: int) -> float:
    """Interpolate point j of k steps: geometric over a wide span, else linear."""
    t = j / k
    if a > 0 and b > 0 and (b / a > WIDE_SPAN or a / b > WIDE_SPAN):
        return a * (b / a) ** t
    return a + (b - a) * t


def densify(values: Sequence[GridValue], k: int) -> list[GridValue]:
    """K times the points: K - 1 new points between neighbours; the old points stay."""
    if k == 1:
        return list(values)
    out = []
    for a, b in itertools.pairwise(values):
        out.append(a)
        if isinstance(a, tuple):
            out.extend(
                tuple(_between(x, y, j, k) for x, y in zip(a, b, strict=False)) for j in range(1, k)
            )
        else:
            out.extend(_between(a, b, j, k) for j in range(1, k))
    out.append(values[-1])
    return out


def apply_density(k: int) -> None:
    """Rebind the grids of this module to K times the points."""
    g = globals()
    for name in (*GRID_NAMES, *CASE_NAMES):
        g[name] = densify(g[name], k)


class Typ:
    """Round inputs and describe the fixture scalar type."""

    def __init__(self, D: type[np.float32 | np.float64]) -> None:
        """Initialize the scalar description."""
        self.D = D
        self.eps = float(np.finfo(D).eps)
        self.max = float(np.finfo(D).max)
        self.tiny = float(np.finfo(D).tiny)
        self.f32 = D is np.float32

    def r(self, v: float | mp.mpf) -> float:
        """Round the input to the type, as an exact float64."""
        return float(self.D(v))


def text(v: float | None) -> str:
    """Format an optional numeric fixture column."""
    return "-" if v is None else repr(float(v))


def rule_ok(rule: str, v: float) -> bool:
    """Check an input against its named domain rule."""
    if rule == "finite":
        return np.isfinite(v)
    if not np.isfinite(v):
        return False
    if rule == "ge0":
        return v >= 0
    if rule == "gt0":
        return v > 0
    if rule == "unit":
        return 0 <= v <= 1
    raise KeyError(rule)


def _independent_rate_field(tag: str, field: str, args: tuple[mp.mpf, ...]) -> mp.mpf | None:
    result = formulas.rate(tag, *args, eff=formulas.arrangement_eff_s)
    return None if result is None else result[field]


class Gen:
    """Collect fixture rows and independent validation measurements."""

    def __init__(self, typ: Typ) -> None:
        """Initialize the scalar description."""
        self.typ = typ
        self.rows = []
        self.s_diff = mp.mpf(0)
        self.s_rows = 0
        self.mirror_err = {}
        self.dropped = 0
        self.x_dropped = 0
        self.near_max_skipped = 0

    def add(
        self,
        fname: str,
        variant: str | None,
        args: Sequence[float | None],
        **values: Unpack[RowValues],
    ) -> None:
        """Append a row, rounding inputs and padding unused arguments."""
        error, o, scale = values.get("error"), values.get("o"), values.get("scale")
        k, x, group = values.get("k"), values.get("x"), values.get("group")
        a = [None if v is None else self.typ.r(v) for v in args] + [None] * (5 - len(args))
        self.rows.append(
            {
                "function": fname,
                "variant": variant or "-",
                "a": a,
                "error": error or "-",
                "o": o,
                "scale": scale,
                "k": k,
                "x": x,
                "mono": "-",
                "group": group,
            }
        )

    def s_check(
        self, name: str, o: mp.mpf, s: mp.mpf | None, scale: mp.mpf, tol: mp.mpf = S_TOL
    ) -> None:
        """Check independent route S against route O."""
        if s is None:
            return
        d = abs(o - s) / max(abs(o), abs(scale), mp.mpf(10) ** -300)
        if d > tol:
            message = f"{name}: routes O and S differ: {o} {s}"
            raise SystemExit(message)
        if tol == S_TOL:
            self.s_diff = max(self.s_diff, d)
        self.s_rows += 1

    def bad_rows(
        self,
        fname: str,
        variant: str | None,
        argnames: Sequence[str],
        extra: Sequence[tuple[str, float]] = (),
    ) -> None:
        """InvalidInput rows: each argument in order, the others at their defaults."""
        r = self.typ.r
        defaults = [r(DEFAULTS[a]) for a in argnames]
        for i, an in enumerate(argnames):
            for bv in BAD[RULES[an]] + [b for (n, b) in extra if n == an]:
                a = list(defaults)
                a[i] = bv
                self.add(fname, variant, a, error=f"InvalidInput:{an}")

    def value_or_error(self, o: mp.mpf) -> mp.mpf | str | None:
        """Classify an oracle value against normal scalar limits."""
        if o != 0 and abs(o) < self.typ.tiny:
            return None
        if abs(o) > self.typ.max:
            return "NoValue"
        return o

    # ---- forward rows ----------------------------------------------------------------
    def forward(
        self,
        fname: str,
        variant: str | None,
        args: Sequence[float],
        argnames: Sequence[str],
        routes: Routes,
        **options: Unpack[ForwardOptions],
    ) -> None:
        """Compute one forward row at rounded inputs through independent routes."""
        scale = options.get("scale", "rel")
        group = options.get("group")
        s_tol = options.get("s_tol", S_TOL)
        o_fn, s_fn, x_fn = routes.oracle, routes.independent, routes.cross_check
        typ = self.typ
        ar = [typ.r(v) for v in args]
        for an, v in zip(argnames, ar, strict=False):
            if not rule_ok(RULES[an], v):
                self.add(fname, variant, ar, error=f"InvalidInput:{an}")
                return
        am = [mp.mpf(v) for v in ar]
        try:
            o = o_fn(*am)
        except formulas.NoValue:
            self.add(fname, variant, ar, error="NoValue")
            return
        vo = self.value_or_error(o)
        if vo is None:
            self.dropped += 1
            return
        if vo == "NoValue":
            self.add(fname, variant, ar, error="NoValue")
            return
        sc = self._forward_scale(o_fn, am, o, scale)
        if s_fn is not None:
            self.s_check(fname, o, s_fn(*am), sc, s_tol)
        mv = mirror(fname, typ.D, variant, *[typ.D(v) for v in ar])
        if not np.isfinite(mv):
            message = f"{fname} {variant} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(message)
        unit = typ.eps * float(sc)
        e = (
            abs(float(mp.mpf(float(mv)) - o)) / unit
            if unit > 0
            else (0.0 if mv == 0 else float("inf"))
        )
        key = (fname, variant or "-")
        self.mirror_err[key] = max(self.mirror_err.get(key, 0.0), e)
        x = None
        if x_fn is not None:
            xv = x_fn(*ar)
            if (
                xv is not None
                and np.isfinite(xv)
                and abs(xv - float(o)) <= 1e-6 * max(abs(float(o)), float(sc))
            ):
                x = float(xv)
            else:
                self.x_dropped += 1
        self.add(fname, variant, ar, o=o, scale=sc, x=x, group=group)

    @staticmethod
    def _forward_scale(o_fn: Oracle, am: list[mp.mpf], o: mp.mpf, scale: str) -> mp.mpf:
        """Accumulate derivative contributions in argument order."""
        if scale == "rel":
            sc = abs(o)
        else:
            sc = abs(o)
            for i in range(len(am)):
                if am[i] == 0:
                    continue

                def fi(t: mp.mpf, i: int = i) -> mp.mpf:
                    aa = list(am)
                    aa[i] = t
                    return o_fn(*aa)

                with contextlib.suppress(formulas.NoValue):
                    sc += abs(am[i] * mp.diff(fi, am[i]))
        return sc

    # ---- inverse rows ----------------------------------------------------------------
    def inv_scale(self, fwdf: Oracle, o: mp.mpf, v: mp.mpf) -> mp.mpf:
        """Compute inverse conditioning from the first two derivatives."""
        if v == 0:
            return abs(o)
        d1 = mp.diff(fwdf, o)
        cond = None
        if d1 != 0:
            cond = abs(v / d1)
        d2 = mp.diff(fwdf, o, 2)
        if d2 != 0:
            c2 = mp.sqrt(2 * abs(v) / (self.typ.eps * abs(d2)))
            cond = c2 if cond is None else min(cond, c2)
        return abs(o) + (cond if cond is not None else 0)

    def inverse_row(self, fname: str, variant: str | None, tag: str, v: float, c: float) -> None:
        """v, c rounded already. The NTU at which the arrangement has effectiveness v."""
        typ = self.typ
        args = [v, c] if tag != "phase_change" else [v]
        vm, cm = mp.mpf(v), mp.mpf(c)
        ftag = "counterflow" if tag == "phase_change" else tag
        mx = formulas.max_eff(ftag, cm)
        if v != 0 and v < mx and (mx - vm) <= 1024 * typ.eps * mx:
            self.near_max_skipped += 1
            return
        try:
            o = formulas.inverse(ftag, vm, cm)
        except formulas.NoValue:
            self.add(fname, variant, args, error="NoValue")
            return
        if fname == "crossflow_unmixed_ntu" and o > NTU_CU_MAX:
            self.add(fname, variant, args, error="NoValue")
            return

        def fwd(n: mp.mpf) -> mp.mpf:
            return formulas.arrangement_eff(ftag, n, cm)

        scale = self.inv_scale(fwd, o, vm)
        if o != 0:
            res = abs(fwd(o) - vm)
            if res > S_TOL * (abs(vm) + 1):
                message = f"{fname}: residual {res} at {v} {c}"
                raise SystemExit(message)
            s = formulas.inverse_s(ftag, vm, cm)
            if s is None:
                s = formulas.newton_from(fwd, vm, o * (1 + mp.mpf(10) ** -8))
            self.s_check(fname, o, s, scale)
        x = None
        xv = formulas.np_inverse("phase_change" if tag == "phase_change" else tag, v, c)
        if xv is not None and np.isfinite(xv) and abs(xv - float(o)) <= 1e-6 * float(scale):
            x = float(xv)
        else:
            self.x_dropped += 1
        self.add(fname, variant, args, o=o, scale=scale, k=K_INVERSE, x=x)

    def inverse_targets(
        self, tag: str, crs: Sequence[float], ntus: Sequence[float]
    ) -> list[tuple[float, list[float]]]:
        """Build unique rounded inverse targets in grid order."""
        typ = self.typ
        out = []
        for c in crs:
            cr = typ.r(c)
            vals = [
                typ.r(float(formulas.arrangement_eff(tag, mp.mpf(n), mp.mpf(cr)))) for n in ntus
            ]
            vals += [0.0, 1.0]
            mx = float(formulas.max_eff(tag, mp.mpf(cr)))
            if mx < 1:
                vals.append(typ.r(min(1.0, mx * 1.001)))
            seen = []
            for v in vals:
                if v not in seen:
                    seen.append(v)
            out.append((cr, seen))
        return out

    # ---- everything ------------------------------------------------------------------
    def run(self) -> None:
        """Generate and finish all rows in fixture order."""
        self._effectiveness_rows()
        self._remaining_effectiveness_rows()
        self._inverse_rows()
        self._lmtd_rows()
        self._correction_rows()
        self._rating_rows()
        self.finish()

    def _effectiveness_rows(self) -> None:
        """Generate effectiveness fixtures in their original order."""
        typ = self.typ
        # Effectiveness functions of (ntu, cr).
        for fname, tag in EFF_FUNCS.items():
            for c in CR:
                for n in NTU:

                    def o_fn(nn: mp.mpf, cc: mp.mpf, tag: str = tag) -> mp.mpf:
                        return formulas.arrangement_eff(tag, nn, cc)

                    if fname == "crossflow_unmixed_effectiveness" and n > 100:
                        s_eff = None
                    else:

                        def s_eff(nn: mp.mpf, cc: mp.mpf, tag: str = tag) -> mp.mpf:
                            return formulas.arrangement_eff_s(tag, nn, cc)

                    def x_eff(nn: float, cc: float, tag: str = tag) -> float:
                        return formulas.np_eff(tag, nn, cc)

                    self.forward(
                        fname,
                        None,
                        [n, c],
                        ["ntu", "cr"],
                        Routes(o_fn, s_eff, x_eff),
                        group=(fname, typ.r(c)),
                    )
            extra = [("ntu", 2e6)] if fname == "crossflow_unmixed_effectiveness" else []
            self.bad_rows(fname, None, ["ntu", "cr"], extra)

    def _remaining_effectiveness_rows(self) -> None:
        """Generate phase-change, shell and independent quadrature rows."""
        typ = self.typ
        for n in NTU:
            self.forward(
                "phase_change_effectiveness",
                None,
                [n],
                ["ntu"],
                Routes(
                    formulas.pc_eff,
                    formulas.pc_eff_s,
                    lambda nn: formulas.np_eff("phase_change", nn, 0.0),
                ),
                group=("phase_change_effectiveness",),
            )
        self.bad_rows("phase_change_effectiveness", None, ["ntu"])
        for N in SHELLS:
            tag = f"shell_tube_{N}"
            for c in CR:
                for n in NTU:
                    self.forward(
                        "shell_tube_effectiveness",
                        str(N),
                        [n, c],
                        ["ntu", "cr"],
                        Routes(
                            lambda nn, cc, tag=tag: formulas.arrangement_eff(tag, nn, cc),
                            lambda nn, cc, tag=tag: formulas.arrangement_eff_s(tag, nn, cc),
                            lambda nn, cc, tag=tag: formulas.np_eff(tag, nn, cc),
                        ),
                        group=("shell_tube_effectiveness", N, typ.r(c)),
                    )
        self.bad_rows("shell_tube_effectiveness", "1", ["ntu", "cr"])
        self.add("shell_tube_effectiveness", "0", [1.0, 0.5], error="InvalidInput:shell_passes")
        # The 40-digit double integral of the crossflow kernel at a few points (route S, slow).
        for n, c in [(0.1, 0.75), (1.0, 0.5), (3.0, 1.0)]:
            o = formulas.cu_eff(mp.mpf(typ.r(n)), mp.mpf(typ.r(c)))
            self.s_check(
                "crossflow_unmixed_effectiveness",
                o,
                formulas.cu_eff_quad(typ.r(n), typ.r(c)),
                o,
                S_TOL_QUAD40,
            )

    def _inverse_rows(self) -> None:
        """Generate inverse fixtures in their original order."""
        # Inverse functions.
        for fname, tag in INV_FUNCS.items():
            if fname == "crossflow_unmixed_ntu":
                targets = self.inverse_targets(tag, CU_INV_CR, CU_INV_NTU)
            else:
                targets = self.inverse_targets(tag, CR, INV_NTU)
            for cr, vals in targets:
                for v in vals:
                    self.inverse_row(fname, None, tag, v, cr)
            self.bad_rows(fname, None, ["effectiveness", "cr"])
        for _cr, vals in self.inverse_targets("counterflow", [0.0], INV_NTU):
            for v in vals:
                self.inverse_row("phase_change_ntu", None, "phase_change", v, 0.0)
        self.bad_rows("phase_change_ntu", None, ["effectiveness"])
        for N in SHELLS:
            tag = f"shell_tube_{N}"
            for cr, vals in self.inverse_targets(tag, CR, INV_NTU):
                for v in vals:
                    self.inverse_row("shell_tube_ntu", str(N), tag, v, cr)
        self.bad_rows("shell_tube_ntu", "1", ["effectiveness", "cr"])
        self.add("shell_tube_ntu", "0", [0.5, 0.5], error="InvalidInput:shell_passes")

    def _lmtd_rows(self) -> None:
        """Generate lmtd fixtures in their original order."""
        # LMTD.
        for a in LM_A:
            for q in LM_RATIO:
                for pair in ([a, a * q], [a * q, a]):
                    self.forward(
                        "log_mean_temperature_difference",
                        None,
                        pair,
                        ["dt_a", "dt_b"],
                        Routes(formulas.lmtd, formulas.lmtd_s, formulas.np_lmtd),
                    )
        self.forward(
            "log_mean_temperature_difference",
            None,
            [1e-300, 1e300],
            ["dt_a", "dt_b"],
            Routes(formulas.lmtd, formulas.lmtd_s, formulas.np_lmtd),
        )
        self.bad_rows("log_mean_temperature_difference", None, ["dt_a", "dt_b"])
        tnames = ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"]
        for fname, cases, fo in [
            ("counterflow_lmtd", CF_LMTD, formulas.cf_lmtd),
            ("parallel_flow_lmtd", PF_LMTD, formulas.pf_lmtd),
        ]:
            for case in cases:

                def s_fn(
                    thi: mp.mpf, tho: mp.mpf, tci: mp.mpf, tco: mp.mpf, fo: Oracle = fo
                ) -> mp.mpf | None:
                    a, b = (
                        (thi - tco, tho - tci) if fo is formulas.cf_lmtd else (thi - tci, tho - tco)
                    )
                    return formulas.lmtd_s(a, b)

                def x_fn(
                    thi: mp.mpf, tho: mp.mpf, tci: mp.mpf, tco: mp.mpf, fo: Oracle = fo
                ) -> float | None:
                    a, b = (
                        (thi - tco, tho - tci) if fo is formulas.cf_lmtd else (thi - tci, tho - tco)
                    )
                    return formulas.np_lmtd(a, b)

                self.forward(fname, None, list(case), tnames, Routes(fo, s_fn, x_fn), scale="mixed")
            self.bad_rows(fname, None, tnames)

    def _correction_rows(self) -> None:
        """Generate correction fixtures in their original order."""
        typ = self.typ
        # Correction factor and the P limit.
        for N in SHELLS:
            for r in F_R:
                rr = typ.r(r)
                pmax = float(formulas.max_p(mp.mpf(rr), N))
                for f in F_P:
                    p = min(pmax * f, 1.0) if f <= 1 else pmax * f
                    self.forward(
                        "shell_tube_correction_factor",
                        str(N),
                        [p, rr],
                        ["p", "r"],
                        Routes(
                            lambda pp, r_, N=N: formulas.f_factor(pp, r_, N),
                            lambda pp, r_, N=N: formulas.f_factor_s(pp, r_, N),
                            lambda pp, r_, N=N: formulas.np_f_factor(pp, r_, N),
                        ),
                        scale="mixed",
                    )
            for r in MAXP_R:
                self.forward(
                    "shell_tube_max_p",
                    str(N),
                    [r],
                    ["r"],
                    Routes(
                        lambda r_, N=N: formulas.max_p(r_, N),
                        lambda r_, N=N: formulas.max_p_s(r_, N),
                        lambda r_, N=N: formulas.np_max_p(r_, N),
                    ),
                )
        self.bad_rows("shell_tube_correction_factor", "1", ["p", "r"])
        self.add("shell_tube_correction_factor", "0", [0.3, 0.5], error="InvalidInput:shell_passes")
        self.bad_rows("shell_tube_max_p", "1", ["r"])
        self.add("shell_tube_max_p", "0", [0.5], error="InvalidInput:shell_passes")

    def _rating_rows(self) -> None:
        """Generate rating fixtures in their original order."""
        typ = self.typ
        # The dispatcher and the rating.
        for tag in TAGS:
            for c in DISPATCH_CR:
                for n in DISPATCH_NTU:
                    self.forward(
                        "effectiveness",
                        tag,
                        [n, c],
                        ["ntu", "cr"],
                        Routes(
                            lambda nn, cc, tag=tag: formulas.arrangement_eff(tag, nn, cc),
                            lambda nn, cc, tag=tag: formulas.arrangement_eff_s(tag, nn, cc),
                            lambda nn, cc, tag=tag: formulas.np_eff(tag, nn, cc),
                        ),
                    )
            for case in RATE_CASES:
                for field in FIELDS:
                    self.forward(
                        "rate",
                        f"{tag}/{field}",
                        list(case),
                        ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua"],
                        Routes(
                            lambda *a, tag=tag, field=field: (formulas.rate(tag, *a) or {})[field],
                            lambda *a, tag=tag, field=field: _independent_rate_field(tag, field, a),
                            lambda *a, tag=tag, field=field: formulas.np_rate(tag, *a)[field],
                        ),
                        scale="mixed",
                    )
        self.bad_rows("effectiveness", "counterflow", ["ntu", "cr"])
        self.add("effectiveness", "shell_tube_0", [1.0, 0.5], error="InvalidInput:shell_passes")
        self.add("effectiveness", "crossflow_unmixed", [2e6, 0.5], error="InvalidInput:ntu")
        rnames = ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua"]
        self.bad_rows("rate", "counterflow/duty", rnames)
        r = typ.r
        self.add(
            "rate",
            "counterflow/duty",
            [r(20.0), r(100.0), r(2.0), r(1.0), r(1.5)],
            error="InvalidInput:t_cold_in",
        )
        self.add(
            "rate",
            "shell_tube_0/duty",
            [r(100.0), r(20.0), r(2.0), r(1.0), r(1.5)],
            error="InvalidInput:shell_passes",
        )
        self.add(
            "rate",
            "crossflow_unmixed/duty",
            [r(100.0), r(20.0), r(2.0), r(1.0), r(3e6)],
            error="InvalidInput:ntu",
        )

    def finish(self) -> None:
        """Assign mirror tolerances and mark monotonic groups."""
        for row in self.rows:
            if row["o"] is not None and row["k"] is None:
                e = self.mirror_err[(row["function"], row["variant"])]
                k = 16
                while k < 4 * e:
                    k *= 2
                row["k"] = k
        groups = {}
        for row in self.rows:
            if row["group"] is not None and row["o"] is not None:
                groups.setdefault(row["group"], []).append(row)
        for rs in groups.values():
            vals = [row["o"] for row in rs]
            if (
                len(vals) >= 3
                and vals[-1] > vals[0]
                and all(b >= a for a, b in itertools.pairwise(vals))
            ):
                for row in rs:
                    row["mono"] = "up"


def header(typ: Typ, gen: Gen, n_rows: int, args: argparse.Namespace) -> list[str]:
    """Build the fixture provenance and validation header."""
    dens = (
        [
            (
                f"# density: {args.density} (every grid and sampled row count has "
                f"{args.density} times the points of the "
                "default fixtures; the tolerance rules are the same)"
            )
        ]
        if args.density > 1
        else []
    )
    worst = {}
    for (name, variant), e in gen.mirror_err.items():
        if e > worst.get(name, (0, None))[0]:
            worst[name] = (e, variant)
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
            f"python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}; date {args.date}"
        ),
        (
            f"# file: {'f32' if typ.f32 else 'f64'} values of every function of the plan; "
            f"{n_rows} rows"
        ),
        (
            "# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 "
            "file are rounded to f32 and the oracle is "
            "computed at the rounded inputs; an oracle value is the nearest "
            "binary64 value; route O: mpmath 1.3.0 at 70 digits"
        ),
        (
            "# columns: function variant a1 .. a5: variant is '-', the shell "
            "pass count (shell_tube_*), the arrangement "
            "(effectiveness) or arrangement/field (rate); a1 .. a5 are the "
            "numeric arguments in the order of the signature "
            "('-': none)"
        ),
        (
            "# error: '-' (a value), NoValue (the function must return "
            "Error::NoValue) or InvalidInput:<name> (Error::InvalidInput "
            "with that name); o: the oracle value ('-' for an error row); o_dec: 30 digits"
        ),
        (
            "# route O check: |y - o| <= k * eps * scale. scale: |o| for most "
            "functions; |o| + sum of |a * d o / d a| over the "
            "arguments a for counterflow_lmtd, parallel_flow_lmtd, "
            "shell_tube_correction_factor and rate (the rounding of an "
            "input); for an inverse function (a root) |o| + min(|v / v'|, sqrt(2 "
            "|v| / (eps |v''|))) with v the effectiveness and "
            "v', v'' the derivatives of the forward function at o (|o| when v = 0)"
        ),
        (
            "# k: forward functions: the smallest power of two >= 4 * (largest "
            "error of the float mirror of the stated method "
            "in this type, tools/oracle/mirror.py, in units of eps * scale) per "
            "function and variant, at least 16; inverse "
            f"functions: {K_INVERSE} (not measured)"
        ),
        (
            "# x (route X): numpy float64 of the textbook form "
            "(scipy.special.gammainc for the crossflow series, "
            "scipy.optimize.brentq for crossflow_unmixed_ntu); '-': none, or "
            "dropped (farther than 1e-6 * scale from o); "
            "check |y - x| <= k * eps * scale + |x - o|"
        ),
        (
            "# mono (route P): up when the oracle does not fall with the NTU "
            "over the value rows of the function, variant and "
            "cr (and rises from the first to the last row); check: no step down "
            "larger than 2 * k * eps * scale"
        ),
        (
            f"# largest relative difference of routes O and S: {mp.nstr(gen.s_diff, 3)} "
            f"over {gen.s_rows} rows with a route S "
            "value (the 40-digit double integral of the crossflow kernel: within 1e-30)"
        ),
        "# largest error of the float mirror per function (units of eps * scale; variant): "
        + ", ".join(f"{n} {e:.1f} ({v})" for n, (e, v) in sorted(worst.items())),
        (
            f"# rows not written: value below the smallest normal value of the type: "
            f"{gen.dropped}; inverse rows within "
            f"1024 eps of the largest effectiveness: {gen.near_max_skipped}; "
            f"x values dropped: {gen.x_dropped}"
        ),
        *dens,
    ]


def write(typ: Typ, args: argparse.Namespace) -> tuple[str, int]:
    """Generate and write one scalar fixture file."""
    gen = Gen(typ)
    gen.run()
    out = []
    for row in gen.rows:
        o = row["o"]
        out.append(
            "\t".join(
                [row["function"], row["variant"]]
                + [text(a) for a in row["a"]]
                + [
                    row["error"],
                    "-" if o is None else repr(float(o)),
                    "-" if o is None else mp.nstr(o, 30),
                    "-" if o is None else repr(float(row["scale"])),
                    "-" if o is None else str(row["k"]),
                    text(row["x"]),
                    row["mono"],
                ]
            )
        )
    name = "values_f32.tsv" if typ.f32 else "values.tsv"
    lines = [*header(typ, gen, len(out), args), "\t".join(COLUMNS), *out]
    (args.fix / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(
        f"{name}: {len(out)} rows; O-S {mp.nstr(gen.s_diff, 3)}; dropped {gen.dropped}; "
        f"near max {gen.near_max_skipped}; x dropped {gen.x_dropped}"
    )
    return name, len(out)


def main() -> None:
    """Parse generation options and write fixtures and their manifest."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    p.add_argument("--density", type=int, default=1, help="K times the grid points (default 1)")
    p.add_argument("--out", help="folder for the output when K > 1 (required then)")
    args = p.parse_args()
    if args.density < 1:
        p.error("--density must be at least 1")
    if args.density > 1:
        if not args.out:
            p.error("--out is required when --density is above 1")
        args.fix = pathlib.Path(args.out).resolve()
        if args.fix == FIX.resolve():
            p.error("--out must not be tests/fixtures/")
        apply_density(args.density)
    elif args.out:
        p.error("--out is only for --density above 1")
    else:
        args.fix = FIX
    args.fix.mkdir(parents=True, exist_ok=True)
    files = [write(Typ(np.float64), args), write(Typ(np.float32), args)]
    if args.density > 1:
        return
    sources = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
    m = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = "
            "data rows (0 for a source file). "
            "Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py."
        )
    ]
    for name, n in files:
        m.append(
            f"{hashlib.sha256((FIX / name).read_bytes()).hexdigest()}  {n}  tests/fixtures/{name}"
        )
    m.extend(f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in sources)
    (FIX / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
