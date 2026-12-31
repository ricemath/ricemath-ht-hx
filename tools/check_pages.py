"""Check the shared function text and marked user pages without external packages."""

import argparse
import re
from collections.abc import Callable
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-ht-hx/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}]({BASE}{path})" for label, path in (
        ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
        ("COBOL", "cobol/README.md"),
    )
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap")
LANGUAGE_PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
                  "fortran/README.md", "java/README.md", "csharp/README.md", "r/README.md",
                  "cobol/README.md", "kotlin/README.md", "php/README.md", "swift/README.md",
                  "vb/README.md")
PREPARING = "<!-- package: in preparation -->"
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
ROOT = Path(__file__).resolve().parents[1]


def normal(name: str) -> str:
    """Compare names across snake, camel and Go constructor spelling."""
    return name.replace("_", "").lower().removeprefix("new")


def sections(source: str) -> list[tuple[str, str]]:
    """Read level-three sections outside fenced code blocks."""
    clean = re.sub(r"(?ms)^(`{3,}|~{3,}).*?^\1[^\n]*$", "", source)
    return re.findall(r"(?ms)^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", clean)


def plain(body: str) -> str:
    """Read the first prose paragraph after the plain-words label."""
    _, label, tail = body.partition("**In plain words:**")
    paragraph = tail.lstrip().split("\n\n", 1)[0]
    if not label or paragraph.startswith(("**", "#", "- ", "```")):
        return ""
    return " ".join(paragraph.splitlines()).strip()


def inventory(root: Path) -> set[str]:
    """Read root functions, public module functions and the sealed Float methods."""
    source = (root / "src/lib.rs").read_text()
    modules = re.findall(r"^pub mod (\w+);", source, re.MULTILINE)
    functions = set(re.findall(r"^pub fn (\w+)", source, re.MULTILINE))
    for module in modules:
        text = (root / f"src/{module}.rs").read_text()
        functions.update(re.findall(r"^pub fn (\w+)", text, re.MULTILINE))
    trait = (root / "src/float.rs").read_text().split("// IEEE", 1)[0]
    functions.update(re.findall(r"^    fn (\w+)\(", trait, re.MULTILINE))
    return functions


def check_page(path: str, source: str, reference: dict[str, str], required: set[str]) -> list[str]:
    """Return named faults for one marked page."""
    special = path in {"docs/pages/functions.md", "docs/pages/under-construction.md"}
    if "<!-- user-page -->" not in source.splitlines() and not special:
        return []
    faults = [
        f"{path}: missing {label}"
        for text, label in ((LANGUAGES, "Languages line"), (FOOTER, "footer"))
        if text not in source
    ]
    faults.extend(
        f"{path}: registry absence claim {match.group(0)!r}"
        for match in REGISTRY_ABSENCE.finditer(source)
    )
    if not special and "## Release notes" not in source.splitlines():
        faults.append(f"{path}: missing Release notes")
    main, marker, tail = source.partition("\n## Technical notes\n")
    if marker and re.search(r"^## ", tail, re.MULTILINE):
        faults.append(f"{path}: Technical notes must be the last section")
    faults.extend(f"{path}: banned text {text!r}" for text in BANNED
                  if text.lower() in main.lower())
    if PREPARING in source.splitlines():
        return faults
    faults.extend(check_sections(path, source, reference, required))
    return faults


def check_sections(path: str, main: str, reference: dict[str, str],
                   required: set[str]) -> list[str]:
    """Check documented text, duplicate names and explicit omissions."""
    faults = []
    found = set()
    for heading, body in sections(main):
        names = {normal(word) for word in re.findall(r"[A-Za-z_]\w*", heading)} & reference.keys()
        for name in names:
            if name in found:
                faults.append(f"{path}: duplicate function {name}")
            found.add(name)
            if not plain(body) or plain(body) != reference[name]:
                faults.append(f"{path}: changed or missing In plain words for {name}")
    omitted = {normal(word) for line in main.splitlines()
               if line.startswith("Not in this language: ")
               for word in re.findall(r"[A-Za-z_]\w*", line.split(":", 1)[1])}
    if path != "docs/pages/under-construction.md":
        faults.extend(f"{path}: missing function {name}"
                      for name in sorted(required - found - omitted))
    return faults


def note_rust_only(root: Path) -> set[str]:
    """Names that an expansion note lists on a 'Rust only until the language tasks:' line."""
    names: set[str] = set()
    for note in sorted((root / "docs/expansion").glob("*.md")):
        for line in note.read_text().splitlines():
            if line.startswith("Rust only until the language tasks: "):
                names.update(re.findall(r"[A-Za-z_]\w*", line.split(":", 1)[1]))
    return names


def required_functions(path: str, functions: set[str], rust_only: set[str]) -> set[str]:
    """Require the full Rust API on Rust pages and shared functions on binding pages."""
    if path in {"README.md", "docs/pages/functions.md"}:
        return functions
    return functions - rust_only


