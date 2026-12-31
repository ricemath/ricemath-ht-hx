# Rule: in the files of tools/exact_scope.txt an exact number is a fraction of two integers,
# never rounded decimal text. A decimal literal in the code (before a line `#[cfg(test)]`)
# passes when its value is an integer or has a power of two as its denominator, or when a mark
# gives the reason. Marks (each needs text after the colon):
#   `// cited: SOURCE` on the line, or `// cited-begin: SOURCE` ... `// cited-end`: measured number
#   `// exact-ok: REASON` on the line: a tolerance or a limit of an algorithm
#   `// exact-ok-begin: REASON` ... `// exact-ok-end`: a table of constants with a formula
"""Check that decimal literals in the scoped Rust files are exact or marked."""

from __future__ import annotations

import bisect
import string
import sys
from fractions import Fraction
from pathlib import Path

SCOPE_FILE = "tools/exact_scope.txt"
CFG_TEST = "#[cfg(test)]"
IDENT_CHARS = frozenset("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_")
IDENT_START = frozenset("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_")
DIGITS = frozenset(string.digits)
MARKS = ("cited", "exact-ok")


def skip_line_comment(s: str, i: int) -> int:
    """Return the index of the end of the line that holds a `//` comment at i."""
    j = s.find("\n", i)
    return len(s) if j < 0 else j


def skip_block_comment(s: str, i: int) -> int:
    """Return the index after the (nested) block comment that starts at i."""
    depth = 0
    n = len(s)
    while i < n:
        if s.startswith("/*", i):
            depth += 1
            i += 2
        elif s.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return n


def skip_string(s: str, i: int) -> int:
    """Return the index after the string literal whose opening quote is at i."""
    n = len(s)
    i += 1
    while i < n:
        if s[i] == "\\":
            i += 2
        elif s[i] == '"':
            return i + 1
        else:
            i += 1
    return n


def raw_string_end(s: str, i: int) -> int | None:
    """Return the end of a raw string that starts at i, or None when none starts there."""
    j = i
    if s.startswith("br", j):
        j += 2
    elif s[j] == "r":
        j += 1
    else:
        return None
    hashes = 0
    while j < len(s) and s[j] == "#":
        hashes += 1
        j += 1
    if j >= len(s) or s[j] != '"':
        return None
    close = '"' + "#" * hashes
    k = s.find(close, j + 1)
    return len(s) if k < 0 else k + len(close)


def skip_quote(s: str, i: int) -> int:
    """Return the index after a character literal at i, or after the `'` of a lifetime."""
    if s.startswith("'\\", i):
        k = s.find("'", i + 3)
        return len(s) if k < 0 else k + 1
    if s[i + 2 : i + 3] == "'":
        return i + 3
    return i + 1


def take(s: str, i: int, chars: frozenset[str]) -> int:
    """Return the first index at or after i whose character is not in chars."""
    while i < len(s) and s[i] in chars:
        i += 1
    return i


def scan_exponent(s: str, i: int) -> int:
    """Return the index after an exponent part at i, or i when there is none."""
    if i >= len(s) or s[i] not in "eE":
        return i
    j = i + 1
    if j < len(s) and s[j] in "+-":
        j += 1
    if j < len(s) and s[j] in DIGITS:
        return take(s, j, DIGITS | {"_"})
    return i


def has_fraction_dot(s: str, i: int) -> bool:
    """Tell whether the `.` at i is a decimal point of a number."""
    if i >= len(s) or s[i] != ".":
        return False
    nxt = s[i + 1 : i + 2]
    return nxt != "." and nxt not in IDENT_START


