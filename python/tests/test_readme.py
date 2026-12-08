# Copyright (c) 2026 Kevin J. Rice
"""Keep the PyPI readme of the Python package runnable and free of repository-work text."""

import contextlib
import io
import re
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
PYPROJECT = ROOT / "python" / "pyproject.toml"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme_text() -> str:
    """Read the package readme."""
    return README.read_text(encoding="utf-8")


def example_and_output(text: str) -> tuple[str, str]:
    """Return the first python block and the first text block after it."""
    code = re.search(r"```python\n(.*?)```", text, re.DOTALL)
    assert code, "python/README.md has no python block"
    output = re.search(r"```text\n(.*?)```", text[code.end() :], re.DOTALL)
    assert output, "python/README.md has no output block after the python block"
    assert output[1].strip(), "the output block is empty"
    return code[1], output[1]


def test_readme_example_prints_documented_output(tmp_path: Path) -> None:
    """Given the readme, when its example runs, then stdout equals the output block."""
    code, expected = example_and_output(readme_text())
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    stdout = io.StringIO()
    with contextlib.redirect_stdout(stdout):
        runpy.run_path(str(script), run_name="readme_example")
    assert stdout.getvalue() == expected


def test_readme_sections() -> None:
    """Given the readme, when read, then it has the title and the required sections."""
    text = readme_text()
    assert text.splitlines()[0] == "# pyrmathhthx"
    assert "pip install pyrmathhthx" in text.split("## Install\n", 1)[1]
    for section in ("Install", "Example", "Rust core", "Licence"):
        assert f"\n## {section}\n" in text
    assert "MIT OR Apache-2.0" in text.split("## Licence\n", 1)[1]


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are read, then each one starts with https://."""
    text = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<(\w+:[^>]*)>", text)
    assert links, "python/README.md has no link"
    for link in links:
        assert link.startswith("https://"), link


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, when searched, then no repository-work string occurs."""
    text = readme_text()
    for word in FORBIDDEN:
        assert word not in text, word


def test_pyproject_uses_readme_file_and_urls() -> None:
    """Given pyproject.toml, when read, then it uses README.md and has the project urls."""
    text = PYPROJECT.read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', text, re.MULTILINE)
    assert re.search(r"^readme\s*=\s*\{", text, re.MULTILINE) is None
    urls = text.split("[project.urls]\n", 1)[1].split("\n[", 1)[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert re.search(rf'^{key} = "https://', urls, re.MULTILINE), key