FOLDERS = {"r": "r", "kotlin": "kotlin", "php": "php", "swift": "swift", "vb": "vb"}


def check_finished(root: Path, source: str, path: str) -> list[str]:
    """Fault a page that calls a language under construction when its folder has a README.md."""
    return [
        f"{path}: calls {key} under construction but {folder}/README.md exists"
        for key, folder in FOLDERS.items()
        if f"under-construction.md#{key})" in source and (root / folder / "README.md").is_file()
    ]


def check_install_order(root: Path) -> list[str]:
    """Check registry install commands precede source-build fallback instructions."""
    commands = {
        "csharp/README.md": "dotnet add package RiceMath.HtHx",
        "vb/README.md": "dotnet add package RiceMath.HtHx",
        "java/README.md": "com.ricemath:ricemath-ht-hx:0.1.2",
        "wasm/js/README.md": "npm install @ricemath/ht-hx",
        "python/README.md": "pip install pyrmathhthx",
        "docs/perl.md": "cpanm Math::RiceMath::HtHx",
    }
    faults = []
    for name, command in commands.items():
        page = root / name
        if not page.is_file():
            continue
        source = page.read_text()
        install = source.find(command)
        fallback = source.find("If the registry does not have this version")
        if fallback >= 0 and (install < 0 or install > fallback):
            faults.append(f"{name}: install command must appear before source-build fallback")
    return faults


def check_uncertainty_guide(root: Path) -> list[str]:
    """Check the guide page on numbers with an uncertainty: order, links and banned text."""
    name = "docs/guide/numbers-with-an-uncertainty.md"
    page = root / name
    if not page.is_file():
        return [f"{name}: missing page"]
    source = page.read_text()
    faults = []
    headings = re.findall(r"(?m)^## (.+)$", source)
    if headings[1:2] != ["Without uncertainty nothing changes"]:
        faults.append(f"{name}: the second section must be 'Without uncertainty nothing changes'")
    faults.extend(f"{name}: banned text {text!r}" for text in BANNED
                  if text.lower() in source.lower())
    index = (root / "docs/guide/index.md").read_text()
    if "(numbers-with-an-uncertainty.md)" not in index:
        faults.append(f"docs/guide/index.md: no link to {name}")
    if "numbers-with-an-uncertainty" not in (root / "docs/pages/functions.md").read_text():
        faults.append(f"docs/pages/functions.md: no link to {name}")
    return faults


def check(root: Path) -> list[str]:
    """Validate canonical coverage and every opted-in page."""
    canonical = "docs/pages/functions.md"
    path = root / canonical
    if not path.is_file():
        return [f"{canonical}: missing page"]
    functions = inventory(root)
    source = path.read_text()
    reference = {}
    faults = check_uncertainty_guide(root)
    faults.extend(check_install_order(root))
    rust_only = set()
    for heading, body in sections(source):
        if "**Availability:** Rust only." in body.splitlines():
            rust_only.add(normal(heading.strip("`")))
        reference[normal(heading.strip("`"))] = plain(body)
        faults.extend(f"{canonical}: {heading}: missing {label}"
                      for label in ("In plain words", "Inputs", "Result", "It fails when", "Method")
                      if f"**{label}:**" not in body)
    faults.extend(f"{canonical}: missing function or In plain words for {name}"
                  for name in sorted(functions) if not reference.get(normal(name)))
    paths = [root / name for name in LANGUAGE_PAGES]
    paths += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    pending = note_rust_only(root) | rust_only
    for page in paths:
        if page.is_file():
            faults += check_finished(root, page.read_text(), page.relative_to(root).as_posix())
            faults += check_page(page.relative_to(root).as_posix(), page.read_text(), reference,
                                 required_functions(page.relative_to(root).as_posix(),
                                                    {normal(name) for name in functions},
                                                    {normal(name) for name in pending}))
    return faults


def check_marked_language_pages() -> None:
    """Given each language page of the shell functions, it is checked and it is marked."""
    for name in ("wasm/js/README.md", "docs/c-api.md", "r/README.md", "csharp/README.md",
                 "cobol/README.md", "go/README.md", "docs/ada.md"):
        assert name in LANGUAGE_PAGES or name.startswith("docs/"), name
        assert "<!-- user-page -->" in (ROOT / name).read_text().splitlines(), name


def self_test_registry_absence(page: str, reference: dict[str, str]) -> None:
    """Given registry absence wording, reject each supported registry name."""
    for sentence in (
        "The package is not on NuGet yet.",
        "The package is not in Maven Central.",
        "The package is not on npm.",
        "The package is not on CPAN.",
        "The package is not on PyPI.",
        "The crate is not in crates.io.",
    ):
        results = check_page("sample.md", page + "\n" + sentence, reference, set(reference))
        assert any("registry absence claim" in item and "sample.md" in item for item in results)


