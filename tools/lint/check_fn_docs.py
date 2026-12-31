"""Check required rustdoc headings on public functions using only the standard library.

Scan src recursively, ignoring comments and string literals as Rust code. Only unrestricted
`pub fn` items (including qualified functions) count. Documentation must be attached as
/// comments; attributes may intervene. Headings inside Markdown fences do not count.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes))'
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[\da-fA-F]+\}|x[\da-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<line>//[^\n]*)|(?P<block>/\*)|(?P<space>\s+)"
    r"|(?P<code>->|[A-Za-z_]\w*|.)",
)


def tokens(source: str) -> list[tuple[str, int]]:
    """Retain code and outer line docs, with offsets for diagnostics."""
    result = []
    position = 0
    while match := TOKEN.match(source, position):
        position = match.end()
        kind = match.lastgroup
        if kind == "block":
            # Rust block comments can nest; skip through the matching closing marker.
            start = position
            depth = 1
            position = len(source)
            for marker in re.finditer(r"/\*|\*/", source[start:]):
                depth += 1 if marker[0] == "/*" else -1
                if depth == 0:
                    position = start + marker.end()
                    break
        elif kind == "code" or (kind == "line" and match[0].startswith("///")
                                and not match[0].startswith("////")):
            result.append((match[0], match.start()))
        elif kind in {"raw", "string", "char"}:
            result.append(("<literal>", match.start()))
    return result


def documented_sections(items: list[tuple[str, int]], index: int) -> set[str]:
    """Collect headings from attached line docs, through attributes and outside fences."""
    docs = []
    index -= 1
    while index >= 0 and (items[index][0].startswith("///") or items[index][0] == "]"):
        value = items[index][0]
        if value.startswith("///"):
            docs.append(value[3:].strip())
        else:
            depth = 1
            while index > 0 and depth:
                index -= 1
                depth += (items[index][0] == "]") - (items[index][0] == "[")
            if index == 0 or items[index - 1][0] != "#":
                break
            index -= 1
        index -= 1
    found = set()
    fence = ""
    for line in reversed(docs):
        marker = re.match(r"(`{3,}|~{3,})", line)
        if fence:
            if marker and marker[1][0] == fence[0] and len(marker[1]) >= len(fence):
                fence = ""
        elif marker:
            fence = marker[1]
        elif heading := re.fullmatch(r"# (Usage|Examples|See also|Errors)(?:\s+#+)?", line):
            found.add(heading[1])
    return found


def returns_result(items: list[tuple[str, int]], index: int) -> bool:
    """Recognize a Result return type after the function's argument list."""
    angles = 0
    while index < len(items):
        value = items[index][0]
        if value == "(" and angles == 0:
            break
        angles += (value == "<") - (value == ">")
        index += 1
    depth = 1
    index += 1
    while index < len(items) and depth:
        value = items[index][0]
        depth += (value == "(") - (value == ")")
        index += 1
    if index == len(items) or items[index][0] != "->":
        return False
    index += 1
    # Only the return type's path counts, never Result in arguments or where clauses.
    path = []
    while index < len(items) and (items[index][0].isidentifier() or items[index][0] == ":"):
        path.append(items[index][0])
        index += 1
    return bool(path) and path[-1] == "Result"


def check_source(source: str) -> list[tuple[int, str]]:
    """Return function line numbers and missing-section diagnostics for Rust source."""
    items = tokens(source)
    errors = []
    for index, (value, offset) in enumerate(items):
        if value != "pub":
            continue
        cursor = index + 1
        while cursor < len(items) and items[cursor][0] in {
            "const", "async", "unsafe", "extern", "<literal>",
        }:
            cursor += 1
        if cursor == len(items) or items[cursor][0] != "fn":
            continue
        required = ["Usage", "Examples", "See also"]
        if returns_result(items, cursor + 1):
            required.append("Errors")
        found = documented_sections(items, index)
        missing = [f"# {section}" for section in required if section not in found]
        if missing:
            name = items[cursor + 1][0]
            errors.append((source.count("\n", 0, offset) + 1,
                           f"{name}: missing " + ", ".join(missing)))
    return errors


def main() -> int:
    """Report every missing function section and fail if any are absent."""
    count = 0
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of their plain function.
        if path.is_relative_to(ROOT / "src/generated"):
            continue
        for line, message in check_source(path.read_text(encoding="utf-8")):
            print(f"{path.relative_to(ROOT)}:{line}: {message}")
            count += 1
    if not count:
        print("public function rustdoc sections OK")
    return int(bool(count))


if __name__ == "__main__":
    sys.exit(main())
