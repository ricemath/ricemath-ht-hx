"""Check the pyrmathhthx source package (standard library only).

Usage: python3 -I tools/check_sdist.py <folder with the .tar.gz>
The archive must hold the Rust sources of the root crate, capi/ and python/pyo3/, a lock file and
both licence files, and no built library (.so, .dylib, .dll, .a, .lib, .pyd).
"""

import sys
import tarfile
from pathlib import Path

BUILT = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
NEEDED = ("Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs", "capi/src/lib.rs",
          "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs", "python/pyo3/Cargo.toml",
          "vendor/generated/num-core/Cargo.toml", "vendor/generated/num-core/SNAPSHOT")


def check(names: list[str]) -> list[str]:
    """Return the errors of the member names (empty when the archive is correct)."""
    members = {name.split("/", 1)[1] for name in names if "/" in name}
    errors = [f"missing {need}" for need in NEEDED if need not in members]
    errors += [f"built file {name}" for name in sorted(members) if name.endswith(BUILT)]
    errors += [f"_lib in the archive: {name}" for name in sorted(members) if "/_lib/" in f"/{name}"]
    return errors


def main() -> int:
    """Check the one archive in the folder."""
    archives = sorted(Path(sys.argv[1]).glob("pyrmathhthx-*.tar.gz"))
    if len(archives) != 1:
        print(f"check_sdist: expected one archive, found {len(archives)}", file=sys.stderr)
        return 1
    with tarfile.open(archives[0]) as archive:
        errors = check(archive.getnames())
    for error in errors:
        print(f"check_sdist: {error}", file=sys.stderr)
    if not errors:
        print(f"check_sdist: {archives[0].name} holds the sources and no built library")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