def self_test_section_edges(page: str, faults: Callable[[str], list[str]]) -> None:
    """Given malformed sections, check omission and code-fence handling."""
    omitted = "Not in this language: rafter_length\n### other"
    assert not faults(page.replace("### rafter_length", omitted))
    assert faults(page.replace("### rafter_length", "```\n### rafter_length") + "\n```")
    assert faults(page + "\n### rafter_length\n\n**In plain words:** Changed.")
    assert faults(page + "\n## Technical notes\n### rafter_length\nChanged.")


def self_test() -> None:
    """Given marked pages, reject each broken contract and accept language spellings."""
    reference = {"rafterlength": "Tells you how long to cut a rafter."}
    page = (f"{LANGUAGES}\n\n### rafter_length\n\n**In plain words:** "
            f"{reference['rafterlength']}\n\n## Release notes\n\n{FOOTER}")
    def faults(source: str) -> list[str]:
        return check_page("sample.md", source, reference, set(reference))
    assert not faults(page)
    for spelling in ("RafterLength", "rafterLength", "NewRafterLength"):
        assert not faults(page.replace("### rafter_length", f"### {spelling}"))
    cases = (("### rafter_length", "### other", "missing function"),
             ("Tells you", "Shows you", "In plain words"),
             (FOOTER, "<!-- user-page -->", "footer"),
             (LANGUAGES, "", "Languages line"),
             ("## Release notes", "## News", "Release notes"))
    for before, after, fault in cases:
        results = faults(page.replace(before, after))
        assert any(fault in item and "sample.md" in item for item in results)
    for text in BANNED:
        assert any("banned text" in item for item in faults(page + "\n" + text.upper()))
        assert not faults(page + "\n## Technical notes\n" + text)
    self_test_registry_absence(page, reference)
    assert faults(page + "\n## Technical notes\nfixture\n## Later\n")
    self_test_section_edges(page, faults)
    assert not plain("**In plain words:**\n\n**Inputs:** values")
    assert not check_page("sample.md", "Unmarked page", reference, set(reference))
    expected = [("one", "body\n"), ("two", "body")]
    assert sections("### one\nbody\n## Group\n### two\nbody") == expected
    assert not check_page("docs/pages/functions.md", page.replace("## Release notes", ""),
                          reference, set(reference))
    # Given a Rust-only addition, require its docs on Rust pages and shared API elsewhere.
    functions = {"shared", "rustonly"}
    rust_only = {"rustonly"}
    assert required_functions("README.md", functions, rust_only) == functions
    assert required_functions("docs/pages/functions.md", functions, rust_only) == functions
    assert required_functions("python/README.md", functions, rust_only) == {"shared"}
    assert required_functions("python/README.md", functions, set()) == functions
    reference = {"shared": "Shared calculation.", "rustonly": "Rust calculation."}
    shared_page = "### shared\n\n**In plain words:** Shared calculation.\n"
    for path in ("README.md", "docs/pages/functions.md", "python/README.md"):
        results = check_sections(path, shared_page, reference,
                                 required_functions(path, functions, rust_only))
        assert bool(results) == (path != "python/README.md")
        assert check_sections(path, "", reference,
                              required_functions(path, functions, rust_only))
    check_marked_language_pages()
    assert not check(ROOT), "repository pages must meet the shared contract"
    wrong = f"**Languages:** [R]({BASE}docs/pages/under-construction.md#r)"
    assert check_finished(ROOT, wrong, "sample.md")
    # Given Kotlin has a folder README in the merged tree,
    # a link to its under-construction anchor is a fault.
    assert check_finished(ROOT, wrong.replace("#r)", "#kotlin)"), "sample.md")
    construction = (ROOT / "docs/pages/under-construction.md").read_text()
    # Given the four pages still in preparation,
    # each has an under-construction section with no year.
    for key in ("kotlin", "php", "swift", "vb"):
        body = construction.split(f'<a id="{key}"></a>', 1)[1].split('<a id="', 1)[0]
        assert "Under construction" in body
        assert not re.search(r"\b20\d\d\b", body.split("---")[0])
    # Given a language page in preparation, skip function checks; when the line is gone, check.
    prep = f"{LANGUAGES}\n\n{PREPARING}\nText.\n\n## Release notes\n\n{FOOTER}"
    assert not check_page("kotlin/README.md", prep, reference, set(reference))
    assert check_page("kotlin/README.md", prep.replace(PREPARING, ""), reference, set(reference))
    for name in ("kotlin", "php", "swift", "vb"):
        assert f"{name}/README.md" in LANGUAGE_PAGES
    releases = (ROOT / "CHANGELOG.md").read_text()
    for title in ("Rust 0.1.0 — 2026-12-08", "Rust 0.1.1 — 2026-12-08",
                  "Python 0.1.1 — 2026-12-11", "JavaScript and TypeScript 0.1.1 — 2026-12-12"):
        assert f"## {title}\n" in releases
    assert "not yet published" not in releases.lower()
    print("check_pages: self-test passed")


def main() -> int:
    """Run the repository check or its fast regression tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    faults = check(ROOT)
    for fault in faults:
        print(fault)
    return int(bool(faults))


if __name__ == "__main__":
    raise SystemExit(main())
