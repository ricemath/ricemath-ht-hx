"""Check the npm publish workflow.

Usage: check_npm_workflow.py [FILE] | --self-test
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/npm.yml")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
TAG_LINE = "tags: ['npm-v*']"
TAG_GUARD = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"
NO_META = {"if": "", "env": ""}


def job_map(lines: list[str]) -> tuple[dict[int, str], dict[str, dict[str, str]]]:
    """Map each line number to its job, and each job to its if: and environment: values."""
    job_of: dict[int, str] = {}
    info: dict[str, dict[str, str]] = {}
    current = ""
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = ""
            continue
        match = JOB.match(line)
        if match and in_jobs:
            current = match.group(1)
            info[current] = {"if": "", "env": ""}
        elif in_jobs and current:
            job_of[number] = current
            if line.startswith("    if:"):
                info[current]["if"] = line[len("    if:") :].strip()
            if line.startswith("    environment:"):
                info[current]["env"] = line[len("    environment:") :].strip()
    return job_of, info


def publish_problems(meta: dict[str, str]) -> list[str]:
    """Return the rules that a job running `npm publish` without --dry-run breaks."""
    found = []
    if TAG_GUARD not in meta["if"] or TAG_PREFIX not in meta["if"]:
        found.append("npm publish without --dry-run can run on workflow_dispatch")
    if meta["env"] != "npm":
        found.append("the publish has no environment: npm")
    return found


def line_problems(line: str, meta: dict[str, str]) -> list[str]:
    """Return the rules that one line breaks; meta is the line's job."""
    code = re.sub(r"\s#.*$", "", line)
    found = []
    if re.match(r"^    tags:", code) and code.strip() != TAG_LINE:
        found.append("tag pattern is not npm-v*")
    if "npm publish" in code and "--dry-run" not in code:
        found += publish_problems(meta)
    if USES.match(line) and not PIN.match(line):
        found.append("action is not pinned by a 40-character sha with a version comment")
    return found


def problems(text: str) -> list[tuple[int, str]]:
    """Return (line, message) for every rule the text breaks."""
    lines = text.splitlines()
    job_of, info = job_map(lines)
    found: list[tuple[int, str]] = []
    for number, line in enumerate(lines, 1):
        meta = info.get(job_of.get(number, ""), NO_META)
        found += [(number, message) for message in line_problems(line, meta)]
    if not any(re.match(r"^    tags:", line) for line in lines):
        found.append((1, "tag pattern is not npm-v*: no push tags line"))
    if "npm-v$version" not in text or "wasm/js/package.json" not in text:
        found.append((1, "tag/version check is missing"))
    return found


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag matches the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          test "$TAG" = "npm-v$version"
      - name: dry run of the publish
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

PIN_OLD = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2"
PUBLISH_IF = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
CASES = {
    "dispatch publish": (
        GOOD.replace(PUBLISH_IF, ""),
        "can run on workflow_dispatch",
    ),
    "no environment": (GOOD.replace("    environment: npm\n", ""), "no environment: npm"),
    "tag pattern": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern is not npm-v*"),
    "tag check": (
        GOOD.replace('test "$TAG" = "npm-v$version"', "true"),
        "tag/version check is missing",
    ),
    "unpinned action": (
        GOOD.replace(PIN_OLD, "actions/checkout@v4"),
        "not pinned by a 40-character sha",
    ),
}


def self_test() -> int:
    """Each rule must reject its bad file, and the good file must pass."""
    good_found = problems(GOOD)
    if good_found:
        message = f"npm workflow self-test: good file fails: {good_found}"
        raise SystemExit(message)
    for name, (text, expected) in CASES.items():
        found = problems(text)
        if not any(expected in message for _, message in found):
            message = f"npm workflow self-test: case '{name}' not rejected: {found}"
            raise SystemExit(message)
    print("npm workflow self-test: all cases rejected as expected")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, else check the file (default: the npm workflow)."""
    if argv == ["--self-test"]:
        return self_test()
    path = pathlib.Path(argv[0]) if argv else WORKFLOW
    found = problems(path.read_text(encoding="utf-8"))
    for line, message in found:
        print(f"{path}:{line}: {message}", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
