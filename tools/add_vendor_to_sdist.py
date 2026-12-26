"""Add the checked copy of the shared number crate to the pyrmathhthx source package.

Usage: python3 -I tools/add_vendor_to_sdist.py <folder with the .tar.gz>

maturin cannot take a folder outside python/, and the `[patch.crates-io]` line of Cargo.toml points
to vendor/generated/num-core. This tool adds that folder (the files named in its SNAPSHOT file, and
SNAPSHOT) to the archive, under the archive's top folder. Standard library only.
"""

import gzip
import io
import sys
import tarfile
from pathlib import Path

VENDOR = "vendor/generated/num-core"


def vendor_files(repo: Path) -> list[Path]:
    """Return the files of the vendored crate (each a regular file, no link)."""
    root = repo / VENDOR
    files = sorted(p for p in root.rglob("*") if p.is_file() and not p.is_symlink())
    return files


def add(archive: Path, repo: Path) -> None:
    """Rewrite the archive with the vendored crate added (it replaces an older copy)."""
    with tarfile.open(archive, "r:gz") as old:
        members = [(m, old.extractfile(m).read() if m.isfile() else None) for m in old.getmembers()]
    top = members[0][0].name.split("/", 1)[0]
    prefix = f"{top}/{VENDOR}"
    kept = [(m, data) for m, data in members if not (m.name == prefix or m.name.startswith(prefix + "/"))]
    raw = io.BytesIO()
    with gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as gz:
        with tarfile.open(fileobj=gz, mode="w", format=tarfile.PAX_FORMAT) as new:
            for member, data in kept:
                new.addfile(member, io.BytesIO(data) if data is not None else None)
            for path in vendor_files(repo):
                info = tarfile.TarInfo(f"{top}/{VENDOR}/{path.relative_to(repo / VENDOR).as_posix()}")
                content = path.read_bytes()
                info.size = len(content)
                info.mode = 0o644
                new.addfile(info, io.BytesIO(content))
    archive.write_bytes(raw.getvalue())


def main() -> int:
    """Add the vendored crate to the one archive in the folder."""
    archives = sorted(Path(sys.argv[1]).glob("pyrmathhthx-*.tar.gz"))
    if len(archives) != 1:
        print(f"add_vendor_to_sdist: expected one archive, found {len(archives)}", file=sys.stderr)
        return 1
    add(archives[0], Path(__file__).resolve().parent.parent)
    return 0


if __name__ == "__main__":
    sys.exit(main())
