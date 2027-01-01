"""Generate the PHP declarations, wrapper classes and page tables from the C headers.

Use `python3 tools/gen_php.py` to write the files and `--check` to compare them.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADERS = ("capi/include/ricemath_hx.h", "capi/include/ricemath_ht_hx_uncertain.h")
FUNCTIONS_PAGE = "docs/pages/functions.md"
README = "php/README.md"
BANNER = "// DO NOT EDIT: written by tools/gen_php.py from the C headers.\n"
HELPERS = {"rm_hx_error_kind", "rm_hx_error_kind_name"}
TEXT_HELPERS = {"rm_hx_version": "version", "rm_ht_hx_note_text": "noteText"}
CLASS_OF = {
    "rm_hx_rating": "Rating",
    "rm_hx_peak": "Peak",
    "rm_hx_rating_u": "RatingU",
    "rm_hx_peak_u": "PeakU",
}
PROTOTYPE = re.compile(
    r"^(?P<ret>const char \*|int32_t )\s*(?P<name>rm_\w+)\((?P<params>[^)]*)\);"
    r"\s*(?:/\*\s*(?P<note>.*?)\s*\*/)?\s*$",
)
TYPEDEF = re.compile(r"^typedef struct\s*(?:\w+\s*)?\{(?P<body>[^}]*)\}\s*(?P<name>\w+);")
PARAM = re.compile(r"^(?P<type>[\w ]+?)\s*(?P<star>\*?)\s*(?P<name>\w+)$")


@dataclass(frozen=True)
class Param:
    """One C parameter."""

    ctype: str
    name: str
    pointer: bool


@dataclass(frozen=True)
class Func:
    """One C function."""

    name: str
    returns: str
    params: tuple[Param, ...]
    note: str


@dataclass(frozen=True)
class Struct:
    """One C struct with its typedef line."""

    name: str
    line: str
    fields: tuple[tuple[str, str], ...]


@dataclass(frozen=True)
class Model:
    """Everything read from the headers."""

    structs: tuple[Struct, ...]
    funcs: tuple[Func, ...]


def camel(snake: str) -> str:
    """Return lowerCamelCase for a snake_case name."""
    head, *rest = snake.split("_")
    return head + "".join(word[:1].upper() + word[1:] for word in rest)


def parse_params(text: str) -> tuple[Param, ...]:
    """Split a parameter list."""
    if text.strip() in {"", "void"}:
        return ()
    found = []
    for part in text.split(","):
        match = PARAM.match(part.strip())
        if match is None:
            message = f"cannot read parameter {part!r}"
            raise ValueError(message)
        ctype = match["type"].removeprefix("const ").strip()
        found.append(Param(ctype, match["name"], bool(match["star"])))
    return tuple(found)


def parse_fields(body: str) -> tuple[tuple[str, str], ...]:
    """Read the field names and types of a struct body."""
    fields = []
    for decl in body.split(";"):
        words = decl.strip().split(None, 1)
        if len(words) == 2:
            fields.extend((words[0], name.strip()) for name in words[1].split(","))
    return tuple(fields)


def parse_headers(root: Path) -> Model:
    """Read the structs and the function prototypes of the C headers."""
    structs: dict[str, Struct] = {}
    funcs = []
    for header in HEADERS:
        for line in (root / header).read_text().splitlines():
            typedef = TYPEDEF.match(line)
            if typedef:
                fields = parse_fields(typedef["body"])
                structs.setdefault(typedef["name"], Struct(typedef["name"], line, fields))
            proto = PROTOTYPE.match(line)
            if proto:
                funcs.append(
                    Func(proto["name"], proto["ret"].strip(), parse_params(proto["params"]),
                         proto["note"] or ""),
                )
    return Model(tuple(structs.values()), tuple(funcs))


def declarations(model: Model) -> str:
    """Return the text of declarations.h."""
    lines = ["/* DO NOT EDIT: written by tools/gen_php.py from the C headers. */"]
    lines.extend(struct.line for struct in model.structs)
    for func in model.funcs:
        args = ", ".join(
            f"{'const ' if p.pointer and p.name in {'value', 'std_dev', 'corr'} else ''}"
            f"{p.ctype}{' *' if p.pointer else ' '}{p.name}"
            for p in func.params
        ) or "void"
        lines.append(f"{func.returns}{'' if func.returns.endswith('*') else ' '}"
                     f"{func.name}({args});")
    return "\n".join(lines) + "\n"


def strip_name(name: str) -> str:
    """Return the function name without the library prefix."""
    return re.sub(r"^rm_(ht_)?hx_", "", name)


def base_name(name: str) -> str:
    """Return the plain 64-bit name that a form belongs to."""
    base = strip_name(name)
    base = re.sub(r"_f32$", "", base)
    base = re.sub(r"_(u|propagate)$", "", base)
    return re.sub(r"_f32$", "", base)


def method_name(func: Func) -> str:
    """Return the PHP method name of a C function."""
    if func.name in TEXT_HELPERS:
        return TEXT_HELPERS[func.name]
    return camel(strip_name(func.name))


def counts(model: Model) -> dict[str, tuple[int, int]]:
    """Read the input and output counts from the propagate comments."""
    found = {}
    for func in model.funcs:
        match = re.match(r"(\d+) in, (\d+) out", func.note)
        if func.name.endswith("_propagate") and match:
            found[base_name(func.name)] = (int(match[1]), int(match[2]))
    return found


def php_params(func: Func) -> tuple[str, list[str]]:
    """Return the PHP parameter list and the C argument expressions."""
    decl = []
    args = []
    for param in func.params:
        if param.pointer:
            continue
        var = "$" + camel(param.name)
        if param.name == "arrangement":
            decl.append(f"Arrangement {var}")
            args.append(f"{var}->value")
        elif param.ctype.startswith("rm_measured"):
            decl.append(f"Measured {var}")
            args.append(f"Library::measured({var}, '{param.ctype}')")
        elif param.ctype.startswith("uint32"):
            decl.append(f"int {var}")
            args.append(var)
        else:
            decl.append(f"float {var}")
            args.append(var)
    return ", ".join(decl), args


def out_param(func: Func) -> Param | None:
    """Return the `out` parameter of a function, or None."""
    for param in func.params:
        if param.name == "out":
            return param
    return None


def struct_fields(model: Model, ctype: str) -> list[str]:
    """Return the field names of a struct type."""
    for struct in model.structs:
        if struct.name == ctype:
            return [name for _, name in struct.fields]
    message = f"no struct {ctype}"
    raise KeyError(message)


def wrapper_body(model: Model, func: Func, shape: tuple[int, int]) -> tuple[str, str]:
    """Return the PHP return type and the return expression of a wrapper."""
    _, args = php_params(func)
    arglist = "[" + ", ".join(args) + "]"
    out = out_param(func)
    lib = f"'{func.name}'"
    ctype = out.ctype if out else ""
    if ctype in {"double", "float"}:
        if shape[1] == 1:
            return "float", f"Library::scalar({lib}, '{ctype}', {arglist})"
        return "array", f"Library::vector({lib}, '{ctype}', {shape[1]}, {arglist})"
    if ctype.startswith("rm_measured_out"):
        if shape[1] == 1:
            return "UncertainResult", f"Library::measured_out({lib}, '{ctype}', 1, {arglist})[0]"
        return "array", f"Library::measured_out({lib}, '{ctype}', {shape[1]}, {arglist})"
    fields = struct_fields(model, ctype)
    names = "[" + ", ".join(f"'{field}'" for field in fields) + "]"
    cls = CLASS_OF[re.sub(r"_f32$", "", ctype)]
    helper = "measured_struct" if ctype.startswith("rm_hx_") and "_u" in ctype else "struct"
    return cls, f"new {cls}(...Library::{helper}({lib}, '{ctype}', {names}, {arglist}))"


def propagate_body(func: Func, shape: tuple[int, int]) -> tuple[str, str]:
    """Return the PHP parameter list and the return expression of a propagate wrapper."""
    ctype = "float" if func.name.endswith("_f32") else "double"
    plain = [p for p in func.params if not p.pointer]
    lead = [f"${camel(p.name)}->value" if p.name == "arrangement" else f"${camel(p.name)}"
            for p in plain if p.name in {"arrangement", "shell_passes"}]
    trail = [f"${camel(p.name)}" for p in plain if p.name not in {"arrangement", "shell_passes"}]
    decl = [("Arrangement " if p.name == "arrangement" else "int ") + "$" + camel(p.name)
            for p in plain if p.name in {"arrangement", "shell_passes"}]
    decl += ["array $value", "array $stdDev", "?array $corr"]
    decl += [f"int ${camel(p.name)}" for p in plain
             if p.name not in {"arrangement", "shell_passes"}]
    call = (f"Library::propagate('{func.name}', '{ctype}', [{shape[0]}, {shape[1]}], "
            f"[{', '.join(lead)}], [$value, $stdDev, $corr], [{', '.join(trail)}])")
    return ", ".join(decl), call


def wrapper(model: Model, func: Func, shapes: dict[str, tuple[int, int]]) -> str:
    """Return the PHP source of one wrapper method."""
    shape = shapes.get(base_name(func.name), (0, 1))
    name = method_name(func)
    if func.name in TEXT_HELPERS:
        decl = "int $note" if func.name == "rm_ht_hx_note_text" else ""
        args = "[$note]" if decl else "[]"
        ret, body = "string", f"Library::text('{func.name}', {args})"
    elif func.name.endswith(("_propagate", "_propagate_f32")):
        decl, body = propagate_body(func, shape)
        ret = "Propagation"
    else:
        decl = php_params(func)[0]
        ret, body = wrapper_body(model, func, shape)
    return (f"    /** Call `{func.name}`. */\n"
            f"    public static function {name}({decl}): {ret}\n"
            f"    {{\n        return {body};\n    }}\n")


def hthx_class(model: Model) -> str:
    """Return the source of Hthx.php."""
    shapes = counts(model)
    methods = []
    seen = set()
    for func in model.funcs:
        if func.name in HELPERS:
            continue
        name = method_name(func)
        if name in seen:
            message = f"two functions give the method name {name}"
            raise ValueError(message)
        seen.add(name)
        methods.append(wrapper(model, func, shapes))
    return ("<?php\n" + BANNER + "\ndeclare(strict_types=1);\n\n"
            "namespace RiceMath\\HtHx;\n\n"
            "/** One static method for each function of the C library. */\n"
            "final class Hthx\n{\n" + "\n".join(methods) + "}\n")


def result_class(struct: Struct, cls: str) -> str:
    """Return the source of one readonly result class."""
    measured = struct.name.endswith("_u")
    kind = "UncertainResult" if measured else "float"
    props = ",\n".join(f"        public {kind} ${camel(name)}" for _, name in struct.fields)
    return ("<?php\n" + BANNER + "\ndeclare(strict_types=1);\n\n"
            "namespace RiceMath\\HtHx;\n\n"
            f"/** Result of one call: {', '.join(n for _, n in struct.fields)}. */\n"
            f"final readonly class {cls}\n{{\n    public function __construct(\n"
            f"{props},\n    ) {{\n    }}\n}}\n")


def result_files(model: Model) -> dict[str, str]:
    """Return the source of the readonly result classes."""
    files = {}
    for struct in model.structs:
        cls = CLASS_OF.get(struct.name)
        if cls:
            files[f"php/src/{cls}.php"] = result_class(struct, cls)
    return files


def read_sections(root: Path) -> dict[str, dict[str, str]]:
    """Read the labelled blocks of each section of the canonical function page."""
    text = (root / FUNCTIONS_PAGE).read_text()
    found = {}
    for match in re.finditer(r"(?ms)^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text):
        blocks: dict[str, list[str]] = {}
        label = ""
        for line in match[2].splitlines():
            head = re.match(r"\*\*([^*]+):\*\*", line)
            if head:
                label = head[1]
                blocks[label] = []
            if label:
                blocks[label].append(line)
        entry = {key: "\n".join(lines).strip() for key, lines in blocks.items()}
        found.setdefault(match[1].strip("`"), entry)
    return found


def inputs_text(block: str, func: Func | None) -> str:
    """Return the inputs with units for a table cell."""
    items = []
    for line in block.splitlines():
        match = re.match(r"- `(\w+)`: ([^;]*)", line)
        if match:
            items.append(f"`{camel(match[1])}` ({match[2].strip().rstrip('.')})")
    if not items and func:
        names = [p.name for p in func.params if not p.pointer]
        items = [f"`{camel(name)}`" for name in names]
    return ", ".join(items)


def table(model: Model, sections: dict[str, dict[str, str]]) -> str:
    """Return the function table, one line for each plain function and its forms."""
    groups: dict[str, list[Func]] = {}
    for func in model.funcs:
        if func.name not in HELPERS:
            groups.setdefault(base_name(func.name), []).append(func)
    rows = ["| Function and its forms | Inputs, with units | Result, with unit |",
            "| --- | --- | --- |"]
    for base, forms in groups.items():
        names = ", ".join(f"`{method_name(f)}`" for f in forms)
        section = sections.get(base, {})
        first = forms[0]
        plain_form = None if first.name.endswith("_u") else first
        cell = inputs_text(section.get("Inputs", ""), plain_form)
        result = re.sub(r"^\*\*Result:\*\*\s*", "", section.get("Result", "")).replace("|", "/")
        result = " ".join(result.split()) or "a number"
        rows.append(f"| {names} | {cell or 'none'} | {result} |")
    return "\n".join(rows)


def page_sections(model: Model, sections: dict[str, dict[str, str]]) -> str:
    """Return the function sections and the line of omitted functions."""
    out = []
    emitted = set()
    for func in model.funcs:
        key = strip_name(func.name)
        if func.name in HELPERS or func.name in TEXT_HELPERS or key.endswith("_f32"):
            continue
        if re.search(r"_f32$", key.replace("_propagate", "")):
            continue
        entry = sections.get(key)
        if not entry or "In plain words" not in entry or key in emitted:
            continue
        emitted.add(key)
        fails = entry.get("It fails when", "**It fails when:** An input is not valid.")
        parts = [f"### `{method_name(func)}`", entry["In plain words"], entry.get("Inputs", ""),
                 entry.get("Result", ""), fails.rstrip() + " PHP throws `HtHxException`."]
        out.append("\n\n".join(part for part in parts if part))
    omitted = [name for name, entry in sections.items()
               if name not in emitted
               and "**Availability:** Rust only." not in "\n".join(entry.values())]
    out.append("Not in this language: " + ", ".join(omitted))
    return "\n\n".join(out)


def replace_block(text: str, tag: str, body: str) -> str:
    """Return the text with the lines between two marker comments replaced."""
    begin = f"<!-- {tag}:begin -->"
    end = f"<!-- {tag}:end -->"
    if begin not in text or end not in text:
        message = f"{README}: markers {begin} and {end} are missing"
        raise ValueError(message)
    head, _, rest = text.partition(begin)
    _, _, tail = rest.partition(end)
    return f"{head}{begin}\n\n{body}\n\n{end}{tail}"


def build(root: Path) -> dict[str, str]:
    """Return the text of every generated file, by path."""
    model = parse_headers(root)
    sections = read_sections(root)
    omitted = [f.name for f in model.funcs if f.name.endswith(("_ratio", "_i64"))]
    full = model
    model = Model(model.structs, tuple(f for f in model.funcs if f.name not in omitted))
    files = {
        "php/not-in-this-package.tsv":
            "rm_hx_error_kind\tthe package turns the status of a call into an ErrorKind\n"
            "rm_hx_error_kind_name\tthe package turns the status of a call into an ErrorKind\n" +
            "".join(n + "\tthe forms of this language come with its own task\n" for n in omitted),
        "php/src/declarations.h": declarations(full),
        "php/src/Hthx.php": hthx_class(model),
    }
    files.update(result_files(model))
    page = (root / README).read_text()
    page = replace_block(page, "function-table", table(model, sections))
    page = replace_block(page, "function-sections", page_sections(model, sections))
    files[README] = page
    return files


def main(argv: list[str]) -> int:
    """Write the generated files, or compare them with `--check`."""
    files = build(ROOT)
    if "--check" in argv:
        stale = [name for name, text in files.items()
                 if not (ROOT / name).is_file() or (ROOT / name).read_text() != text]
        for name in stale:
            print(f"gen_php: {name} is not up to date; run python3 tools/gen_php.py")
        return 1 if stale else 0
    for name, text in files.items():
        (ROOT / name).write_text(text)
    print(f"gen_php: wrote {len(files)} files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
