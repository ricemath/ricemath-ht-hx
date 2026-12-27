"""Check that every package that carries the licence files also carries NOTICE.

The three files (LICENSE-MIT, LICENSE-APACHE, NOTICE) must be copied into the wheel source folder
python/, the npm folder wasm/js/ and the C archive, and each copy must equal the root file.
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
COPIES = {
    "wasm/build-npm.sh": "cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/",
    ".github/workflows/c-release.yml": 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"',
    ".github/workflows/wheels.yml": "cp ../LICENSE-MIT ../LICENSE-APACHE ../NOTICE .",
}


def copy_errors() -> list[str]:
    """Return one message for each copy command that is missing from its script."""
    return [
        f"{relative} does not copy the licence files: {command}"
        for relative, command in COPIES.items()
        if command not in (ROOT / relative).read_text(encoding="utf-8")
    ]


def npm_errors() -> list[str]:
    """Return one message for each licence file that wasm/js/package.json does not list."""
    npm = json.loads((ROOT / "wasm/js/package.json").read_text(encoding="utf-8"))
    listed = npm["files"]
    return [
        f"wasm/js/package.json files does not list {name}" for name in FILES if name not in listed
    ]


def pyproject_errors() -> list[str]:
    """Return a message when python/pyproject.toml does not name the three licence files."""
    pyproject = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    if 'license-files = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]' in pyproject:
        return []
    return ["python/pyproject.toml license-files does not name the three files"]


def differs_errors() -> list[str]:
    """Return one message for each present copy that differs from its root file."""
    return [
        f"{folder}/{name} differs from the root {name}"
        for folder in ("python", "wasm/js", "go")
        for name in FILES
        if (ROOT / folder / name).is_file()
        and (ROOT / folder / name).read_bytes() != (ROOT / name).read_bytes()
    ]


def main() -> int:
    """Return 0 when every copy command and every present copy agrees with the root files."""
    errors = copy_errors() + npm_errors() + pyproject_errors() + differs_errors()
    for line in errors:
        print("check_notice_copies: " + line, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
