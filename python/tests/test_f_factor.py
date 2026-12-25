# Copyright (c) 2026 Kevin J. Rice
"""F, J, X, J2 and both-mixed F correction factors against the generator reference files."""

import math
import struct
from pathlib import Path

import pyrmathhthx as hx
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
F64_EPS = 2.0**-52
F32_EPS = 2.0**-23


def _rows(name: str) -> list[list[str]]:
    lines = (DATA / name).read_text(encoding="ascii").splitlines()
    return [
        line.split("\t") for line in lines if not line.startswith("#") and line[:8] != "function"
    ]


def _bound(name: str, o: float, k: float, *, single: bool) -> float | None:
    """Return the bound that tests/shell_f_h.rs and tests/shell_j_x.rs use; None skips the row."""
    if single:
        if name == "shell_j2_p":
            return None if k > 2000 else 2e-3 * max(abs(o), 1e-2)
        return 1e-3 * max(abs(o), 1e-6) if name.endswith("_p") else None
    return k * F64_EPS * max(abs(o), 1e-3 if name == "shell_j2_p" else 0.0)


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("file", ["shell_f_h.tsv", "shell_j_x.tsv"])
def test_shell_rows_agree_with_reference(file: str, *, single: bool) -> None:
    """Given the ODE reference rows, when each shell function runs, then it is within bound."""
    count = 0
    for name, a1, a2, o, k in _rows(file):
        bound = _bound(name, float(o), float(k), single=single)
        if bound is None:
            continue
        got = getattr(hx, name + ("_f32" if single else ""))(float(a1), float(a2))
        assert abs(got - float(o)) <= bound, f"{name} {a1} {a2}: {got} vs {o}"
        count += 1
    assert count > 50


@pytest.mark.parametrize("single", [False, True])
def test_both_mixed_f_rows_agree_with_reference(*, single: bool) -> None:
    """Given both-mixed F rows, when the function runs, then value or named error matches."""
    eps = F32_EPS if single else F64_EPS
    count = 0
    for _name, _variant, p, r, error, o, _dec in _rows(
        "both_mixed_f_f32.tsv" if single else "both_mixed_f.tsv"
    ):
        call = (
            hx.crossflow_both_mixed_correction_factor_f32
            if single
            else hx.crossflow_both_mixed_correction_factor
        )
        arguments = (float(p), float(r))
        if single:
            arguments = tuple(struct.unpack("<f", struct.pack("<f", x))[0] for x in arguments)
        if error == "-":
            got = call(*arguments)
            assert abs(got - float(o)) <= 4096.0 * eps * float(o), f"{p} {r}: {got}"
            assert got <= 1.0 + 4.0 * eps
        elif error == "NoValue":
            with pytest.raises(hx.NoValueError):
                call(*arguments)
        else:
            with pytest.raises(hx.InvalidInputError):
                call(*arguments)
        count += 1
    assert count >= 20


def test_named_errors() -> None:
    """Given bad input or a P at the peak, when called, then InvalidInput or NoValue is raised."""
    with pytest.raises(hx.InvalidInputError):
        hx.shell_f_p(-1.0, 0.5)
    with pytest.raises(hx.NoValueError):
        hx.shell_f_ntu1(1.0, 0.5)
    assert math.isclose(hx.shell_f_p(1.0, 0.0), hx.counterflow_effectiveness(1.0, 0.0))
