# Copyright (c) 2026 Kevin J. Rice
"""Keep the PyPI readme of the Python package runnable and free of repository-work text."""

import ast
import contextlib
import io
import json
import re
import runpy
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
PYPROJECT = ROOT / "python" / "pyproject.toml"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme_text() -> str:
    """Read the package readme."""
    return README.read_text(encoding="utf-8")


def test_readme_example_prints_documented_output(tmp_path: Path) -> None:
    """Given each page example, when run, then stdout equals its next output block."""
    blocks = re.findall(r"```(\w+)\n(.*?)```", readme_text(), re.DOTALL)
    examples = 0
    for index, (language, code) in enumerate(blocks):
        if language != "python":
            continue
        assert index + 1 < len(blocks), "missing example output"
        output_language, expected = blocks[index + 1]
        assert output_language == "text", "example must have an adjacent output block"
        assert expected.strip(), "empty example output"
        stdout = io.StringIO()
        script = tmp_path / "example.py"
        script.write_text(code, encoding="utf-8")
        with contextlib.redirect_stdout(stdout):
            runpy.run_path(str(script), run_name="readme_example")
        assert stdout.getvalue() == expected, code
        examples += 1
    assert examples >= 40


def test_readme_sections() -> None:
    """Given the readme, when read, then it has the title and the required sections."""
    text = readme_text()
    assert text.splitlines()[0] == "# pyrmathhthx"
    assert "pip install pyrmathhthx" in text.split("## Install\n", 1)[1]
    sections = re.findall(r"^## (.+)$", text, re.MULTILINE)
    assert sections == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Calls with uncertain numbers",
        "Release notes",
        "Help",
    ]
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    assert text.splitlines()[2] == checker["LANGUAGES"]
    assert text.rstrip().endswith(checker["FOOTER"])
    intro = (
        (ROOT / "docs/pages/functions.md")
        .read_text()
        .split("## In plain words\n\n", 1)[1]
        .split("\n\n", 1)[0]
    )
    assert intro in text[: text.index("## Install")]
    assert "2026-12-11" in text.split("## Release notes", 1)[1]


def test_each_function_has_a_complete_section() -> None:
    """Given public stubs, when compared, then every pair has a complete API section."""
    text = readme_text()
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    sections = dict(re.findall(r"(?ms)^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text))
    reference = dict(checker["sections"]((ROOT / "docs/pages/functions.md").read_text()))
    tree = ast.parse((ROOT / "python/pyrmathhthx/__init__.pyi").read_text())
    stubs = {  # the plain overload is first; reversed order keeps it
        node.name: node for node in reversed(tree.body) if isinstance(node, ast.FunctionDef)
    }
    assert set(sections) == {name for name in stubs if not name.endswith("_f32")}
    for name, stub in stubs.items():
        base = name.removesuffix("_f32")
        body = sections[base]
        assert checker["plain"](body) == checker["plain"](reference[base]), name
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in body, (name, label)
        signatures = "\n".join(re.findall(r"```python-signature\n(.*?)```", body, re.DOTALL))
        documented = ast.parse(signatures)
        declared = {node.name: node for node in documented.body}
        assert ast.dump(declared[name].args) == ast.dump(stub.args), name
        assert ast.dump(declared[name].returns) == ast.dump(stub.returns), name
        for arg in stub.args.args:
            assert f"| `{arg.arg}` |" in body, (name, arg.arg)
        assert f"[`{name}`](#{base})" in text, name
        assert "```python\n" in body, name
        assert "InvalidInputError" in body, name


def test_readme_links_are_absolute() -> None:
    """Given page links, when read, then each is absolute or points to a section."""
    text = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<(\w+:[^>]*)>", text)
    assert links, "python/README.md has no link"
    for link in links:
        assert link.startswith(("https://", "#")), link
        if link.startswith("#"):
            assert f"### {link[1:]}\n" in text, link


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
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        assert re.search(rf'^{key} = "https://', urls, re.MULTILINE), key


def test_pyproject_metadata_is_for_python_users() -> None:
    """Given package metadata, when read, then it describes supported Python uses."""
    project = tomllib.loads(PYPROJECT.read_text())["project"]
    assert len(project["description"]) <= 120
    assert "heat" in project["description"].lower()
    assert {"heat-exchanger", "thermodynamics", "engineering"} <= set(project["keywords"])
    for version in ("3.11", "3.12", "3.13", "3.14"):
        assert f"Programming Language :: Python :: {version}" in project["classifiers"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])


def test_accuracy_matches_the_validation_report() -> None:
    """Given the report, when the page states accuracy, then its count and maximum match."""
    report = json.loads((ROOT / "docs/validation-report.json").read_text())
    accuracy = readme_text().split("## Accuracy\n", 1)[1].split("\n## ", 1)[0]
    assert f"{len(report)} entries" in accuracy
    worst = max(row["worst"] for row in report)
    assert f"{worst:.4g} times machine epsilon" in accuracy
