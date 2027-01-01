"""Write the Kotlin wrapper files, the list of C functions with no Kotlin call and the page table.

The Kotlin package is a thin layer over the Java classes in java/src/main/java. This tool reads
the public static methods of Hthx.java and the two C headers. It writes:

* kotlin/src/main/kotlin/com/ricemath/hthx/kotlin/Hx.kt (the wrapper functions),
* kotlin/src/main/kotlin/com/ricemath/hthx/kotlin/Types.kt (the result types),
* kotlin/not-in-this-package.tsv (a C function, a tab, the reason),
* the function sections of kotlin/README.md between two marker comments.

Use ``--check`` to compare instead of write: a difference is an error with exit code 1.
"""

import argparse
import importlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))

check_pages = importlib.import_module("check_pages")

JAVA = ROOT / "java/src/main/java/com/ricemath/hthx"
HEADERS = ("capi/include/ricemath_hx.h", "capi/include/ricemath_ht_hx_uncertain.h")
KOTLIN = ROOT / "kotlin/src/main/kotlin/com/ricemath/hthx/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources and the C headers.\n"
COPYRIGHT = "// Copyright (c) 2026 Kevin J. Rice\n"

TYPES = {
    "double": "Double", "float": "Float", "int": "Int", "String": "String",
    "Measured": "Measured", "Arrangement": "Arrangement",
    "UncertainResult": "UncertainResult", "List<UncertainResult>": "List<UncertainResult>",
    "Rating": "Rating", "RatingF32": "RatingF32", "Peak": "Peak", "PeakF32": "PeakF32",
}
ARRAYS = {
    "pAndR": ("PAndR", 2),
    "temperaturesAt": ("Temperatures", 2),
}
REASONS = {
    "u": "the Java package calls the _propagate form; the Measured overload covers this call",
    "pf32": "the Java package has no single-precision uncertain form",
    "kind": "the package turns the status of a call into an ErrorKind",
    "none": "the Java package has no method for this function",
}

TYPES_KT = """\
package com.ricemath.hthx.kotlin

typealias Arrangement = com.ricemath.hthx.Arrangement
typealias ErrorKind = com.ricemath.hthx.ErrorKind
typealias HtHxException = com.ricemath.hthx.HtHxException
typealias UncertainResult = com.ricemath.hthx.UncertainResult

/**
 * A number with a standard deviation.
 *
 * @property value the value
 * @property stdDev the standard deviation: finite and not negative (0 for an exact number)
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    /** Returns the Java form of this number. */
    fun toJava(): com.ricemath.hthx.Measured = com.ricemath.hthx.Measured(value, stdDev)
}

/** Heat duty and the two outlet temperatures (double precision). */
data class Rating(val duty: Double, val tHotOut: Double, val tColdOut: Double)

/** Heat duty and the two outlet temperatures (single precision). */
data class RatingF32(val duty: Float, val tHotOut: Float, val tColdOut: Float)

/** The peak NTU and the effectiveness there (double precision). */
data class Peak(val ntu: Double, val effectiveness: Double)

/** The peak NTU and the effectiveness there (single precision). */
data class PeakF32(val ntu: Float, val effectiveness: Float)

/** P and R of a set of temperatures (double precision). */
data class PAndR(val p: Double, val r: Double)

/** P and R of a set of temperatures (single precision). */
data class PAndRF32(val p: Float, val r: Float)

/** The hot and cold temperatures at a position (double precision). */
data class Temperatures(val hot: Double, val cold: Double)

/** The hot and cold temperatures at a position (single precision). */
data class TemperaturesF32(val hot: Float, val cold: Float)
"""


def camel(snake: str) -> str:
    """Return the lowerCamelCase spelling of a snake_case name."""
    head, *tail = snake.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def read_methods() -> list[dict]:
    """Read the public static methods of Hthx.java with their comments."""
    text = (JAVA / "Hthx.java").read_text()
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*?)\*/\s*public static (\S+(?:<[^>]+>)?) (\w+)\(([^)]*)\) \{",
        re.DOTALL,
    )
    methods = []
    for doc, ret, name, args in pattern.findall(text):
        params = [tuple(item.split()) for item in args.split(",") if item.strip()]
        lines = [re.sub(r"^\s*\*\s?", "", line).rstrip() for line in doc.strip().splitlines()]
        methods.append({"ret": ret, "name": name, "params": params, "doc": lines})
    return methods


def record_parts(name: str) -> list[str]:
    """Return the component names of a Java record."""
    text = (JAVA / f"{name}.java").read_text()
    match = re.search(rf"record {name}\(([^)]*)\)", text)
    if match is None:
        message = f"no record {name} in the Java sources"
        raise SystemExit(message)
    return [item.split()[-1] for item in match.group(1).split(",")]


def kind_of(method: dict) -> str:
    """Return d, f or m: double, single or measured form of a method."""
    types = [kind for kind, _ in method["params"]]
    if "Measured" in types:
        return "m"
    return "f" if "float" in types else "d"


