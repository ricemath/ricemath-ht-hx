"""Enforce the repository lint standard and its explicit exception baselines."""

from __future__ import annotations

import argparse
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tokenize
import tomllib
from collections import Counter
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

ROOT = Path(__file__).resolve().parents[2]
CONFIGS = {
    ".cargo/config.toml": ('[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806",'
        ' "PLR2004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,"
        "readability-*,-bugprone-easily-swappable-parameters,"
        "-readability-identifier-length,-readability-magic-numbers,"
        "-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,"
        "-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
    "tools/lint/tsconfig.lint.json": (
        '{"compilerOptions":{"strict":true,"allowJs":true,"checkJs":true,'
        '"noEmit":true,"noUnusedLocals":true,"noUnusedParameters":true,'
        '"noImplicitReturns":true,"noFallthroughCasesInSwitch":true,'
        '"exactOptionalPropertyTypes":true,"noImplicitOverride":true,'
        '"target":"es2022","lib":["es2022","dom"],"module":"nodenext",'
        '"moduleResolution":"nodenext","types":[]},\n'
        '"include":["../../wasm/js/*.js","../../wasm/js/*.d.ts"]}\n'
    ),
}
RUST = [
    "missing_docs",
    "missing_debug_implementations",
    "unreachable_pub",
    "trivial_casts",
    "trivial_numeric_casts",
    "unused_qualifications",
    "unsafe_op_in_unsafe_fn",
]
CLIPPY = [
    "allow_attributes",
    "allow_attributes_without_reason",
    "cognitive_complexity",
    "dbg_macro",
    "expect_used",
    "float_cmp_const",
    "indexing_slicing",
    "lossy_float_literal",
    "multiple_unsafe_ops_per_block",
    "panic",
    "print_stderr",
    "print_stdout",
    "std_instead_of_core",
    "todo",
    "undocumented_unsafe_blocks",
    "unimplemented",
    "unreachable",
    "unwrap_used",
]

SKIP = {"target", ".git", "node_modules", ".codegraph", ".ruff_cache", "__pycache__"}


def files(root: Path) -> Iterator[Path]:
    """Yield source files without build, vendor or session directories."""
    for directory, dirs, names in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in SKIP and not d.startswith("."))
        for name in sorted(names):
            yield Path(directory) / name


