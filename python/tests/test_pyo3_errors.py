# Copyright (c) 2026 Kevin J. Rice
"""The exception classes of pyrmhthx._native_pyo3 match those of the ctypes layer."""

import importlib.util
import os
import sys

from types import ModuleType

import pytest
from pyrmhthx import _errors
from pyrmhthx._native import ErrorDetail

NAMES = (
    "HtHxError",
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
# A core error of each variant, the argument names in C order, and the status code expected.
CASES = (
    ("invalid_input", [], 1),
    ("invalid_input", ["ntu"], 1 + 256),
    ("invalid_input", ["cr", "ntu"], 1 + 512),
    ("no_value", ["ntu"], 2),
    ("no_convergence", ["ntu"], 3),
)


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the built module under the name pyrmhthx._native_pyo3."""
    path = os.environ.get("RICEMATH_HT_HX_PYO3")
    if not path:
        pytest.skip("RICEMATH_HT_HX_PYO3 names no built pyo3 module")
    name = "pyrmhthx._native_pyo3"
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def detail_of(status: int, name: bytes = b"", reason: bytes = b"") -> ErrorDetail:
    """Make the C detail struct of a fault of this crate (no number is set)."""
    return ErrorDetail(code=status, field=name, reason=reason)


@pytest.mark.parametrize("name", NAMES)
def test_class_names_and_bases(native: ModuleType, name: str) -> None:
    """Each class has the same name, base names and builtin bases."""
    ours, theirs = getattr(native, name), getattr(_errors, name)
    assert ours.__name__ == theirs.__name__
    assert ours.__module__ == "pyrmhthx._native_pyo3"
    assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
    for base in theirs.__bases__:
        if base.__module__ == "builtins":
            assert base in ours.__bases__
    for base in (Exception, ValueError, ArithmeticError):
        assert issubclass(ours, base) == issubclass(theirs, base)


def test_status_numbers(native: ModuleType) -> None:
    """The kind numbers of the classes and the positioned limit are equal."""
    assert native.POSITIONED == _errors.POSITIONED
    assert {k: v.__name__ for k, v in native.KINDS.items()} == {
        k: v.__name__ for k, v in _errors.KINDS.items()
    }


@pytest.mark.parametrize("status", [1, 2, 3, 4, 5, 6, 7, 1 + 256, 2 + 768])
def test_fields(native: ModuleType, status: int) -> None:
    """An instance has the same fields with the same values for the same fault."""
    ours = native.HtHxError(status, "ntu", "must be finite")
    theirs = _errors.HtHxError(status, detail_of(status, b"ntu", b"must be finite"))
    assert vars(ours) == vars(theirs)
    assert str(ours) == str(theirs)


@pytest.mark.parametrize(("variant", "inputs", "status"), CASES)
def test_rust_error_raises_ctypes_class(
    native: ModuleType, variant: str, inputs: list[str], status: int
) -> None:
    """A Rust error raises the class that the ctypes layer raises for the same C status."""
    with pytest.raises(native.HtHxError) as ours:
        native._raise_error(variant, inputs)  # noqa: SLF001 - the test hook
    assert ours.value.status == status
    with pytest.raises(_errors.HtHxError) as theirs:
        _errors.check(status, detail_of(status))
    assert type(ours.value).__name__ == type(theirs.value).__name__
    assert type(ours.value) is getattr(native, type(theirs.value).__name__)


@pytest.mark.parametrize("status", range(1, 8))
def test_kind_table_matches_check(native: ModuleType, status: int) -> None:
    """For every kind the class lookup of the module equals the class of `check`."""
    ours = native.KINDS.get(status & 255, native.UnknownError)
    with pytest.raises(_errors.HtHxError) as theirs:
        _errors.check(status, detail_of(status))
    assert ours.__name__ == type(theirs.value).__name__


def test_unknown_variant(native: ModuleType) -> None:
    """The test hook refuses a variant that it does not know."""
    with pytest.raises(ValueError, match="unknown variant"):
        native._raise_error("other", [])  # noqa: SLF001 - the test hook
