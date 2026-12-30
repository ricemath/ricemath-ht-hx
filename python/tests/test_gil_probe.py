# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def consistent(pair: list[bool], *, free_threaded: bool) -> bool:
    """Return True when the pair (before, after) fits the kind of Python."""
    before, after = pair
    if free_threaded:
        return before is False and after is False
    return before == after


def probe() -> list[bool]:
    """Run the probe in a fresh process and return its pair."""
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    return json.loads(done.stdout)


def test_import_keeps_gil_state() -> None:
    """The import leaves the GIL as it was; a free-threaded Python has no lock at all."""
    free_threaded = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert consistent(probe(), free_threaded=free_threaded)


def test_compare_finds_a_wrong_pair() -> None:
    """The compare function rejects a pair where the import turned the lock on."""
    assert not consistent([False, True], free_threaded=False)
    assert not consistent([False, True], free_threaded=True)
    assert not consistent([True, True], free_threaded=True)
    assert consistent([True, True], free_threaded=False)
