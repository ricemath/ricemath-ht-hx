# Copyright (c) 2026 Kevin J. Rice
"""Check four threads against one thread, and that the import keeps the GIL state."""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

from .test_replay import read_rows
from .test_threads import outcome


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when 4 threads run them, then the bits equal one thread's."""
    rows, end = read_rows()
    assert rows
    assert len(rows) == end
    serial = tuple(outcome(row) for row in rows)

    def work(worker: int) -> list[tuple]:
        return [outcome(rows[index]) for index in range(worker, len(rows), 4)]

    with ThreadPoolExecutor(max_workers=4) as pool:
        parts = list(pool.map(work, range(4)))
    for worker, part in enumerate(parts):
        assert part == [serial[index] for index in range(worker, len(rows), 4)], worker


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, when it loads, then the GIL is still off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        return  # A normal build: the GIL is on and the test has nothing to compare.
    for name in [m for m in sys.modules if m.startswith("pyrmathhthx")]:
        del sys.modules[name]
    importlib.import_module("pyrmathhthx")
    assert not check()
