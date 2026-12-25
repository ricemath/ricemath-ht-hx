"""Coverage checker: C uncertainty forms (`_u` or `_propagate`) against the Ada specifications.

Lists the functions of the header that have no same-name Ada function taking a Measured.
The list is calculated at each run and stored nowhere. Exit 1 when a name is missing, else 0.
Standard library only.
"""

import argparse
import pathlib
import re
import sys
from collections.abc import Mapping, Sequence

# Functions that cannot have an Ada form: name -> reason. "Not written yet" is not a reason.
EXCEPTIONS: dict[str, str] = {}

BAD_REASONS = {"", "not written yet"}


def validate_exceptions(entries: Mapping[str, str]) -> list[str]:
    """Return the names whose reason is empty or 'Not written yet'."""
    return [
        n
        for n, r in entries.items()
        if r.strip().rstrip(".").lower() in BAD_REASONS
    ]


FORM = re.compile(r"\brm_hx_([a-z0-9_]+?)_(?:u|propagate)(_f32)?\s*\(")


def header_functions(header_dir: str) -> list[str]:
    """Sorted f64 names with an uncertainty form; the f32 form counts with its f64 form."""
    names: set[str] = set()
    for path in sorted(pathlib.Path(header_dir).glob("*.h")):
        names.update(m.group(1) for m in FORM.finditer(path.read_text(encoding="utf-8")))
    return sorted(names)


FUNCTION = re.compile(
    r"\bfunction\s+([A-Za-z0-9_]+)\s*(?:\(((?:(?!\breturn\b|\bfunction\b).)*?)\)\s*)?"
    r"return\s+Measured_Result",
    re.DOTALL | re.IGNORECASE,
)


def ada_functions(ada_dir: str) -> set[str]:
    """Lower-case names of functions in the measured packages that take a Measured input."""
    found: set[str] = set()
    for path in pathlib.Path(ada_dir).rglob("*.ads"):
        text = path.read_text(encoding="utf-8")
        if "Measured" not in text:
            continue
        found.update(m.group(1).lower() for m in FUNCTION.finditer(text))
    return found


PLAIN = re.compile(
    r"\bfunction\s+([A-Za-z0-9_]+)\s*(?:\(([^)]*)\)\s*)?return\s+([A-Za-z0-9_.]+)",
    re.IGNORECASE,
)


def plain_functions(ada_dir: str) -> set[str]:
    """Lower-case names of Ada functions in ada/src that do not return a Measured_Result."""
    found: set[str] = set()
    for path in pathlib.Path(ada_dir).rglob("*.ads"):
        text = re.sub(r"--[^\n]*", "", path.read_text(encoding="utf-8"))
        for m in PLAIN.finditer(text):
            if m.group(3).lower() != "measured_result":
                found.add(m.group(1).lower())
    return found


def missing_plain(
    header_dir: str, ada_dir: str, exceptions: Mapping[str, str] | None = None
) -> list[str]:
    """Return the sorted names of header functions that have no plain Ada function."""
    exceptions = EXCEPTIONS if exceptions is None else exceptions
    have = plain_functions(ada_dir)
    return [n for n in header_functions(header_dir) if n not in exceptions and n not in have]


def missing(
    header_dir: str,
    ada_dir: str,
    half: str | None = None,
    exceptions: Mapping[str, str] | None = None,
) -> list[str]:
    """Return the sorted names of the selected functions that Ada does not have."""
    exceptions = EXCEPTIONS if exceptions is None else exceptions
    names = [n for n in header_functions(header_dir) if n not in exceptions]
    if half == "first":
        names = names[: (len(names) + 1) // 2]
    elif half == "second":
        names = names[(len(names) + 1) // 2 :]
    have = ada_functions(ada_dir)
    return [n for n in names if n not in have]


def main(argv: Sequence[str] | None = None) -> int:
    """Run the checker and return the exit code."""
    root = pathlib.Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--header-dir", default=str(root / "capi" / "include"))
    ap.add_argument("--ada-dir", default=str(root / "ada"))
    ap.add_argument("--half", choices=["first", "second"], default=None)
    ap.add_argument(
        "--plain",
        action="store_true",
        help="list the functions with no plain Ada function (not Measured_Result)",
    )
    args = ap.parse_args(argv)
    bad = validate_exceptions(EXCEPTIONS)
    if bad:
        names = ", ".join(sorted(bad))
        print(
            f"error: exception entry with an empty or 'Not written yet' reason: {names}",
            file=sys.stderr,
        )
        return 2
    if args.plain:
        gone = missing_plain(args.header_dir, args.ada_dir)
    else:
        gone = missing(args.header_dir, args.ada_dir, args.half)
    for n in gone:
        print(n)
    return 1 if gone else 0


if __name__ == "__main__":
    sys.exit(main())