def kdoc(method: dict, c_name: str) -> str:
    """Return the KDoc text of one wrapper function."""
    out = ["    /**"]
    body = []
    for line in method["doc"]:
        text = re.sub(r"\{@link #?(\w+)\}", r"\1", line)
        text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
        if text.startswith("@throws"):
            text = "@throws HtHxException when the library rejects an input"
        body.append(text)
    first = body[0] if body else "Calls the library."
    out.extend((f"     * {first}", "     *", f"     * C function: `{c_name}`."))
    out.extend(f"     * {text}" for text in body[1:] if text)
    out.append("     */")
    return "\n".join(out)


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type name."""
    if java not in TYPES:
        message = f"no Kotlin type for the Java type {java}"
        raise SystemExit(message)
    return TYPES[java]


def result_expr(method: dict, call: str) -> tuple[str, str]:
    """Return the Kotlin result type and the expression that makes it."""
    ret = method["ret"]
    if ret in ("double[]", "float[]"):
        for key, (target, count) in ARRAYS.items():
            if method["name"].lower().endswith(key.lower()):
                name = target + ("F32" if ret == "float[]" else "")
                items = ", ".join(f"it[{index}]" for index in range(count))
                return name, f"{call}.let {{ {name}({items}) }}"
    if ret in ("Rating", "RatingF32", "Peak", "PeakF32"):
        parts = ", ".join(f"it.{part}()" for part in record_parts(ret.replace("F32", "")))
        return ret, f"{call}.let {{ {ret}({parts}) }}"
    return kotlin_type(ret), call


def wrapper(method: dict, c_name: str) -> str:
    """Return the Kotlin source of one wrapper function."""
    params = []
    args = []
    for java, name in method["params"]:
        default = " = 1" if name == "shellPasses" else ""
        params.append(f"{name}: {kotlin_type(java)}{default}")
        args.append(f"{name}.toJava()" if java == "Measured" else name)
    call = f"Hthx.{method['name']}({', '.join(args)})"
    target, expr = result_expr(method, call)
    head = f"    fun {method['name']}({', '.join(params)}): {target} ="
    return f"{kdoc(method, c_name)}\n{head}\n        {expr}\n"


def c_names() -> list[str]:
    """Read the function names of the C headers, in order."""
    names = []
    for header in HEADERS:
        text = (ROOT / header).read_text()
        names += re.findall(r"^[A-Za-z0-9_ ]+?[ *](rm_\w+)\(", text, re.MULTILINE)
    return names


def classify(name: str) -> tuple[str, str]:
    """Return the Java base name and the form (d, f, m or x) of a C name."""
    rules = (
        (r"rm_ht_hx_(.+)_f32_u", "x"), (r"rm_ht_hx_(.+)_u", "x"),
        (r"rm_hx_(.+)_propagate_f32", "x"), (r"rm_hx_(.+)_propagate", "m"),
        (r"rm_hx_(.+)_f32", "f"), (r"rm_hx_(.+)", "d"),
    )
    for pattern, form in rules:
        match = re.fullmatch(pattern, name)
        if match:
            return match.group(1), form
    return name, "x"


def reason_for(name: str) -> str:
    """Return the reason that a C function has no Kotlin call."""
    if name.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    if name in ("rm_hx_error_kind", "rm_hx_error_kind_name"):
        return REASONS["kind"]
    if name.endswith("_propagate_f32"):
        return REASONS["pf32"]
    if name.startswith("rm_ht_hx_") and re.search(r"_u$", name) and "note_text" not in name:
        return REASONS["u"]
    return REASONS["none"]


def lookup(methods: list[dict]) -> dict[tuple[str, str], dict]:
    """Return the methods by name and form."""
    return {(camel_key(method["name"]), kind_of(method)): method for method in methods}


def camel_key(name: str) -> str:
    """Return the comparison key of a method name."""
    return name.replace("_", "").lower()


def covered(names: list[str], found: dict[tuple[str, str], dict]) -> dict[str, dict]:
    """Return the method that covers each C name that has one."""
    result = {}
    for name in names:
        base, form = classify(name)
        key = (camel_key(camel(base)), form)
        if name == "rm_hx_version":
            key = ("version", "d")
        if key in found:
            result[name] = found[key]
    return result


def generate_hx(methods: list[dict], names: list[str]) -> str:
    """Return the source of Hx.kt."""
    found = lookup(methods)
    by_c = covered(names, found)
    c_of = {id(method): name for name, method in by_c.items()}
    intro = (
        "/**\n * Heat exchanger calculations of the RiceMath C library, through Java.\n"
        " *\n * Each function has a `Double` form, a `Float` form and a `Measured` form\n"
        " * (a number with a standard deviation). A function throws [HtHxException]\n"
        " * when the library rejects an input.\n */\n"
    )
    out = [BANNER, COPYRIGHT, "package com.ricemath.hthx.kotlin\n\n",
           "import com.ricemath.hthx.Hthx\n\n", intro, "object Hx {\n"]
    seen = set()
    for method in methods:
        c_name = c_of.get(id(method))
        if c_name is None:
            continue
        if (method["name"], tuple(method["params"])) in seen:
            continue
        seen.add((method["name"], tuple(method["params"])))
        out.append(wrapper(method, c_name))
    out.append("}\n")
    return "".join(out)


def generate_tsv(methods: list[dict], names: list[str]) -> str:
    """Return the text of not-in-this-package.tsv."""
    by_c = covered(names, lookup(methods))
    return "".join(f"{name}\t{reason_for(name)}\n" for name in names if name not in by_c)


def bullets(body: str, label: str) -> list[str]:
    """Return the list lines under a bold label of a function section."""
    _, _, tail = body.partition(f"**{label}:**")
    lines = []
    for line in tail.lstrip("\n").splitlines():
        if not line.startswith("- "):
            break
        lines.append(line[2:])
    return lines


def first_sentence(text: str) -> str:
    """Return the text up to the first semicolon, with no pipe."""
    return text.split(";", 1)[0].replace("|", "/").strip()


def input_text(line: str) -> str:
    """Return one input as name and unit text."""
    match = re.match(r"`(\w+)`: (.*)", line)
    if match is None:
        return first_sentence(line)
    return f"`{camel(match.group(1))}` {first_sentence(match.group(2))}"


def reference_bodies() -> dict[str, str]:
    """Read the section bodies of docs/pages/functions.md by normal name."""
    source = (ROOT / "docs/pages/functions.md").read_text()
    return {check_pages.normal(head.strip("`")): body for head, body in
            check_pages.sections(source)}


def page_block(methods: list[dict]) -> str:
    """Return the generated text between the page markers."""
    bodies = reference_bodies()
    pending = check_pages.note_rust_only(ROOT) | {
        head for head, body in bodies.items() if "**Availability:** Rust only." in body}
    pending = {check_pages.normal(item) for item in pending}
    names = sorted({method["name"] for method in methods})
    keys = {check_pages.normal(name): name for name in names}
    functions = check_pages.inventory(ROOT)
    lines = ["| Function | Inputs, with units | Result, with unit | Forms |", "|---|---|---|---|"]
    sections = []
    for name in names:
        body = bodies.get(check_pages.normal(name), "")
        inputs = "; ".join(input_text(item) for item in bullets(body, "Inputs"))
        result = first_sentence(body.partition("**Result:**")[2].split("\n\n")[0])
        forms = sorted({TYPES_FORM[kind_of(m)] for m in methods if m["name"] == name})
        lines.append(f"| `Hx.{name}` | {inputs or 'none'} | {result or 'see the section'} "
                     f"| {', '.join(forms)} |")
        plain = check_pages.plain(body)
        if plain:
            sections.append(f"### {name}\n\n**In plain words:** {plain}\n")
    omitted = sorted(f for f in functions if check_pages.normal(f) not in keys
                     and check_pages.normal(f) not in pending)
    note = (
        "A Rust function that ends in `_u` or `_propagate` is the `Measured` form of the "
        "function with the same name in Kotlin."
    )
    tail = [note, "", "Not in this language: " + ", ".join(omitted)] if omitted else []
    return "\n".join([*lines, "", *tail, "", *sections])


TYPES_FORM = {"d": "`Double`", "f": "`Float`", "m": "`Measured`"}


def tsv_block(tsv_text: str) -> str:
    """Return the page text that names each C function with no Kotlin call."""
    names = [line.split("\t")[0] for line in tsv_text.splitlines()]
    return ("C functions with no Kotlin call (the file `kotlin/not-in-this-package.tsv` gives the "
            "reason for each): " + ", ".join(f"`{name}`" for name in names) + ".\n")


def render_page(methods: list[dict], tsv_text: str) -> str:
    """Return the page with a new generated block."""
    source = PAGE.read_text()
    head, mid, rest = source.partition(BEGIN)
    _, end, tail = rest.partition(END)
    if not mid or not end:
        message = "kotlin/README.md has no function markers"
        raise SystemExit(message)
    block = page_block(methods) + "\n" + tsv_block(tsv_text)
    return f"{head}{BEGIN}\n\n{block}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Return each generated file and its text."""
    methods = read_methods()
    names = c_names()
    tsv_text = generate_tsv(methods, names)
    return {
        KOTLIN / "Hx.kt": generate_hx(methods, names),
        KOTLIN / "Types.kt": BANNER + COPYRIGHT + TYPES_KT,
        TSV: tsv_text,
        PAGE: render_page(methods, tsv_text),
    }


def main() -> int:
    """Write the files, or compare them with --check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare, do not write")
    options = parser.parse_args()
    bad = []
    for path, text in outputs().items():
        current = path.read_text() if path.is_file() else None
        if current == text:
            continue
        if options.check:
            bad.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    if bad:
        sys.stderr.write("gen_kotlin: out of date: " + ", ".join(bad) + "\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
