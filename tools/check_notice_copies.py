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


def main() -> int:
    """Return 0 when every copy command and every present copy agrees with the root files."""
    errors = []
    for relative, command in COPIES.items():
        if command not in (ROOT / relative).read_text(encoding="utf-8"):
            errors.append(f"{relative} does not copy the licence files: {command}")
    npm = json.loads((ROOT / "wasm/js/package.json").read_text(encoding="utf-8"))
    for name in FILES:
        if name not in npm["files"]:
            errors.append(f"wasm/js/package.json files does not list {name}")
    pyproject = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    if 'license-files = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]' not in pyproject:
        errors.append("python/pyproject.toml license-files does not name the three files")
    for folder in ("python", "wasm/js"):
        for name in FILES:
            copy = ROOT / folder / name
            if copy.is_file() and copy.read_bytes() != (ROOT / name).read_bytes():
                errors.append(f"{folder}/{name} differs from the root {name}")
    for line in errors:
        print("check_notice_copies: " + line, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
