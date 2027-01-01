# Copyright (c) 2026 Kevin J. Rice
"""Run Python blocks on the worked examples page and check their printed output."""

import contextlib
import io
import re
import runpy
import textwrap
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs" / "pages" / "examples.md"


def test_examples_page_python_blocks_print_documented_results(tmp_path: Path) -> None:
    """Given the worked examples page, when Python blocks run, then output matches each result."""
    if not (ROOT / "docs").is_dir():
        pytest.skip("docs/ is not present in this package; worked examples check skipped")
    assert PAGE.is_file(), "docs/pages/examples.md is missing"
    page = PAGE.read_text(encoding="utf-8")
    examples = re.findall(r"(?ms)^## (.+?)\n(.*?)(?=^## |\Z)", page)
    assert examples, "worked examples page has no examples"

    for index, (heading, section) in enumerate(examples, start=1):
        python_blocks = re.findall(r"```python\n(.*?)```", section, re.DOTALL)
        rust_blocks = re.findall(r"```rust\n(.*?)```", section, re.DOTALL)
        assert not rust_blocks or python_blocks, f"{heading}: Rust example has no Python block"
        assert python_blocks, f"{heading}: example has no Python block"
        marker = f"<!-- expected output of example-{index} -->"
        assert section.count(marker) == 1, f"{heading}: missing unique expected output marker"
        output_tail = section.split(marker, 1)[1]
        expected_blocks = re.findall(r"```text\n(.*?)```", output_tail, re.DOTALL)
        assert len(expected_blocks) == 1, (
            f"{heading}: expected result text block is missing or repeated"
        )
        expected = expected_blocks[0]

        for block_number, code in enumerate(python_blocks, start=1):
            script = tmp_path / f"example-{index}-{block_number}.py"
            failure = repr(f"{heading}: Python block {block_number} failed")
            wrapped = (
                "try:\n"
                + textwrap.indent(code, "    ")
                + "\nexcept BaseException as error:\n"
                + "    raise RuntimeError("
                + failure
                + ") from error\n"
            )
            script.write_text(wrapped, encoding="utf-8")
            stdout = io.StringIO()
            with contextlib.redirect_stdout(stdout):
                runpy.run_path(str(script), run_name="worked_example")
            assert stdout.getvalue() == expected, (
                f"{heading}: Python block {block_number} output differs"
            )
