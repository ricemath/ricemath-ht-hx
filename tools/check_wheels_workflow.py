"""Check .github/workflows/wheels.yml and the Python version (standard library only).

The workflow cannot run in the factory, so the gate checks its structure offline:
the py-v* trigger, the job order (publish needs wheels), the id-token permission only on
publish, the version check before the upload, and a 40-hex commit pin with a version
comment on every uses: line. The version in python/pyproject.toml must equal the version of
the crate in the root Cargo.toml. Run with --self-test to check that each rule rejects a bad file.
"""

import pathlib
import re
import sys
import tomllib

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
CARGO = pathlib.Path("Cargo.toml")
PYPROJECT = pathlib.Path("python/pyproject.toml")
ML = re.MULTILINE
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH_ACTION = "pypa/gh-action-pypi-publish@"
# GitHub retired these macOS runners: a job that names one never gets a runner.
RETIRED_RUNNER = re.compile(r"\bmacos-1[34]\b")
Jobs = list[tuple[str, list[str]]]

# Each rule of the publish job: a regular expression that must match, and the error text.
PUBLISH_RULES = (
    (r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", "publish must need wheels"),
    (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
    (
        r"^    if:\s*startsWith\(github\.ref,\s*'refs/tags/py-v'\)\s*$",
        "publish must run only when github.ref starts with refs/tags/py-v",
    ),
    (r"^    environment:\n      name: pypi\n", "publish must use the environment pypi"),
    (
        r"^      url: https://pypi\.org/p/pyrmathhthx\s*$",
        "publish environment url must be https://pypi.org/p/pyrmathhthx",
    ),
    (
        r"^    permissions:\n(?:      [a-z-]+: [a-z]+\n)*      id-token: write\n",
        "publish must have permissions id-token: write",
    ),
    (r"^      contents: read\s*$", "publish must have permissions contents: read"),
)


def split_jobs(lines: list[str]) -> tuple[list[str], Jobs]:
    """Return the top-level lines and an ordered list of (job name, job lines)."""
    top: list[str] = []
    jobs: Jobs = []
    current: tuple[str, list[str]] | None = None
    in_jobs = False
    for line in lines:
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            top.append(line)
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            current = (match.group(1), [])
            jobs.append(current)
        elif current is not None:
            current[1].append(line)
        else:
            top.append(line)
    return top, jobs


def check_trigger(top: list[str], errors: list[str]) -> None:
    """Check the on: block and the workflow-level permissions."""
    text = "\n".join(top)
    if not re.search(r"^on:\s*$", text, ML):
        errors.append("no 'on:' block")
    tags = re.findall(r"^    tags:\s*\[(.*)\]\s*$", text, ML)
    if len(tags) != 1:
        errors.append("on.push needs exactly one 'tags: [...]' line")
    else:
        values = [v.strip().strip("\"'") for v in tags[0].split(",") if v.strip()]
        if values != ["py-v*"]:
            errors.append(f"on.push.tags must be exactly py-v*, found {values}")
    if not re.search(r"^  workflow_dispatch:\s*$", text, ML):
        errors.append("workflow_dispatch trigger missing")
    if "id-token" in text:
        errors.append("id-token permission must not be set at workflow level")


def check_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check the job order and the settings of the publish job."""
    names = [name for name, _ in jobs]
    if names != ["wheels", "sdist", "freethreaded", "publish"]:
        errors.append(f"jobs must be wheels, sdist, freethreaded, publish, found {names}")
        return
    check_extra_jobs(jobs[1:3], errors)
    check_wheel_licence_steps(jobs, errors)
    if "id-token" in "\n".join(jobs[0][1]):
        errors.append("id-token permission must be only on publish")
    publish_lines = jobs[3][1]
    publish = "\n".join(publish_lines) + "\n"
    errors.extend(message for rule, message in PUBLISH_RULES if not re.search(rule, publish, ML))
    if re.search(r"secrets\.|password:|api-token", publish):
        errors.append("publish must not use a token or a secret")
    check_publish_steps(publish_lines, errors)


def check_wheel_licence_steps(jobs: Jobs, errors: list[str]) -> None:
    """Require staging before each wheel build and verification before each wheel upload."""
    script = "tools/python/stage_licences.sh"
    checker = "tools/python/check_wheel_licences.py"
    for job_name, lines in jobs:
        if job_name == "sdist":
            continue
        text = "\n".join(lines)
        step_starts = [
            index for index, line in enumerate(lines)
            if re.match(r"^\s*-\s+(?:name:|uses:)", line)
        ]
        steps = [step_lines(lines, index) for index in step_starts]
        for start, step in zip(step_starts, steps, strict=True):
            content = "\n".join(step)
            if "maturin build" in content and script not in content:
                errors.append(f"{job_name}: maturin build step must call {script}")
            if "upload-artifact@" in content and checker not in "\n".join(lines[:start]):
                errors.append(f"{job_name}: {checker} must run before wheel upload")
        builds = sum("maturin build" in "\n".join(step) for step in steps)
        checks = sum(checker in "\n".join(step) for step in steps)
        if builds and checks == 0:
            errors.append(f"{job_name}: wheel job must call {checker}")
        if checker in text and "upload-artifact@" in text:
            upload = next(
                (index for index, line in enumerate(lines) if "upload-artifact@" in line),
                len(lines),
            )
            if not any(checker in line for line in lines[:upload]):
                errors.append(f"{job_name}: {checker} must run before wheel upload")


def check_extra_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check sdist and freethreaded: artifact names start with extra-, and no id-token."""
    for name, lines in jobs:
        text = "\n".join(lines)
        uploads = re.findall(r"upload-artifact@[^\n]*\n\s+with:\n\s+name: (\S+)", text)
        if not uploads or not all(u.startswith("extra-") for u in uploads) or "wheels-" in text:
            errors.append(f"{name} artifacts must be named extra-..., found {uploads}")
        if "id-token" in text:
            errors.append(f"id-token permission must be only on publish, not {name}")
    sdist = "\n".join(jobs[0][1])
    built_c_library = "cargo build" in sdist or "-p ricemath-ht-hx-capi" in sdist
    if "sdist_install_check.sh" not in sdist or built_c_library:
        errors.append("sdist must run sdist_install_check.sh and build no C library")
    free = "\n".join(jobs[1][1])
    needed = ("--features free-threaded", '"3.14t"', "workflow_dispatch")
    if not all(item in free for item in needed):
        errors.append("freethreaded needs 3.14t, free-threaded feature and workflow_dispatch")


def step_lines(lines: list[str], number: int) -> list[str]:
    """Return the lines from `number` to the start of the next step."""
    end = number + 1
    while end < len(lines) and not lines[end].startswith("      - "):
        end += 1
    return lines[number:end]


def find_steps(lines: list[str]) -> tuple[int | None, int | None, int | None]:
    """Return the line numbers of the download, version check and upload steps."""
    download = version = upload = None
    for number, line in enumerate(lines):
        if "actions/download-artifact@" in line and download is None:
            download = number
        if "python/pyproject.toml" in line and version is None:
            rest = "\n".join(step_lines(lines, number))
            if "${TAG#py-v}" in rest and "exit 1" in rest:
                version = number
        if PUBLISH_ACTION in line:
            upload = number
    return download, version, upload


def check_publish_steps(lines: list[str], errors: list[str]) -> None:
    """Check the steps of publish: download, version check, then upload."""
    download, version, upload = find_steps(lines)
    text = "\n".join(lines)
    if download is None:
        errors.append("publish must download the wheels with actions/download-artifact")
    settings = ("pattern: wheels-*", "merge-multiple: true", "path: dist")
    errors.extend(f"download-artifact needs '{s}'" for s in settings if s not in text)
    if version is None:
        errors.append("publish needs the version check of python/pyproject.toml against the tag")
    if "pyrmathhthx-*) ;;" not in text:
        errors.append("publish must check that every file in dist starts with pyrmathhthx-")
    if upload is None:
        errors.append("publish must run pypa/gh-action-pypi-publish")
    elif "packages-dir: dist" not in "\n".join(lines[upload:]):
        errors.append("pypa/gh-action-pypi-publish needs packages-dir: dist")
    if download is None or version is None or upload is None:
        return
    if not download < version < upload:
        errors.append("publish step order must be download, version check, upload")


def check_pins(lines: list[str], errors: list[str]) -> None:
    """Check that every uses: line pins a 40-hex commit with a version comment."""
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*#", line):
            continue
        if USES.match(line) and not PIN.match(line):
            errors.append(f"line {number}: uses: must pin a 40-hex commit with a version comment")
    if "owner: confirm the SHA" in "\n".join(lines):
        errors.append("remove the 'owner: confirm the SHA' comment")


def check(text: str) -> list[str]:
    """Return the errors of the workflow text (empty when it is correct)."""
    lines = text.splitlines()
    errors: list[str] = []
    top, jobs = split_jobs(lines)
    check_trigger(top, errors)
    check_jobs(jobs, errors)
    check_pins(lines, errors)
    check_runners(lines, errors)
    return errors


def check_runners(lines: list[str], errors: list[str]) -> None:
    """Reject a retired macOS runner name (macos-13 or macos-14) in the workflow."""
    for number, line in enumerate(lines, 1):
        found = RETIRED_RUNNER.search(line)
        if found:
            errors.append(f"line {number}: retired runner {found.group(0)} is not supported")


def check_version(cargo: str, pyproject: str) -> list[str]:
    """Return an error when the Python package version is not the crate version."""
    crate = tomllib.loads(cargo)["package"]["version"]
    python = tomllib.loads(pyproject)["project"]["version"]
    if python == crate:
        return []
    return [f"{PYPROJECT} version {python} differs from {CARGO} version {crate}"]


def self_test_version(cargo: str, pyproject: str) -> list[str]:
    """Return the failures: the real files must pass and a changed version must fail."""
    if check_version(cargo, pyproject):
        return ["the real versions differ"]
    changed, count = re.subn(r'^version = ".*"$', 'version = "0.0.0"', pyproject, flags=ML)
    if count != 1 or not check_version(cargo, changed):
        return ["a different python/pyproject.toml version is not rejected"]
    return []


def report_version(cargo: str, pyproject: str) -> bool:
    """Print the version errors; return True when there is one."""
    errors = check_version(cargo, pyproject)
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    return bool(errors)


MUTATIONS = (
    ("tags: ['py-v*']", "tags: ['v*']"),
    ("tags: ['py-v*']", "tags: ['py-v*', 'v*']"),
    ("  workflow_dispatch:\n", ""),
    ("    needs: wheels\n", ""),
    ("      id-token: write\n", "      id-token: none\n"),
    ("permissions:\n  contents: read\n", "permissions:\n  contents: read\n  id-token: write\n"),
    ("    if: startsWith(github.ref, 'refs/tags/py-v')\n", ""),
    ("${TAG#py-v}", "${TAG}"),
    ("            exit 1\n", ""),
    ("pyrmathhthx-*) ;;", "*) ;;"),
    ("pattern: wheels-*", "pattern: wheel"),
    ("packages-dir: dist", "packages-dir: wheelhouse"),
    ("      name: pypi\n", "      name: release\n"),
    ("9000827ccba6bdab643e8b6fd33ac0654aef8333", "v8"),
    (" # v7.0.2", ""),
    ("  publish:\n", "  upload:\n"),
    ("          name: extra-sdist\n", "          name: wheels-sdist\n"),
    ("name: extra-freethreaded-", "name: wheels-freethreaded-"),
    ("--features free-threaded -i python", "-i python"),
    ("  sdist:\n", "  source:\n"),
    ("- os: macos-15-intel\n", "- os: macos-13\n"),
    ("- os: macos-15\n", "- os: macos-14\n"),
    ("bash tools/python/stage_licences.sh\n", "true\n"),
    ("python -I tools/python/check_wheel_licences.py wheelhouse\n", "true\n"),
)


def self_test(text: str) -> list[str]:
    """Return the failures: the real file must pass and each mutation must fail."""
    failures = []
    if check(text):
        failures.append("the real workflow does not pass")
    for old, new in MUTATIONS:
        if old not in text:
            failures.append(f"mutation source not found: {old!r}")
        elif not check(text.replace(old, new, text.count(old))):
            failures.append(f"mutation not rejected: {old!r} -> {new!r}")
    return failures


def main() -> int:
    """Check the workflow, or run the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    cargo = CARGO.read_text(encoding="utf-8")
    pyproject = PYPROJECT.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(text) + self_test_version(cargo, pyproject)
        for failure in failures:
            print(f"check_wheels_workflow self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        count = len(MUTATIONS) + 1
        print(f"check_wheels_workflow self-test: {count} mutations rejected")
        return 0
    errors = check(text)
    for error in errors:
        print(f"gate: ERROR: {WORKFLOW}: {error}", file=sys.stderr)
    # Every workflow file, not only wheels.yml, must avoid the retired runners.
    retired = []
    for path in sorted(pathlib.Path(".github/workflows").glob("*.yml")):
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            found = RETIRED_RUNNER.search(line)
            if found:
                retired.append(f"gate: ERROR: {path}:{number}: retired runner {found.group(0)}")
    for error in retired:
        print(error, file=sys.stderr)
    if report_version(cargo, pyproject) or errors or retired:
        return 1
    print(f"{WORKFLOW}: trigger, jobs, permissions, version check and pins are correct")
    return 0


if __name__ == "__main__":
    sys.exit(main())
