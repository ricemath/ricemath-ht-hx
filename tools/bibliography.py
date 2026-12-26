"""Register of sources and methods (standard library only).

python3 -I tools/bibliography.py --check
    fail, with the name and what to write, when the register is wrong
python3 -I tools/bibliography.py --write
    write works.bib, the bibliography page, the `# References` part of each rustdoc,
    the Sources line of docs/pages/functions.md and the README line
Options: --root DIR (default: the repository) and --scope FILE (repeatable; default: SCOPE below).
Form of the files: docs/bibliography/README.md.
"""

import argparse
import pathlib
import re
import sys
import tomllib
from typing import NamedTuple

HERE = pathlib.Path(__file__).resolve().parent.parent
SCOPE = [
    "src/batch/kernel.rs", "src/correction.rs", "src/crossflow_both_mixed_f.rs",
    "src/crossflow_inverse.rs", "src/crossflow_mixed.rs", "src/crossflow_unmixed.rs", "src/flow.rs",
    "src/flow_inverse.rs", "src/lmtd.rs", "src/rating.rs", "src/shell_f_h.rs", "src/shell_j_x.rs",
    "src/shell_tube.rs", "src/uncertain.rs",
]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
RANK = {"none": 0, "via": 1, "direct": 2}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}


class Reg(NamedTuple):
    """The register: repository root, works, function entries and the gap list."""

    root: pathlib.Path
    works: dict
    functions: dict
    gaps: dict


