"""Check .github/workflows/npm.yml (standard library only).

Rules: a step that runs `npm publish` without --dry-run must sit in a job that runs only on a
tag npm-v*; that job needs `environment: npm`; the push trigger uses the tag npm-v*; the
workflow compares the tag with npm-v plus the wasm/js/package.json version; every uses: line
pins an action by a 40-character commit sha with a version comment.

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
TAG_LINE = "tags: ['npm-v*']"
TAG_GUARD = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"


def job_map(lines):
    """Map each line number to its job, and each job to its if: and environment: values."""
    job_of, info, current, in_jobs = {}, {}, None, False
    for number, line in enumerate(lines, 1):
        if re.match(r"^\S", line):
            in_jobs, current = line.rstrip() == "jobs:", None
        elif JOB.match(line) and in_jobs:
            current = JOB.match(line).group(1)
            info[current] = {"if": "", "env": None}
        elif in_jobs and current:
            job_of[number] = current
            if line.startswith("    if:"):
                info[current]["if"] = line[len("    if:"):].strip()
            if line.startswith("    environment:"):
                info[current]["env"] = line[len("    environment:"):].strip()
    return job_of, info


def publish_problems(meta):
    """Return the rules that a job running `npm publish` without --dry-run breaks."""
    found = []
    if TAG_GUARD not in meta["if"] or TAG_PREFIX not in meta["if"]:
        found.append("npm publish without --dry-run can run on workflow_dispatch")
    if meta["env"] != "npm":
        found.append("the publish has no environment: npm")
    return found


def line_problems(line, meta):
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


def problems(text):
    """Return (line, message) for every rule the text breaks."""
    lines = text.splitlines()
    job_of, info = job_map(lines)
    found = []
    for number, line in enumerate(lines, 1):
        meta = info.get(job_of.get(number, ""), {"if": "", "env": None})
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

CASES = {
    "dispatch publish": (
        GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
        "can run on workflow_dispatch",
    ),
    "no environment": (GOOD.replace("    environment: npm\n", ""), "no environment: npm"),
    "tag pattern": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern is not npm-v*"),
    "tag check": (GOOD.replace('test "$TAG" = "npm-v$version"', "true"), "tag/version check is missing"),
    "unpinned action": (
        GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "actions/checkout@v4"),
        "not pinned by a 40-character sha",
    ),
}


def self_test():
    """Each rule must reject its bad file, and the good file must pass."""
    if problems(GOOD):
        raise SystemExit(f"npm workflow self-test: good file fails: {problems(GOOD)}")
    for name, (text, expected) in CASES.items():
        found = problems(text)
        if not any(expected in message for _, message in found):
            raise SystemExit(f"npm workflow self-test: case '{name}' not rejected: {found}")
    print("npm workflow self-test: all cases rejected as expected")
    return 0


def main(argv):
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