def scan_number(s: str, i: int, *, tuple_index: bool) -> tuple[int, str | None]:
    """Scan the number token at i; return its end and its text when it is a decimal literal."""
    if tuple_index:
        return take(s, i, DIGITS), None
    if s[i] == "0" and s[i + 1 : i + 2] in ("x", "o", "b"):
        return take(s, i + 2, IDENT_CHARS), None
    j = take(s, i, DIGITS | {"_"})
    decimal = False
    if has_fraction_dot(s, j):
        decimal = True
        j = take(s, j + 1, DIGITS | {"_"})
    k = scan_exponent(s, j)
    decimal = decimal or k != j
    end = take(s, k, IDENT_CHARS)
    suffix = s[k:end].lstrip("_")
    decimal = decimal or suffix in ("f32", "f64")
    return end, (s[i:end] if decimal else None)


def literal_value(text: str) -> Fraction:
    """Return the exact decimal value of a decimal literal text."""
    body = text.replace("_", "")
    for suffix in ("f32", "f64"):
        body = body.removesuffix(suffix)
    if body.endswith("."):
        body += "0"
    body = body.replace(".e", ".0e").replace(".E", ".0E")
    return Fraction(body)


def is_exact(text: str) -> bool:
    """Tell whether a decimal literal is an integer or has a power of two as denominator."""
    den = literal_value(text).denominator
    return den & (den - 1) == 0


def after_dot(s: str, i: int) -> bool:
    """Tell whether the code before i ends in a single `.` (a tuple index follows)."""
    j = i - 1
    while j >= 0 and s[j] in " \t":
        j -= 1
    return j >= 0 and s[j] == "." and s[j - 1 : j] != "."


def scan_code(s: str) -> tuple[list[tuple[int, str]], dict[int, str]]:
    """Return decimal literals as (offset, text) and line comments as {offset: text}."""
    lits: list[tuple[int, str]] = []
    comments: dict[int, str] = {}
    i, n = 0, len(s)
    while i < n:
        i = scan_step(s, i, lits, comments)
    return lits, comments


def scan_step(s: str, i: int, lits: list[tuple[int, str]], comments: dict[int, str]) -> int:
    """Handle the token at i and return the index of the next one."""
    c = s[i]
    if s.startswith("//", i):
        end = skip_line_comment(s, i)
        comments[i] = s[i + 2 : end]
        return end
    if c in "/\"'":
        return scan_quoted(s, i)
    if c in DIGITS:
        end, text = scan_number(s, i, tuple_index=after_dot(s, i))
        if text is not None:
            lits.append((i, text))
        return end
    if c in IDENT_START:
        return scan_ident(s, i)
    return i + 1


def scan_quoted(s: str, i: int) -> int:
    """Skip a block comment, a string or a quote at i; step over a lone `/`."""
    if s[i] == "/":
        return skip_block_comment(s, i) if s.startswith("/*", i) else i + 1
    return skip_string(s, i) if s[i] == '"' else skip_quote(s, i)


def scan_ident(s: str, i: int) -> int:
    """Return the index after the identifier, raw string or byte string that starts at i."""
    if s[i] in "rb":
        end = raw_string_end(s, i)
        if end is not None:
            return end
        if s.startswith('b"', i):
            return skip_string(s, i + 1)
    return take(s, i, IDENT_CHARS)


def code_part(text: str) -> str:
    """Return the text before the first line that is `#[cfg(test)]`."""
    pos = 0
    for line in text.split("\n"):
        if line.strip() == CFG_TEST:
            return text[:pos]
        pos += len(line) + 1
    return text


def mark_text(comment: str, name: str) -> str | None:
    """Return the text after `name:` when the comment starts with it, else None."""
    body = comment.strip()
    if body.startswith(name + ":"):
        return body[len(name) + 1 :].strip()
    return None


def range_lines(text_lines: dict[int, str], kind: str, last: int) -> tuple[set[int], list[int]]:
    """Return the lines inside begin/end ranges of a mark kind and the lines of empty marks."""
    inside: set[int] = set()
    empty: list[int] = []
    active = False
    for line in range(1, last + 1):
        comment = text_lines.get(line, "")
        if comment.strip() == kind + "-end" or comment.strip().startswith(kind + "-end "):
            active = False
            continue
        if active:
            inside.add(line)
        begin = mark_text(comment, kind + "-begin")
        if begin is not None:
            active = True
            if not begin:
                empty.append(line)
    return inside, empty


