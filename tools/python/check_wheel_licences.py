"""Check that wheels contain the root licence files in their dist-info licence folder."""

import sys
import zipfile
from pathlib import Path

FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Normalize line endings so Windows-produced copies compare with root files."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: Path, root: Path | None = None) -> list[str]:
    """Return errors for missing wheels, licence entries, or differing licence contents."""
    root = root or Path(__file__).resolve().parents[2]
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        return [f"no wheel files found in {folder}"]
    expected = {name: normalized((root / name).read_bytes()) for name in FILES}
    errors = []
    for wheel in wheels:
        try:
            with zipfile.ZipFile(wheel) as archive:
                names = archive.namelist()
                for name, contents in expected.items():
                    suffix = f".dist-info/licenses/{name}"
                    matches = [path for path in names if path.endswith(suffix)]
                    if not matches:
                        errors.append(f"{wheel}: missing .dist-info/licenses/{name}")
                    elif len(matches) != 1:
                        errors.append(f"{wheel}: duplicate .dist-info/licenses/{name}")
                    elif normalized(archive.read(matches[0])) != contents:
                        errors.append(f"{wheel}: .dist-info/licenses/{name} differs from root")
        except (OSError, zipfile.BadZipFile) as error:
            errors.append(f"{wheel}: cannot read wheel: {error}")
    return errors


def main() -> int:
    """Run wheel licence checks for the folder named on the command line."""
    if len(sys.argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    errors = check(Path(sys.argv[1]))
    for error in errors:
        print(f"check_wheel_licences: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_wheel_licences: wheels in {sys.argv[1]} carry all root licence files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