def slug(heading: str) -> str:
    """Return the anchor of a heading, as GitHub makes it."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def load_toml(path: pathlib.Path) -> dict:
    """Read a TOML file."""
    with path.open("rb") as handle:
        return tomllib.load(handle)


def discover(root: pathlib.Path, scope: list[str]) -> dict[str, tuple[str, int]]:
    """Find public functions of the scope files: name -> (file, line index).

    Methods are `Type::method`.
    """
    found: dict[str, tuple[str, int]] = {}
    for rel in scope:
        lines = (root / rel).read_text().split("\n")
        owner = None
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            m = re.match(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{", line)
            if m:
                owner = m.group(1)
            elif line.startswith("}"):
                owner = None
            m = re.match(r"^pub (?:const )?fn (\w+)", line)
            if m:
                found[m.group(1)] = (rel, i)
                continue
            m = re.match(r"^    pub (?:const )?fn (\w+)", line)
            if m and owner:
                found[f"{owner}::{m.group(1)}"] = (rel, i)
    return found


def lookup(functions: dict, name: str) -> dict | None:
    """Return the entry for a function name, or the `Type::*` entry, or None."""
    if name in functions:
        return functions[name]
    if "::" in name:
        return functions.get(f"{name.split('::', maxsplit=1)[0]}::*")
    return None


def sections(root: pathlib.Path, method: str) -> str | None:
    """Return the text of the section that `method` (`docs/methods/x.md#anchor`) names, or None."""
    path, _, anchor = method.partition("#")
    file = root / path
    if not file.is_file():
        return None
    text = file.read_text()
    parts = re.split(r"(?m)^(#{1,6}) (.+)$", text)
    for i in range(1, len(parts) - 2, 3):
        if slug(parts[i + 1]) == anchor:
            return parts[i + 2]
    return None


def complete(
    root: pathlib.Path, functions: dict, name: str, entry: dict, seen: tuple[str, ...] = (),
) -> tuple[bool, str]:
    """Say whether an entry is complete, and if not, why."""
    kind = entry.get("kind")
    if kind in ("definition", "derived"):
        body = sections(root, entry.get("method", ""))
        key = "Definition:" if kind == "definition" else "Derivation:"
        if body is not None and re.search(rf"(?m)^{key}", body):
            return True, ""
        return False, f"no `{key}` line in the section"
    if kind == "same-as":
        other = entry.get("of", "")
        if other in seen or other not in functions:
            return False, f"`of = {other}` is not a function of the register"
        return complete(root, functions, other, functions[other], (*seen, name))
    for ref in entry.get("refs", []):
        if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") != "missing":
            return True, ""
    return False, "no ref with a locator that was read"


def read_lines(path: pathlib.Path) -> list[str]:
    """Return the non-blank lines of a file, or none when the file is missing."""
    if not path.is_file():
        return []
    return [line for line in path.read_text().split("\n") if line.strip()]


def load(root: pathlib.Path) -> tuple[Reg, set[str]]:
    """Read the register and the first gap list."""
    works = load_toml(root / "docs/bibliography/works.toml")
    functions = load_toml(root / "docs/bibliography/functions.toml")
    gap_lines = read_lines(root / "docs/missing-citations.txt")
    gaps = dict(line.split("\t", 1) for line in gap_lines if "\t" in line)
    first = set(read_lines(root / "docs/bibliography/first-gaps.txt"))
    return Reg(root, works, functions, gaps), first


def check_ref(name: str, ref: dict, works: dict) -> list[str]:
    """Check one ref of an entry."""
    work = ref.get("work")
    if work not in works:
        return [f"{name}: ref names work {work!r} that is not in works.toml; add it"]
    read, locator = ref.get("read"), ref.get("locator", "missing")
    tests = [
        (read not in READS, "read must be direct, via or none"),
        (ref.get("role") not in ROLES, f"role must be one of {sorted(ROLES)}"),
        (
            read == "via" and ref.get("via") not in works,
            "read via needs `via` = a key of works.toml",
        ),
        (
            read in ("direct", "via") and locator == "missing",
            "a direct or via ref needs a locator (page, section or equation)",
        ),
    ]
    return [f"{name}: ref {work}: {why}" for bad, why in tests if bad]


def check_entry(reg: Reg, name: str, entry: dict, public: dict, types: set) -> list[str]:
    """Check one function entry."""
    errors: list[str] = []
    if name.endswith("::*"):
        if name[:-3] not in types:
            errors.append(f"{name}: type does not exist in src/")
    elif name not in public:
        errors.append(f"{name}: no such public function in src/; remove the entry")
    if entry.get("kind") not in KINDS:
        errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
    method = entry.get("method")
    if entry.get("kind") != "same-as" and not method:
        errors.append(f'{name}: needs `method = "docs/methods/<module>.md#<heading>"`')
    elif method and entry.get("kind") != "same-as" and sections(reg.root, method) is None:
        errors.append(f"{name}: heading missing for method {method}; write that section")
    for ref in entry.get("refs", []):
        errors += check_ref(name, ref, reg.works)
    return errors


def check_gaps(functions: dict, gaps: dict, first: set, public: dict) -> list[str]:
    """Check the gap list."""
    errors: list[str] = []
    for name in gaps:
        if lookup(functions, name) is None and name not in public:
            errors.append(f"{name}: in the gap list but not in src/; remove the line")
        if name not in first:
            errors.append(
                f"{name}: in docs/missing-citations.txt but not in "
                f"docs/bibliography/first-gaps.txt; the list only gets shorter: "
                f"close the gap or write the entry",
            )
    return errors


def check_complete(reg: Reg) -> list[str]:
    """Check that complete entries are out of the gap list and the others are in it."""
    errors: list[str] = []
    functions, gaps = reg.functions, reg.gaps
    for name, entry in functions.items():
        if name.endswith("::*") and not entry.get("method"):
            continue
        ok, why = complete(reg.root, functions, name, entry)
        if ok and name in gaps:
            errors.append(f"{name}: complete but in docs/missing-citations.txt; remove the line")
        if not ok and name not in gaps:
            errors.append(
                f"{name}: not complete ({why}); add `{name}<TAB>reason` to "
                f"docs/missing-citations.txt or write the source or derivation",
            )
    return errors


def check_spec_block(spec: str, block: str, works: dict, functions: dict) -> list[str]:
    """Check the citation of one block of a spec file."""
    work = re.search(r"(?m)^    work: (\S+)", block)
    read = re.search(r"(?m)^    read: (\w+)", block)
    if not work:
        return []
    key = work.group(1)
    if key not in works:
        return [f"{spec}: citation work {key!r} is not in works.toml"]
    if read and RANK.get(read.group(1), 9) > best_read(functions, key):
        return [f"{spec}: read {read.group(1)} is more than the register says for {key}"]
    return []


def check_specs(root: pathlib.Path, works: dict, functions: dict) -> list[str]:
    """Check the citations of all spec files."""
    errors: list[str] = []
    files = sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []
    for spec in files:
        for block in re.split(r"(?m)^  - source:", spec.read_text())[1:]:
            errors += check_spec_block(spec.name, block, works, functions)
    return errors


def work_is_bad(work: dict) -> bool:
    """Say whether a work lacks a required field."""
    return (
        work.get("kind") not in WORK_KINDS
        or not work.get("title")
        or not work.get("authors")
        or "checked" not in work
    )


def check(root: pathlib.Path, scope: list[str]) -> list[str]:
    """Return all errors of the register."""
    reg, first = load(root)
    works, functions, gaps = reg.works, reg.functions, reg.gaps
    public = discover(root, scope)
    types = {n.split("::")[0] for n in public if "::" in n}
    errors = [
        f'{n}: public function with no entry; add ["{n}"] to docs/bibliography/functions.toml '
        f"and a section to docs/methods, or list it in docs/missing-citations.txt"
        for n in public if lookup(functions, n) is None and n not in gaps
    ]
    for name, entry in functions.items():
        errors += check_entry(reg, name, entry, public, types)
    errors.extend(
        f"works.toml [{key}]: needs kind, authors, title, year and checked"
        for key, work in works.items() if work_is_bad(work)
    )
    errors += check_gaps(functions, gaps, first, public)
    errors += check_complete(reg)
    errors += check_specs(root, works, functions)
    for rel, text in render(reg, scope, public).items():
        path = root / rel
        if not path.is_file() or path.read_text() != text:
            errors.append(
                f"{rel}: differs from what --write gives; "
                f"run python3 -I tools/bibliography.py --write",
            )
    return errors


def best_read(functions: dict, work: str) -> int:
    """Return the best read rank that the register gives for a work."""
    ranks = [
        RANK.get(r.get("read"), 0)
        for e in functions.values() for r in e.get("refs", []) if r.get("work") == work
    ]
    return max(ranks, default=0)


def words(ref: dict, works: dict) -> str:
    """Describe a ref in one line."""
    work = works[ref["work"]]
    state = {"direct": "read directly", "none": "not read by the authors of this crate",
             "via": f"read through {ref.get('via', '?')}"}[ref["read"]]
    return (
        f"{', '.join(work['authors'])} ({work.get('year', 'n.d.')}), {work['title']}; "
        f"locator: {ref.get('locator', 'missing')}; {state}"
    )


def status(reg: Reg, name: str, entry: dict) -> str:
    """Return the status word of an entry."""
    ok, _ = complete(reg.root, reg.functions, name, entry)
    return "complete" if ok else f"gap: {reg.gaps.get(name, 'see docs/missing-citations.txt')}"


def references(reg: Reg, name: str, entry: dict, indent: str) -> list[str]:
    """Return the `# References` doc lines of an entry."""
    method = entry.get("method")
    lines = ["# References", ""]
    if method:
        lines.append(f"- Method: `{method}`.")
    lines.append(f"- Kind: {entry['kind']}.")
    lines.extend(f"- {words(ref, reg.works)}." for ref in entry.get("refs", []))
    lines.append(f"- Status: {status(reg, name, entry)}.")
    return [f"{indent}/// {x}".rstrip() for x in lines]


def doc_span(lines: list[str], i: int) -> tuple[int, int, list[str], str]:
    """Start, end, kept doc lines and indent of the doc comment above the item at line i."""
    indent = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
    top = i
    while top > 0 and lines[top - 1].lstrip().startswith("#["):
        top -= 1
    start = top
    while start > 0 and lines[start - 1].lstrip().startswith("///"):
        start -= 1
    block = lines[start:top]
    for j, line in enumerate(block):
        if line.strip() == "/// # References":
            block = block[:j]
            break
    while block and block[-1].strip() == "///":
        block.pop()
    if block:
        block.append(f"{indent}///")
    return start, top, block, indent


def render_source(reg: Reg, rel: str, public: dict) -> str:
    """Return a source file with its `# References` parts written."""
    lines = (reg.root / rel).read_text().split("\n")
    edits = []
    for name, (file, i) in public.items():
        entry = lookup(reg.functions, name)
        if file != rel or entry is None:
            continue
        start, top, block, indent = doc_span(lines, i)
        edits.append((start, top, block + references(reg, name, entry, indent)))
    for start, top, block in sorted(edits, reverse=True):
        lines[start:top] = block
    return "\n".join(lines)


def render(reg: Reg, scope: list[str], public: dict) -> dict[str, str]:
    """Return every generated file: path -> text."""
    out: dict[str, str] = {rel: render_source(reg, rel, public) for rel in scope}
    out["docs/bibliography/works.bib"] = bib(reg.works)
    out["docs/pages/bibliography.md"] = page(reg)
    pages = reg.root / "docs/pages/functions.md"
    if pages.is_file():
        out["docs/pages/functions.md"] = sources_lines(reg, pages.read_text())
    readme = reg.root / "README.md"
    if readme.is_file():
        out["README.md"] = readme_line(readme.read_text(), reg.functions, reg.gaps, public)
    return out


def bib(works: dict) -> str:
    """Return the BibTeX text of the works."""
    kinds = {
        "paper": "article", "book": "book", "report": "techreport", "standard": "misc",
        "dataset": "misc", "web": "misc", "code": "misc",
    }
    chunks = [
        (
            "% Written by tools/bibliography.py --write from docs/bibliography/works.toml. "
            "Do not edit.\n"
        ),
    ]
    for key, w in sorted(works.items()):
        fields = {"author": " and ".join(w["authors"]), "title": w["title"], "year": w.get("year"),
                  "journal": w.get("container") if w["kind"] == "paper" else None,
                  "volume": w.get("volume"), "number": w.get("issue"), "pages": w.get("pages"),
                  "publisher": w.get("publisher"), "edition": w.get("edition"),
                  "doi": w.get("doi"), "url": w.get("url")}
        body = "".join(f"  {k} = {{{v}}},\n" for k, v in fields.items() if v)
        chunks.append(f"@{kinds[w['kind']]}{{{key},\n{body}}}\n")
    return "\n".join(chunks)


def page(reg: Reg) -> str:
    """Return the bibliography page."""
    works, functions, gaps = reg.works, reg.functions, reg.gaps
    intro = (
        "Written by `tools/bibliography.py --write`. Each public function of the checked modules "
        "shows its method and its sources. A gap stays visible until it is closed."
    )
    out = ["# Sources and methods", "", intro, "", "## Works", ""]
    for key, w in sorted(works.items()):
        users = [
            (n, r) for n, e in sorted(functions.items())
            for r in e.get("refs", []) if r["work"] == key
        ]
        best = max((RANK[r["read"]] for _, r in users), default=0)
        state = {
            0: "nobody read this work for this crate",
            1: "read through another work",
            2: "read directly",
        }[best]
        publisher = f", {w['publisher']}" if w.get("publisher") else ""
        head = (f"{', '.join(w['authors'])} ({w.get('year', 'n.d.')}), *{w['title']}*{publisher}. "
                f"Kind: {w['kind']}. Checked: {w['checked']}.")
        out += [
            f"### {key}", "", head, "", f"Read state: {state}.", "", "Functions that use it:", "",
        ]
        out += [
            f"- `{n}`: role {r['role']}, locator {r.get('locator', 'missing')}, read {r['read']}"
            for n, r in users
        ] or ["- none"]
        out.append("")
    out += ["## Functions that are not complete", ""]
    out += [f"- `{n}`: {why}" for n, why in sorted(gaps.items())] or ["- none"]
    out.append("")
    return "\n".join(out)


def sources_lines(reg: Reg, text: str) -> str:
    """Return the functions page with the Sources lines written."""
    works, functions = reg.works, reg.functions
    lines = text.split("\n")
    out: list[str] = []
    name = None
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("### "):
            name = line[4:].strip().strip("`")
        if name and line.startswith("**Sources:**"):
            i += 1
            if i < len(lines) and lines[i] == "":
                i += 1
            continue
        out.append(line)
        if name and line.startswith("**Method:**") and name in functions:
            e = functions[name]
            link = e["method"].replace("docs/methods/", "../methods/")
            refs = "; ".join(words(r, works) for r in e.get("refs", [])) or "no outside source"
            text = (
                f"**Sources:** how it works: [method section]({link}). Kind: {e['kind']}. {refs}. "
                f"Status: {status(reg, name, e)}."
            )
            out += ["", text]
        i += 1
    return "\n".join(out)


def readme_line(text: str, functions: dict, gaps: dict, public: dict) -> str:
    """Return the README with the bibliography line written."""
    total = len(public)
    done = sum(1 for n in public if lookup(functions, n) is not None and n not in gaps)
    line = (
        f"Sources and methods: {done} of {total} public functions in the checked modules have a "
        f"complete source or derivation; the others are listed in the "
        f"[bibliography](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/bibliography.md)."
    )
    return re.sub(
        r"(?m)^<!-- bibliography -->\n.*\n", lambda _: f"<!-- bibliography -->\n{line}\n", text,
    )


def main() -> int:
    """Run the check or the write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(HERE))
    ap.add_argument("--scope", action="append")
    args = ap.parse_args()
    root = pathlib.Path(args.root)
    scope = args.scope or SCOPE
    if args.write:
        reg, _ = load(root)
        for rel, text in render(reg, scope, discover(root, scope)).items():
            (root / rel).write_text(text)
        return 0
    errors = check(root, scope)
    for e in errors:
        print(f"bibliography: {e}", file=sys.stderr)
    if not errors:
        print("bibliography: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