def normalized(text: str) -> list[str]:
    """Ignore blank lines and standalone comments in policy text."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def ruff_pairs(root: Path) -> set[tuple[str, str]]:
    """Read unsuppressed Ruff findings as stable file/code pairs."""
    paths = [
        str(p.relative_to(root))
        for p in files(root)
        if p.suffix == ".py" and p.relative_to(root).parts[0] in {"tools", "tests"}
    ]
    executable = shutil.which("ruff")
    if executable is None:
        return set()
    # Fixed launcher code reads the resolved executable and argument vector as data.
    # No repository path is interpreted as Python code or shell syntax.
    result = subprocess.run(
        [
            sys.executable,
            "-I",
            "-c",
            "import json, os, sys; argv = json.load(sys.stdin); os.execv(argv[0], argv)",
        ],
        input=json.dumps(
            [
                executable,
                "check",
                "--config",
                "tools/lint/ruff.toml",
                "--output-format",
                "json",
                *paths,
            ]
        ),
        cwd=root,
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode not in {0, 1}:
        message = f"ruff failed: {result.stderr.strip()}"
        raise ValueError(message)
    return {
        (Path(row["filename"]).relative_to(root).as_posix(), row["code"])
        for row in json.loads(result.stdout)
    }


def rust_exceptions(source: str, relative: str, fault: Callable[[str, str], None]) -> int:
    """Count Rust expectations and reject undocumented or allow attributes."""
    count = 0
    attributes = re.findall(r"#\s*!?\s*\[(.*?)(?:\]\s*)", source, re.DOTALL)
    for attribute in attributes:
        if re.search(r"\ballow\s*\(", attribute):
            fault(relative, "allow attribute is forbidden")
        for match in re.finditer(r"\bexpect\s*\((.*?)\)", attribute, re.DOTALL):
            body = match.group(1)
            if not re.search(r'\breason\s*=\s*"', body):
                fault(relative, "expect requires a reason string")
            lint_names = body.split("reason", 1)[0]
            count += len([n for n in lint_names.split(",") if n.strip()])
    return count


def check_configs(
    root: Path, read: Callable[[str], str], fault: Callable[[str, str], None]
) -> None:
    """Check workspace inheritance and fixed lint configuration."""
    cargo = tomllib.loads(read("Cargo.toml"))
    group = {"level": "deny", "priority": -1}
    expected_rust = {"rust_2018_idioms": group, **dict.fromkeys(RUST, "deny")}
    expected_clippy = {
        "all": group,
        "pedantic": group,
        "many_single_char_names": "allow",
        **dict.fromkeys(CLIPPY, "deny"),
    }
    if cargo.get("workspace", {}).get("lints") != {
        "rust": expected_rust,
        "clippy": expected_clippy,
    }:
        fault("Cargo.toml", "workspace lint tables differ from standard v1")
    for path in files(root):
        if path.name == "Cargo.toml":
            manifest = tomllib.loads(path.read_text(encoding="utf-8"))
            if "package" in manifest and manifest.get("lints") != {"workspace": True}:
                fault(path.relative_to(root).as_posix(), "must inherit workspace lints")
    check_unsafe_policy(root, read, fault)
    for path, expected in CONFIGS.items():
        actual = read(path)
        if path.endswith(".json"):
            equal = json.loads(actual) == json.loads(expected)
        else:
            equal = normalized(actual) == normalized(expected)
        if not equal:
            fault(path, "configuration differs from standard v1")


def check_unsafe_policy(
    root: Path, read: Callable[[str], str], fault: Callable[[str, str], None]
) -> None:
    """Keep the SIMD exception confined to its feature and module."""
    source = read("src/lib.rs")
    policy = (
        '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
        '#![cfg_attr(feature = "simd", deny(unsafe_code))]'
    )
    exception = (
        '#[cfg(feature = "simd")]\n'
        '#[cfg_attr(any(target_arch = "x86_64", target_arch = "aarch64"), '
        'expect(unsafe_code, reason = "SIMD kernels: std::arch intrinsics, '
        'scalar kernels are the reference"))]\nmod simd;'
    )
    if policy not in source or re.sub(r"\s+", "", exception) not in re.sub(r"\s+", "", source):
        fault("src/lib.rs", "missing exact SIMD unsafe policy or module exception")
    for path in (root / "src").rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        expected = 1 if path == root / "src/lib.rs" else 0
        if (
            sum(
                bool(re.search(r"\bunsafe_code\b", body.split("reason", 1)[0]))
                for body in re.findall(r"expect\s*\((.*?)\)", text, re.DOTALL)
            )
            != expected
        ):
            fault(path.relative_to(root).as_posix(), "unexpected unsafe_code exception")


def exception_counts(root: Path, fault: Callable[[str, str], None]) -> Counter[str]:
    """Count exceptions and enforce their documentation rules."""
    counts = Counter()
    for path in files(root):
        relative = path.relative_to(root).as_posix()
        if path.suffix not in {
            ".rs",
            ".py",
            ".c",
            ".h",
            ".cpp",
            ".hpp",
            ".js",
            ".mjs",
            ".ts",
            ".go",
            ".cc",
            ".cxx",
        }:
            continue
        source = path.read_text(encoding="utf-8")
        if path.suffix == ".rs":
            counts[relative] += rust_exceptions(source, relative, fault)
        if path.suffix == ".py" and re.search(r"#\s*noqa\b", source):
            fault(relative, "noqa is forbidden")
        marker_source = source
        if path.suffix == ".py":
            marker_source = "\n".join(
                token.string
                for token in tokenize.generate_tokens(io.StringIO(source).readline)
                if token.type == tokenize.COMMENT
            )
        counts[relative] += len(
            re.findall(
                r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:",
                marker_source,
            )
        )
    return +counts


def check_baselines(
    root: Path, counts: Counter[str], read: Callable[[str], str], fault: Callable[[str, str], None]
) -> None:
    """Compare recorded exceptions with source and unsuppressed Ruff findings."""
    baseline = {}
    for line in read("tools/lint/baseline.txt").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        path, count = line.split()
        if path in baseline or int(count) <= 0:
            fault("tools/lint/baseline.txt", "duplicate path or nonpositive count")
        baseline[path] = int(count)
    if counts != baseline:
        fault("tools/lint/baseline.txt", f"exception counts differ: actual={dict(counts)}")
    ruff = tomllib.loads(read("tools/lint/ruff-baseline.toml"))
    if (
        set(ruff) != {"extend", "lint"}
        or ruff.get("extend") != "ruff.toml"
        or set(ruff.get("lint", {})) != {"extend-per-file-ignores"}
    ):
        fault("tools/lint/ruff-baseline.toml", "unexpected baseline keys")
    ignores = ruff.get("lint", {}).get("extend-per-file-ignores", {})
    expected_pairs = {(path, code) for path, codes in ignores.items() for code in codes}
    if shutil.which("ruff") and ruff_pairs(root) != expected_pairs:
        fault("tools/lint/ruff-baseline.toml", "Ruff file/code pairs differ")


def check(root: Path) -> list[str]:
    """Return every policy violation with a repository-relative path."""
    faults = []

    def fault(path: str, message: str) -> None:
        faults.append(f"check_lints: {path}: {message}")

    def read(path: str) -> str:
        return (root / path).read_text(encoding="utf-8")

    try:
        check_configs(root, read, fault)
        counts = exception_counts(root, fault)
        check_baselines(root, counts, read, fault)
    except (
        OSError,
        ValueError,
        KeyError,
        TypeError,
        tokenize.TokenError,
        IndentationError,
    ) as error:
        fault("policy", str(error))
    return faults


def self_test() -> bool:
    """Check a clean temporary copy and three independent policy mutations."""
    with tempfile.TemporaryDirectory(prefix="lint-standard-") as directory:
        root = Path(directory) / "repo"
        root.mkdir()
        for name in (
            "Cargo.toml",
            "src",
            "tests",
            "tools",
            "examples",
            ".cargo",
            "capi",
            "wasm",
            "js",
        ):
            source = ROOT / name
            if source.is_dir():
                shutil.copytree(
                    source,
                    root / name,
                    ignore=shutil.ignore_patterns(
                        "target", ".git", "node_modules", "__pycache__", "fixtures"
                    ),
                )
            elif source.is_file():
                shutil.copy2(source, root / name)
        faults = check(root)
        if faults:
            print("\n".join(faults))
            return False
        mutations = [
            ("src/float.rs", lambda text: text + '\n#[expect(unsafe_code, reason = "x")]\n'),
            (
                "src/lib.rs",
                lambda text: text.replace(
                    '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
                    "#![deny(unsafe_code)]",
                ),
            ),
            ("src/lib.rs", lambda text: text.replace('#[cfg(feature = "simd")]\n', "")),
            (
                "src/lib.rs",
                lambda text: text.replace(
                    '#![cfg_attr(feature = "simd", deny(unsafe_code))]\n', ""
                ),
            ),
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        mutations.extend(
            [
                (
                    "src/lib.rs",
                    lambda text: (
                        text + "\n#[cfg_attr(test, allow(dead_code))]\nfn lint_probe() {}\n"
                    ),
                ),
                ("src/lib.rs", lambda text: text + "\n#[expect(dead_code)]\nfn lint_probe() {}\n"),
                (
                    "tools/lint/clippy.toml",
                    lambda text: text.replace("threshold = 20", "threshold = 21"),
                ),
                ("tools/lint/baseline.txt", lambda text: text + "src/missing.rs 1\n"),
                (
                    "tools/lint/tsconfig.lint.json",
                    lambda text: text.replace('"strict":true', '"strict":false'),
                ),
            ]
        )
        for name, mutate in mutations:
            path = root / name
            original = path.read_text(encoding="utf-8")
            path.write_text(mutate(original), encoding="utf-8")
            rejected = bool(check(root))
            path.write_text(original, encoding="utf-8")
            if not rejected:
                print(f"check_lints: {name}: self-test mutation was accepted")
                return False
    return True


def main() -> int:
    """Run the lint policy and optionally its mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    faults = check(ROOT)
    if faults:
        print("\n".join(faults))
        return 1
    if args.self_test and not self_test():
        return 1
    total = sum(
        int(line.split()[1])
        for line in (ROOT / "tools/lint/baseline.txt").read_text().splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    )
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
