# Copyright (c) 2026 Kevin J. Rice
"""The package holds assistant.json, equal to docs/assistant/functions.json."""

import importlib.resources
import importlib.util
import json
import math
from pathlib import Path
from types import ModuleType

import pyrmathhthx
import pytest

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_the_assistant_file() -> None:
    """Given the package, when its data file is opened, then it equals the file in docs."""
    text = importlib.resources.files("pyrmathhthx").joinpath("assistant.json").read_text("utf-8")
    assert text == (ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8")
    names = {entry["function"] for entry in json.loads(text)["functions"]}
    assert "counterflow_effectiveness" in names
    assert all(hasattr(pyrmathhthx, name) for name in names)


@pytest.fixture
def checker() -> ModuleType:
    """Load the repository checker for its focused regression tests."""
    spec = importlib.util.spec_from_file_location(
        "check_assistant", ROOT / "tools/check_assistant.py"
    )
    assert spec is not None
    assert spec.loader is not None
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    return checker


def test_checker_inventories_native_functions(checker: ModuleType) -> None:
    """Given native functions, when inventoried, then their plain forms are included."""
    package = ModuleType("example")
    package.__all__ = ["sin", "sin_f32"]
    package.sin = math.sin
    package.sin_f32 = math.sin
    package.helper = math.cos
    assert checker.public(package) == {"sin": math.sin}


def test_catalog_covers_public_functions(checker: ModuleType) -> None:
    """Given either backend, when inventoried, then every calculation has one entry."""
    data = json.loads((ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8"))
    names = {entry["function"] for entry in data["functions"]}
    assert set(checker.public(pyrmathhthx)) == names


def test_checker_detects_missing_entry_bad_example_and_failed_search(checker: ModuleType) -> None:
    """Given broken data, when checked, then each required failure is reported."""
    data = json.loads((ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8"))
    questions = [
        line.split("\t")
        for line in (ROOT / "docs/assistant/questions.tsv").read_text(encoding="utf-8").splitlines()
    ]
    assert checker.self_test(data, questions, checker.public(pyrmathhthx)) == []


def test_catalog_examples_and_questions(checker: ModuleType) -> None:
    """Given the catalog, when examples and searches run, then they all match."""
    data = json.loads((ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8"))
    questions = [
        line.split("\t")
        for line in (ROOT / "docs/assistant/questions.tsv").read_text(encoding="utf-8").splitlines()
    ]
    assert checker.check(data, questions, checker.public(pyrmathhthx)) == []


def test_checker_rejects_missing_form(checker: ModuleType) -> None:
    """Given a nonexistent alternate form, when checked, then its name is reported."""
    data = json.loads((ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8"))
    entry = data["functions"][0]
    entry["forms"] = [entry["function"] + "_nonexistent"]
    errors = checker.check_entry(entry, checker.public(pyrmathhthx), {entry["group"]})
    assert errors == [f"{entry['function']}: no form {entry['forms'][0]}"]
