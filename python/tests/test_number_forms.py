# Copyright (c) 2026 Kevin J. Rice
"""The ratio and integer forms: coverage of docs/number-forms.tsv, values and edge cases."""

import inspect
import math
from fractions import Fraction
from pathlib import Path

import pyrmathhthx as hx
import pytest
from pyrmathhthx import _errors, _native, _number_kinds, number_forms
from pyrmathhthx._number_kinds import _prototype

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


def _rows() -> list[dict[str, str]]:
    lines = (ROOT / "docs/number-forms.tsv").read_text(encoding="utf-8").splitlines()
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"), strict=False)) for line in lines[1:]]


def test_every_form_of_the_table_is_here_or_explained() -> None:
    """Given a form in docs/number-forms.tsv, when checked, then it exists or its page says why."""
    for row in _rows():
        name = row["function"]
        if row["f32"] == "native":
            assert hasattr(hx, f"{name}_f32") or f"`{name}`" in README, name
        for form, column in (("ratio", "ratio"), ("i64", "integer")):
            if row[column] != "-" and hasattr(number_forms, f"{name}_{form}"):
                continue
            assert f"{name}_{form}" in number_forms.LEFT_OUT, (name, form)
            assert f"`{name}`" in README, f"the page does not name {name}"


def test_ratio_form_matches_the_plain_function() -> None:
    """Given a ratio form with int or Fraction input, when called, then it matches the plain one."""
    assert number_forms.counterflow_effectiveness_ratio(
        Fraction(1, 2), Fraction(1, 4)
    ) == pytest.approx(hx.counterflow_effectiveness(0.5, 0.25), rel=1e-15)
    assert number_forms.counterflow_effectiveness_i64(1, 0) == pytest.approx(
        hx.counterflow_effectiveness(1.0, 0.0), rel=1e-15
    )


def test_each_function_with_each_form() -> None:
    """Given exact example inputs, when each form is called, then it matches the plain form."""
    hits = 0
    for name in number_forms.FORMS:
        base, form = name.rsplit("_", 1)
        function = getattr(number_forms, name)
        parameters = inspect.signature(function).parameters
        arity = len(parameters)
        if base in {"effectiveness", "rate", "ntu", "size_ua", "correction_factor"}:
            continue
        if "shell_passes" in parameters or base.startswith("series"):
            continue
        args = (Fraction(1, 2),) * arity if form == "ratio" else (1,) * arity
        try:
            got = function(*args)
        except hx.HtHxError:
            continue  # the input is outside the range of this function
        plain = getattr(hx, base)(*(float(a) for a in args))
        if isinstance(got, Fraction):
            got = float(got)
        assert got == pytest.approx(plain, rel=1e-14, abs=1e-14), name
        hits += 1
    assert hits > 20


def test_int_beside_float_must_be_exact() -> None:
    """Given 2**53 + 1 beside a float, when called, then the result is an error."""
    with pytest.raises(OverflowError):
        number_forms.counterflow_effectiveness_ratio(2**53 + 1, 0.5)
    assert number_forms.counterflow_effectiveness_ratio(2**53, 0.5) == hx.counterflow_effectiveness(
        float(2**53), 0.5
    )


def test_two_to_the_53_plus_one_alone_is_an_error() -> None:
    """Given 2**53 + 1 alone, when a rounded form gets it, then the library answers an error."""
    with pytest.raises(hx.InvalidInputError):
        number_forms.phase_change_effectiveness_i64(2**53 + 1)
    with pytest.raises(hx.InvalidInputError):
        number_forms.phase_change_effectiveness_ratio(2**53 + 1)
    assert math.isfinite(number_forms.phase_change_effectiveness_i64(2**53))
    with pytest.raises(OverflowError):
        number_forms.phase_change_effectiveness_i64(2**63)


def test_bool_is_refused() -> None:
    """Given a bool, when a form gets it, then TypeError."""
    with pytest.raises(TypeError):
        number_forms.phase_change_effectiveness_i64(ntu=True)
    with pytest.raises(TypeError):
        number_forms.phase_change_effectiveness_ratio(ntu=True)


def test_denominator_zero_is_an_error() -> None:
    """Given a ratio with denominator 0, when the C function gets it, then InvalidInputError."""
    raw = _prototype("rm_hx_phase_change_effectiveness_ratio", "x", "d")
    function, result = raw
    del result
    slot = _native.ctypes.c_double()
    detail = _native.ErrorDetail()
    bad = _number_kinds.RatioC(1, 0)
    status = function(bad, _native.ctypes.byref(slot), _native.ctypes.byref(detail))
    with pytest.raises(hx.InvalidInputError):
        _errors.check(status, detail)


def test_value_above_the_range_of_f32() -> None:
    """Given 1e39, when the f32 form gets it, then it is an error and the f64 form is not."""
    with pytest.raises(hx.HtHxError):
        hx.phase_change_effectiveness_f32(1e39)
    assert math.isfinite(hx.phase_change_effectiveness(1e39))


def test_exact_result_is_a_fraction() -> None:
    """Given a function with an exact form, when called with ratios, then a Fraction returns."""
    value = number_forms.shell_f_correction_factor_ratio(Fraction(1, 2), 1)
    assert isinstance(value, Fraction)


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("counterflow_temperatures_at", (100, 20, 2, 3, 4, 1)),
        ("parallel_flow_temperatures_at", (100, 20, 2, 3, 4, 1)),
        ("rate", (hx.Arrangement.COUNTERFLOW, 100, 20, 2, 3, 4)),
        ("size_ua", (hx.Arrangement.COUNTERFLOW, 100, 20, 2, 3, 10)),
    ],
)
@pytest.mark.parametrize("form", ["ratio", "i64"])
def test_large_signatures_preserve_positional_keyword_and_default_calls(
    name: str, args: tuple, form: str
) -> None:
    """Given a large signature, when either call style is used, then the result is unchanged."""
    function = getattr(number_forms, f"{name}_{form}")
    signature = inspect.signature(function)
    expected = getattr(hx, name)(*args)
    positional = function(*args)
    keywords = dict(zip(signature.parameters, args, strict=False))
    assert function(**keywords) == positional
    if name == "rate":
        assert positional == expected
    else:
        assert positional == pytest.approx(expected)
    with pytest.raises(TypeError):
        function(*args, unknown=1)
    with pytest.raises(TypeError):
        function()
