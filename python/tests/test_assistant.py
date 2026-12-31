# Copyright (c) 2026 Kevin J. Rice
"""The package holds assistant.json, equal to docs/assistant/functions.json."""

import importlib.resources
import json
from pathlib import Path

import pyrmathhthx

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_the_assistant_file() -> None:
    """Given the package, when its data file is opened, then it equals the file in docs."""
    packaged = importlib.resources.files("pyrmathhthx").joinpath("assistant.json")
    text = packaged.read_text(encoding="utf-8")
    assert text == (ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8")
    names = {entry["function"] for entry in json.loads(text)["functions"]}
    assert "counterflow_effectiveness" in names
    assert all(hasattr(pyrmathhthx, name) for name in names)
