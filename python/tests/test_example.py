# Copyright (c) 2026 Kevin J. Rice
"""Keep the runnable Python example and the public API document checked."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_ht_hx as hx

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: Path, example: str) -> str:
    """Read the nonempty text block immediately following the example marker."""
    text = document.read_text(encoding="utf-8")
    marker = f"<!-- expected output of {example} -->"
    assert text.count(marker) == 1
    block = re.match(r"\s*```text\n([^`]+)```", text.split(marker, 1)[1])
    assert block, f"missing output block in {document}"
    assert block[1].strip(), f"empty output block in {document}"
    return block[1]


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then stdout equals both documented output blocks."""
    expected = expected_output(ROOT / "docs/python.md", "python/examples/example.py")
    assert expected == expected_output(ROOT / "docs/c-api.md", "capi/examples/example.c")
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert result.stderr == ""


def test_document_sections_and_public_api() -> None:
    """Given the document, when checked, then required sections and all exports have rows."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    sections = ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example")
    for section in sections:
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    names = set(re.findall(r"`([^`]+)`", table))
    exports = set(vars(hx)["__all__"])
    assert exports <= names, f"missing API rows: {exports - names}"