def line_marks(text_lines: dict[int, str], last: int) -> tuple[dict[str, set[int]], list[int]]:
    """Return, for each mark, the lines it covers, and the lines with a mark of no text."""
    covered: dict[str, set[int]] = {}
    empty: list[int] = []
    for kind in MARKS:
        inside, bad = range_lines(text_lines, kind, last)
        single = set()
        for line, comment in text_lines.items():
            text = mark_text(comment, kind)
            if text is not None:
                single.add(line)
                if not text:
                    bad.append(line)
        covered[kind] = inside | single
        empty.extend(bad)
    return covered, empty


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the Rust text of file name."""
    code = code_part(text)
    starts = [m for m, ch in enumerate(code) if ch == "\n"]

    def line_of(offset: int) -> int:
        return bisect.bisect_left(starts, offset) + 1

    lits, comments = scan_code(code)
    by_line = {line_of(off): body for off, body in comments.items()}
    covered, empty = line_marks(by_line, len(starts) + 1)
    errors = [f"{name}:{line}: mark has no text after the colon" for line in sorted(set(empty))]
    for off, lit in lits:
        line = line_of(off)
        if is_exact(lit) or any(line in covered[kind] for kind in MARKS):
            continue
        errors.append(f"{name}:{line}: literal {lit} is not exact; use a fraction or mark")
    return sorted(errors)


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1;",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\nlet a = 0.3;\n// exact-ok-end",
    "let a = [7, 0xFF, 0b1, 0o7, 1_000];",
    "let a = pair.0 + pair.1.0; let b = 1..2; let c = 1.max(2); let d = 3u8;",
    'let a = "0.1"; // 0.1\n/* a /* 0.1 */ 0.2 */ let r = r#"0.3"#;',
    "let a = 3f64 + 2_f32 + 1_000.5;",
    "let a = 1.0;\n#[cfg(test)]\nlet b = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '0'; let d = '\\n'; let e = b\"0.1\";",
]
FAIL_CASES = [
    "let a = 0.3333333333333333;",
    "let a = 0.1_f64;",
    "let a = 0.1f32;",
    "let a = 1e-7;",
    "let a = 2.5e-3;",
    "let a = 3.1_41;",
    "let a = 1_000.1;",
    "let a = 1.1e0;",
    "let a = 0.1; // cited:",
    "let a = 0.1; // exact-ok:",
    "// cited-begin:\nlet a = 1;",
    "// cited-end\nlet a = 0.1;",
    "let a = 0.1; // note: cited: x",
    "// cited-begin: S\n// cited-end\nlet a = 0.1;",
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = [c for c in PASS_CASES if check_text("t.rs", c)]
    bad += [c for c in FAIL_CASES if not check_text("t.rs", c)]
    first = check_text("t.rs", "let a = 1;\nlet b = 0.3333333333333333;")
    expect = "t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if first != [expect]:
        bad.append(f"message form: {first}")
    for case in bad:
        print(f"check_exact_numbers self-test: wrong result for {case!r}")
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def read_scope(path: str = SCOPE_FILE) -> list[str]:
    """Return the paths of the scope file; stop the check on a path that is not a file."""
    names = [ln.strip() for ln in Path(path).read_text(encoding="utf-8").splitlines()]
    names = [n for n in names if n]
    for name in names:
        if not Path(name).is_file():
            print(f"check_exact_numbers: scope path is not a file: {name}")
            sys.exit(1)
    return names


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the scope; return the exit code."""
    if argv == ["--self-test"]:
        return self_test()
    errors: list[str] = []
    for name in read_scope():
        errors.extend(check_text(name, Path(name).read_text(encoding="utf-8")))
    for err in errors:
        print(err)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
