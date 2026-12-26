"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails and the message names it. Standard library only.
"""

import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(65536), b""):
            h.update(block)
    return h.hexdigest()


def check(folder):
    """Return a list of problems (empty when the folder matches its SNAPSHOT)."""
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: missing"]
    expected = {}
    with open(snap, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                digest, rel = parts[1], parts[2]
                if rel in expected:
                    problems.append(f"{rel}: listed twice")
                expected[rel] = digest
    actual = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                problems.append(f"{os.path.relpath(full, folder)}: is a link")
        for name in files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if rel != "SNAPSHOT" and not os.path.islink(full):
                actual.add(rel)
    for rel in sorted(expected):
        full = os.path.join(folder, rel)
        if rel not in actual:
            if not os.path.islink(full):
                problems.append(f"{rel}: missing")
        elif sha256(full) != expected[rel]:
            problems.append(f"{rel}: changed")
    for rel in sorted(actual - set(expected)):
        problems.append(f"{rel}: extra")
    return problems


def run(folder):
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    return 1 if problems else 0


def self_test():
    base = os.path.join("target", "core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs("target", exist_ok=True)

    def fresh():
        shutil.rmtree(base, ignore_errors=True)
        shutil.copytree(DEFAULT, base, symlinks=True)

    def expect(label, needle):
        problems = check(base)
        if needle is None:
            ok = not problems
        else:
            ok = any(needle in p for p in problems)
        if not ok:
            print(
                f"check_core_snapshot self-test failed: {label}: {problems}",
                file=sys.stderr,
            )
            shutil.rmtree(base, ignore_errors=True)
            sys.exit(1)

    fresh()
    expect("clean copy", None)
    target = os.path.join(base, "src", "measured.rs")
    with open(target, "ab") as f:
        f.write(b" ")
    expect("changed file", "src/measured.rs: changed")
    fresh()
    os.remove(os.path.join(base, "src", "measured.rs"))
    expect("missing file", "src/measured.rs: missing")
    fresh()
    with open(os.path.join(base, "src", "extra.rs"), "wb") as f:
        f.write(b"")
    expect("extra file", "src/extra.rs: extra")
    fresh()
    os.remove(os.path.join(base, "src", "rules.rs"))
    os.symlink("measured.rs", os.path.join(base, "src", "rules.rs"))
    expect("linked file", "src/rules.rs: is a link")
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot self-test ok")
    return 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    sys.exit(run(sys.argv[1] if len(sys.argv) > 1 else DEFAULT))
