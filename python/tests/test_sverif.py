# Copyright (c) 2026 Kevin J. Rice
"""Independent checks of the Python surface and its named error mapping."""

import ast
import ctypes
import inspect
import sys
from pathlib import Path

import pyrmathhthx as hx
import pytest
from pyrmathhthx import _errors, _functions, _native


def test_public_functions_match_stub() -> None:
    """Given PUBLIC, when the stub is parsed, then every twin has its call signature."""
    tree = ast.parse(Path(_functions.__file__).with_name("__init__.pyi").read_text())
    declarations: dict[str, list[ast.FunctionDef]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            declarations.setdefault(node.name, []).append(node)
    for name, function in _functions.PUBLIC.items():
        assert name in declarations, f"missing stub: {name}"
        signature = inspect.signature(function)
        expected = list(signature.parameters)
        for declaration in declarations[name]:
            assert not declaration.args.posonlyargs
            assert not declaration.args.kwonlyargs
            assert declaration.args.vararg is None
            assert declaration.args.kwarg is None
            assert [arg.arg for arg in declaration.args.args] == expected, name
            defaults = [ast.literal_eval(value) for value in declaration.args.defaults]
            actual = [
                param.default
                for param in signature.parameters.values()
                if param.default is not inspect.Parameter.empty
            ]
            assert defaults == actual, name
    # Stub functions outside PUBLIC belong to the explicitly separate number forms.
    extras = set(declarations) - _functions.PUBLIC.keys()
    assert all(name.endswith(("_u", "_ratio")) for name in extras), extras


@pytest.mark.parametrize(
    ("status", "expected"),
    [
        (257, _errors.InvalidInputError),
        (2, _errors.NoValueError),
        (3, _errors.NoConvergenceError),
        (4, _errors.NullPointerError),
        (5, _errors.PanicError),
        (6, _errors.UnknownError),
    ],
)
def test_status_raises_named_class(status: int, expected: type[_errors.HtHxError]) -> None:
    """Given each ABI status, when checked, then its explicit named subclass is raised."""
    detail = _native.ErrorDetail(code=status, field=b"ntu", reason=b"test status")
    with pytest.raises(expected) as caught:
        _errors.check(status, detail)
    assert type(caught.value) is expected
    assert caught.value.status == status
    assert caught.value.name == "ntu"
    assert caught.value.reason == "test status"
    assert isinstance(caught.value, _errors.HtHxError)


def test_reachable_statuses_from_native_calls() -> None:
    """Given invalid, impossible and null-output calls, then their named classes occur."""
    with pytest.raises(_errors.InvalidInputError) as invalid:
        hx.counterflow_effectiveness(float("nan"), 0.5)
    assert invalid.value.name == "ntu"
    with pytest.raises(_errors.NoValueError):
        hx.counterflow_ntu(1.0, 0.5)
    with pytest.raises(_errors.NoConvergenceError):
        hx.crossflow_unmixed_ntu(sys.float_info.min, 0.5)
    detail = _native.ErrorDetail()
    code = _native.load().rm_hx_counterflow_effectiveness(1.0, 0.5, None, ctypes.byref(detail))
    with pytest.raises(_errors.NullPointerError):
        _errors.check(code, detail)
    _errors.check(0, _native.ErrorDetail())
