# Copyright (c) 2026 Kevin J. Rice
"""The functions of pyrmathhthx._native_pyo3 match the public functions of the ctypes layer."""

import ast
import importlib.util
import inspect
import math
import os
import re
import subprocess
import sys
from collections.abc import Callable
from itertools import starmap
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathhthx import _errors, _functions
from pyrmathhthx._functions import FUNCTIONS, PUBLIC, Arrangement

NAME = "pyrmathhthx._native_pyo3"
PYTHON = Path(__file__).resolve().parents[1]
PYO3 = PYTHON / "pyo3"


def _load(path: str) -> ModuleType:
    """Load the built module under its package name, once per process."""
    loaded = sys.modules.get(NAME)
    if loaded is not None and getattr(loaded, "__file__", None) == path:
        return loaded
    spec = importlib.util.spec_from_file_location(NAME, path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[NAME] = module
    spec.loader.exec_module(module)
    return module


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Return the built pyo3 module; skip when the gate built none."""
    path = os.environ.get("RICEMATH_HT_HX_PYO3")
    if not path:
        pytest.skip("RICEMATH_HT_HX_PYO3 names no built pyo3 module")
    return _load(path)


def _shape(function: Callable[..., object]) -> list[tuple[str, object]]:
    """Parameter names, in order, with their defaults."""
    return [(p.name, p.default) for p in inspect.signature(function).parameters.values()]


def _outcome(
    function: Callable[..., object], args: list[object], errors: tuple[type[Exception], ...]
) -> object:
    """Return the result of a call, or the class name and status of its error."""
    try:
        return ("value", function(*args))
    except (ArithmeticError, TypeError, ValueError, *errors) as e:
        return ("error", type(e).__name__, getattr(e, "status", None))


def _arguments(name: str, value: float, arrangement: int) -> list[object]:
    """Arguments for each parameter: the arrangement code, a count of 1 or the float `value`."""
    out: list[object] = []
    for p in inspect.signature(PUBLIC[name]).parameters.values():
        if p.annotation is Arrangement:
            out.append(arrangement)
        elif p.annotation is int:
            out.append(1)
        else:
            out.append(value)
    return out


def _same(ours: object, theirs: object) -> bool:
    """Equal outcomes; NaN equals NaN, and a Rating equals a Rating with the same fields."""
    if isinstance(theirs, _functions.Rating):
        ours = (ours.duty, ours.t_hot_out, ours.t_cold_out)  # type: ignore[attr-defined]
        theirs = (theirs.duty, theirs.t_hot_out, theirs.t_cold_out)
    if isinstance(theirs, tuple):
        return (
            isinstance(ours, tuple)
            and len(ours) == len(theirs)
            and all(starmap(_same, zip(ours, theirs, strict=True)))
        )
    if isinstance(theirs, float) and math.isnan(theirs):
        return isinstance(ours, float) and math.isnan(ours)
    return ours == theirs


@pytest.mark.parametrize("name", sorted(PUBLIC))
def test_same_signature(native: ModuleType, name: str) -> None:
    """Each public name exists in both with the same parameter names, order and defaults."""
    assert _shape(getattr(native, name)) == _shape(PUBLIC[name])


@pytest.mark.parametrize(("name", "params"), FUNCTIONS)
def test_both_precisions(native: ModuleType, name: str, params: str) -> None:
    """Each function has its f64 form and its `_f32` form, with the parameters of the table."""
    for form in (name, name + "_f32"):
        names = [n for n, _ in _shape(getattr(native, form))]
        assert names[: len(params.split())] == params.split()


@pytest.mark.parametrize("name", sorted(PUBLIC))
@pytest.mark.parametrize(
    ("value", "arrangement"),
    [(math.nan, 0), (-1.0, 0), (0.5, 0), (0.5, 2), (0.5, 6), (2.0, 3), (0.5, 9), (math.inf, 1)],
)
def test_same_result_and_error_class(
    native: ModuleType, name: str, value: float, arrangement: int
) -> None:
    """For valid and invalid input the result, or the error class and status, are equal."""
    args = _arguments(name, value, arrangement)
    errors = (native.HtHxError, _errors.HtHxError)
    ours = _outcome(getattr(native, name), args, errors)
    theirs = _outcome(PUBLIC[name], args, errors)
    assert _same(ours, theirs), (ours, theirs)


def test_error_classes_are_raised(native: ModuleType) -> None:
    """A C error status raises the module class of the same name as the ctypes class."""
    with pytest.raises(native.InvalidInputError) as ours:
        native.counterflow_effectiveness(-1.0, 0.5)
    with pytest.raises(_functions.check.__globals__["KINDS"][1]) as theirs:
        PUBLIC["counterflow_effectiveness"](-1.0, 0.5)
    assert ours.value.status == theirs.value.status


def test_keywords_and_default(native: ModuleType) -> None:
    """Keywords and the `shell_passes` default give the ctypes results."""
    for name in ("effectiveness", "effectiveness_f32"):
        kwargs = {"arrangement": Arrangement.SHELL_TUBE, "cr": 0.5, "ntu": 1.0}
        assert getattr(native, name)(**kwargs) == PUBLIC[name](**kwargs)
        kwargs["shell_passes"] = 2
        assert getattr(native, name)(**kwargs) == PUBLIC[name](**kwargs)
    rating = native.rate(Arrangement.COUNTERFLOW, 400.0, 300.0, 2.0, 1.0, 1.5)
    assert isinstance(rating, native.Rating)
    assert _same(rating, PUBLIC["rate"](Arrangement.COUNTERFLOW, 400.0, 300.0, 2.0, 1.0, 1.5))


def test_no_slice_input() -> None:
    """No public function of the ctypes layer takes a slice, so no buffer input is needed."""
    for name, function in PUBLIC.items():
        for p in inspect.signature(function).parameters.values():
            assert p.annotation in {float, int, Arrangement}, (name, p.name)


def test_no_unsafe_and_no_numpy() -> None:
    """The pyo3 sources have no `unsafe` block, and Cargo.toml has no numpy crate."""
    for path in sorted((PYO3 / "src").rglob("*.rs")):
        assert not re.search(r"\bunsafe\s*\{", path.read_text()), path
    manifest = (PYO3 / "Cargo.toml").read_text()
    assert not re.search(r"^\s*numpy\s*=", manifest, re.MULTILINE)


def _run(code: str) -> str:
    """Run `code` in a new interpreter with the package on the path; return its output."""
    env = os.environ | {"PYTHONPATH": str(PYTHON), "PYTHONDONTWRITEBYTECODE": "1"}
    done = subprocess.run(
        [sys.executable, "-"], input=code, env=env, capture_output=True, text=True, check=True
    )
    return done.stdout.strip()


def test_import_prefers_pyo3(native: ModuleType) -> None:
    """With the pyo3 module importable, the public names come from it."""
    code = (
        "import importlib.util, sys\n"
        f"s = importlib.util.spec_from_file_location({NAME!r}, {native.__file__!r})\n"
        "m = importlib.util.module_from_spec(s); sys.modules[s.name] = m; s.loader.exec_module(m)\n"
        "import pyrmathhthx\n"
        "from pyrmathhthx._functions import PUBLIC\n"
        "names = [*PUBLIC, 'HtHxError', 'InvalidInputError', 'Rating', 'Arrangement']\n"
        "print(all(getattr(pyrmathhthx, n) is getattr(m, n) for n in names))\n"
    )
    assert _run(code) == "True"


def test_import_falls_back_to_ctypes() -> None:
    """Without the pyo3 module, the public names come from the ctypes layer."""
    code = (
        "import sys\n"
        f"sys.modules[{NAME!r}] = None\n"
        "import pyrmathhthx\n"
        "from pyrmathhthx import _errors\n"
        "from pyrmathhthx._functions import PUBLIC\n"
        "print(all(getattr(pyrmathhthx, n).__module__ == 'pyrmathhthx' for n in PUBLIC),"
        " pyrmathhthx.HtHxError is _errors.HtHxError)\n"
    )
    assert _run(code) == "True True"


def test_stubs_match_module(native: ModuleType) -> None:
    """Each public name has a stub with the parameter names, order and defaults of the module."""
    tree = ast.parse((PYTHON / "pyrmathhthx" / "__init__.pyi").read_text())
    stubs = {  # the plain overload is first; setdefault keeps it
        node.name: node for node in reversed(tree.body) if isinstance(node, ast.FunctionDef)
    }
    for name in PUBLIC:
        args = stubs[name].args
        defaults = [inspect.Parameter.empty] * (len(args.args) - len(args.defaults))
        defaults += [ast.literal_eval(d) for d in args.defaults]
        stub = [(a.arg, d) for a, d in zip(args.args, defaults, strict=True)]
        assert stub == _shape(getattr(native, name)), name


def test_all_lists_every_public_name() -> None:
    """The literal `__all__` of the package names each class and each public function."""
    tree = ast.parse((PYTHON / "pyrmathhthx" / "__init__.py").read_text())
    names: set[str] = set()
    for node in tree.body:
        if isinstance(node, ast.Assign) and any(
            isinstance(t, ast.Name) and t.id == "__all__" for t in node.targets
        ):
            names = set(ast.literal_eval(node.value))
    extra = {"LibraryNotFoundError", "__version__", "Arrangement", "Rating", "HtHxError"}
    extra |= {"NearLimitWarning", "RatingU", "TupleU"}
    errors = {"InvalidInputError", "NoConvergenceError", "NoValueError"}
    errors |= {"NullPointerError", "PanicError", "UnknownError"}
    assert names == set(PUBLIC) | extra | errors
