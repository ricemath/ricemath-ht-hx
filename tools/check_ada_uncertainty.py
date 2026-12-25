#!/usr/bin/env python3
"""Coverage checker: C uncertainty forms (`_u` or `_propagate`) against the Ada package specifications.

Lists the functions of the header that have no same-name Ada function taking a Measured.
The list is calculated at each run and stored nowhere. Exit 1 when a name is missing, else 0.
Standard library only.
"""
import argparse
import pathlib
import re
import sys

# Functions that cannot have an Ada form: name -> reason. "Not written yet" is not a reason.
EXCEPTIONS = {}

BAD_REASONS = {"", "not written yet"}


def validate_exceptions(entries):
    """Return the names whose reason is empty or 'Not written yet'."""
    return [n for n, r in entries.items() if (r or "").strip().rstrip(".").lower() in BAD_REASONS]


FORM = re.compile(r"\brm_hx_([a-z0-9_]+?)_(?:u|propagate)(_f32)?\s*\(")


def header_functions(header_dir):
    """Sorted f64 names with an uncertainty form; the f32 form counts with its f64 form."""
    names = set()
    for path in sorted(pathlib.Path(header_dir).glob("*.h")):
        for m in FORM.finditer(path.read_text(encoding="utf-8")):
            names.add(m.group(1))
    return sorted(names)


def ada_functions(ada_dir):
    """Lower-case names of functions in the measured packages that take a Measured input."""
    found = set()
    for path in pathlib.Path(ada_dir).rglob("*.ads"):
        text = path.read_text(encoding="utf-8")
        if "Measured" not in text:
            continue
        for m in re.finditer(r"\bfunction\s+([A-Za-z0-9_]+)\s*(?:\(([^;]*?)\)\s*)?return\s+Measured_Result", text, re.DOTALL | re.IGNORECASE):
            found.add(m.group(1).lower())
    return found


def missing(header_dir, ada_dir, half=None, exceptions=None):
    exceptions = EXCEPTIONS if exceptions is None else exceptions
    names = [n for n in header_functions(header_dir) if n not in exceptions]
    if half == "first":
        names = names[: (len(names) + 1) // 2]
    elif half == "second":
        names = names[(len(names) + 1) // 2:]
    have = ada_functions(ada_dir)
    return [n for n in names if n not in have]


def main(argv=None):
    root = pathlib.Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--header-dir", default=str(root / "capi" / "include"))
    ap.add_argument("--ada-dir", default=str(root / "ada"))
    ap.add_argument("--half", choices=["first", "second"], default=None)
    args = ap.parse_args(argv)
    bad = validate_exceptions(EXCEPTIONS)
    if bad:
        print("error: exception entry with an empty or 'Not written yet' reason: " + ", ".join(sorted(bad)), file=sys.stderr)
        return 2
    gone = missing(args.header_dir, args.ada_dir, args.half)
    for n in gone:
        print(n)
    return 1 if gone else 0


if __name__ == "__main__":
    sys.exit(main())
