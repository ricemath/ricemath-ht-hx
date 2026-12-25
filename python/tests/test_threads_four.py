# Copyright (c) 2026 Kevin J. Rice
"""Check four threads against one thread, and that the import keeps the GIL state."""

import subprocess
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
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "if check is None or check():\n"
        "    raise SystemExit(0)\n"
        "import pyrmathhthx\n"
        "assert not sys._is_gil_enabled()\n"
    )
    done = subprocess.run(  # noqa: S603 - the interpreter and a fixed string
        [sys.executable, "-c", code], capture_output=True, text=True, check=False
    )
    assert done.returncode == 0, done.stderr
