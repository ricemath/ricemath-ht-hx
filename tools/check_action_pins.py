"""Gate check: workflow action pins.

Fails when any workflow file pins pypa/gh-action-pypi-publish to the commit that does not
exist upstream, or when a `uses: owner/repo@<sha>` line has a sha that is not 40 lowercase
hex characters. Offline: this script never calls the network.

Usage: python3 -I tools/check_action_pins.py [--self-test]
"""

import pathlib
import re
import sys

# The commit that does not exist in pypa/gh-action-pypi-publish (the old pin).
BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
BAD_PYPI_ACTION = "pypa/gh-action-pypi-publish@" + BAD_PYPI_PIN
USES_LINE = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
USES_REF = re.compile(r"^([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_./-]+)?)@(\S+)$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of error strings for one workflow file's text."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_ACTION in line:
            errors.append(f"{name}:{number}: pins {BAD_PYPI_ACTION}, a commit that does not exist")
            continue
        match = USES_LINE.match(line)
        if not match:
            continue
        ref = USES_REF.match(match.group(1))
        if ref is None:
            continue
        sha = ref.group(2)
        if sha.startswith("./") or ref.group(1).startswith("docker://"):
            continue
        if not FULL_SHA.match(sha):
            errors.append(f"{name}:{number}: action sha {sha!r} is not 40 lowercase hex characters")
    return errors


def self_test() -> int:
    """Check the bad pin, a short sha, and a correct file."""
    good_sha = "7245906fb61fa33a13554f9d5fb856fe61758086"
    bad_pin = f"      - uses: {BAD_PYPI_ACTION} # v1.14.3\n"
    short_sha = "      - uses: pypa/gh-action-pypi-publish@7245906 # v1.14.3\n"
    good = f"      - uses: pypa/gh-action-pypi-publish@{good_sha} # v1.14.3\n"
    failures = []
    if not check_text("bad.yml", bad_pin):
        failures.append("bad pin was not rejected")
    if not check_text("short.yml", short_sha):
        failures.append("short sha was not rejected")
    if check_text("good.yml", good):
        failures.append("correct file was rejected")
    if failures:
        for failure in failures:
            print(f"check_action_pins self-test: {failure}", file=sys.stderr)
        return 1
    print("check_action_pins self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Check every workflow file, or run the self-test with --self-test."""
    if "--self-test" in argv:
        return self_test()
    root = pathlib.Path(".github/workflows")
    errors = []
    for path in sorted(root.glob("*.yml")):
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
