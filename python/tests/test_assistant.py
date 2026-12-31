# Copyright (c) 2026 Kevin J. Rice
"""The package holds assistant.json, equal to docs/assistant/functions.json."""

import importlib.resources
import importlib.util
import math
import json
from pathlib import Path
from types import ModuleType

import pyrmathhthx

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_the_assistant_file() -> None:
    """Given the package, when its data file is opened, then it equals the file in docs."""
    text = importlib.resources.files("pyrmathhthx").joinpath("assistant.json").read_text("utf-8")
    assert text == (ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8")
    names = {entry["function"] for entry in json.loads(text)["functions"]}
    assert "counterflow_effectiveness" in names
    assert all(hasattr(pyrmathhthx, name) for name in names)


def test_checker_inventories_native_functions() -> None:
    """Given native functions, when inventoried, then their plain forms are included."""
    spec = importlib.util.spec_from_file_location(
        "check_assistant", ROOT / "tools/check_assistant.py"
    )
    assert spec is not None
    assert spec.loader is not None
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    package = ModuleType("example")
    package.__all__ = ["sin", "sin_f32"]
    package.sin = math.sin
    package.sin_f32 = math.sin
    package.helper = math.cos
    assert checker.public(package) == {"sin": math.sin}
