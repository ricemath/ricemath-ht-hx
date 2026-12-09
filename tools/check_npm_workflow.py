"""Check .github/workflows/npm.yml (standard library only).

The rules:
  - a step that runs `npm publish` without --dry-run must sit in a job that runs only on a tag
    npm-v*, so it cannot run on workflow_dispatch;
  - that publish job must have `environment: npm`;
  - the push trigger must use the tag pattern npm-v*;
  - the workflow must compare the tag with npm-v plus the version of wasm/js/package.json;
  - every uses: line must pin an action by a 40-character commit sha with a version comment.

Usage: python3 tools/check_npm_workflow.py [FILE]   (default: .github/workflows/npm.yml)
       python3 tools/check_npm_workflow.py --self-test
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
TAG_GUARD = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"
TAG_LINE = "tags: ['npm-v*']"
VERSION_CHECK = "npm-v$version"

Problem = tuple[int, str]


def strip_comment(line):
    """Return the line without a trailing comment."""
    return re.sub(r"\s#.*$", "", line)


def jobs_of(lines):
    """Map each line number to its job name, and each job to its if: and environment: values."""
    job_of = {}
    info = {}
    current = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            continue
        if not in_jobs:
            continue
        match = JOB.match(line)
        if match:
            current = match.group(1)
            info[current] = {"if": "", "env": None}
            continue
        if current is None:
            continue
        job_of[number] = current
        if line.startswith("    if:"):
            info[current]["if"] = line[len("    if:"):].strip()
        if line.startswith("    environment:"):
            info[current]["env"] = line[len("    environment:"):].strip()
    return job_of, info


def problems(text):
    """Return (line, message) for every rule the text breaks."""
    lines = text.splitlines()
    found = []
    job_of, info = jobs_of(lines)
    tag_patterns = 0
    for number, line in enumerate(lines, 1):
        code = strip_comment(line)
        if re.match(r"^    tags:", code):
            tag_patterns += 1
            if code.strip() != TAG_LINE:
                found.append((number, "tag pattern is not npm-v*"))
        if "npm publish" in code and "--dry-run" not in code:
            job = job_of.get(number, "")
            meta = info.get(job, {"if": "", "env": None})
            if TAG_GUARD not in meta["if"] or TAG_PREFIX not in meta["if"]:
                found.append((number, "npm publish without --dry-run can run on workflow_dispatch"))
            if meta["env"] != "npm":
                found.append((number, "the publish has no environment: npm"))
        if USES.match(line) and not PIN.match(line):
            found.append((number, "action is not pinned by a 40-character sha with a version comment"))
    if tag_patterns == 0:
        found.append((1, "tag pattern is not npm-v*: no push tags line"))
    if VERSION_CHECK not in text or "wasm/js/package.json" not in text:
        found.append((1, "tag/version check is missing"))
    return found


GOOD = """name: npm

on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:

permissions:
  contents: read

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


def self_test():
    """Each rule must reject its bad file, and the good file must pass."""
    if problems(GOOD):
        raise SystemExit(f"npm workflow self-test: good file fails: {problems(GOOD)}")
    cases = {
        "dispatch publish": (
            GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
            "can run on workflow_dispatch",
        ),
        "no environment": (GOOD.replace("    environment: npm\n", ""), "no environment: npm"),
        "tag pattern": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern is not npm-v*"),
        "tag check": (GOOD.replace('test "$TAG" = "npm-v$version"', "true"), "tag/version check is missing"),
        "unpinned action": (
            GOOD.replace(
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                "actions/checkout@v4",
            ),
            "not pinned by a 40-character sha",
        ),
    }
    for name, (text, expected) in cases.items():
        found = problems(text)
        if not any(expected in message for _, message in found):
            raise SystemExit(f"npm workflow self-test: case '{name}' not rejected: {found}")
    print("npm workflow self-test: all cases rejected as expected")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    path = pathlib.Path(argv[0]) if argv else WORKFLOW
    found = problems(path.read_text(encoding="utf-8"))
    for line, message in found:
        print(f"{path}:{line}: {message}", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
