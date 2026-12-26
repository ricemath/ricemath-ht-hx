"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails and the message names it. Standard library only.
"""

from __future__ import annotations

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = Path("vendor/generated/num-core")
SELF_TEST_DIR = Path("target/core_snapshot_selftest")


def digest(path: Path) -> str:
    """Return the sha256 of a file as hex."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_snapshot(snap: Path) -> tuple[dict[str, str], list[str]]:
    """Read the `file` lines of SNAPSHOT: the path to digest map, and the problems."""
    expected: dict[str, str] = {}
    problems: list[str] = []
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            if parts[2] in expected:
                problems.append(f"{parts[2]}: listed twice")
            expected[parts[2]] = parts[1]
    return expected, problems


def check(folder: Path) -> list[str]:
    """Return the problems of a folder (empty when it matches its SNAPSHOT)."""
    snap = folder / "SNAPSHOT"
    if snap.is_symlink() or not snap.is_file():
        return [f"{snap}: missing"]
    expected, problems = read_snapshot(snap)
    actual: set[str] = set()
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if full.is_symlink():
            problems.append(f"{rel}: is a link")
        elif full.is_file() and rel != "SNAPSHOT":
            actual.add(rel)
    for rel in sorted(expected):
        full = folder / rel
        if rel in actual:
            if digest(full) != expected[rel]:
                problems.append(f"{rel}: changed")
        elif not full.is_symlink():
            problems.append(f"{rel}: missing")
    problems.extend(f"{rel}: extra" for rel in sorted(actual - set(expected)))
    return problems


def self_test() -> int:
    """Check that each kind of fault is found, on copies below target/."""
    base = SELF_TEST_DIR

    def fresh() -> None:
        shutil.rmtree(base, ignore_errors=True)
        shutil.copytree(DEFAULT, base, symlinks=True)

    def fails(label: str, needle: str | None) -> bool:
        problems = check(base)
        ok = not problems if needle is None else any(needle in p for p in problems)
        if not ok:
            sys.stderr.write(
                f"check_core_snapshot self-test failed: {label}: {problems}\n"
            )
        return ok

    results = []
    fresh()
    results.append(fails("clean copy", None))
    with (base / "src" / "measured.rs").open("ab") as f:
        f.write(b" ")
    results.append(fails("changed file", "src/measured.rs: changed"))
    fresh()
    (base / "src" / "measured.rs").unlink()
    results.append(fails("missing file", "src/measured.rs: missing"))
    fresh()
    (base / "src" / "extra.rs").write_bytes(b"")
    results.append(fails("extra file", "src/extra.rs: extra"))
    fresh()
    (base / "src" / "rules.rs").unlink()
    (base / "src" / "rules.rs").symlink_to("measured.rs")
    results.append(fails("linked file", "src/rules.rs: is a link"))
    shutil.rmtree(base, ignore_errors=True)
    if all(results):
        sys.stdout.write("check_core_snapshot self-test ok\n")
        return 0
    return 1


def main(argv: list[str]) -> int:
    """Run the check on a folder, or the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    problems = check(Path(argv[0]) if argv else DEFAULT)
    for p in problems:
        sys.stderr.write(f"check_core_snapshot: {p}\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
