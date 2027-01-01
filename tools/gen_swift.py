"""Write the Swift wrapper files, the function table of the page and the list of left-out calls.

The input is the two C headers of the library. Run `python3 tools/gen_swift.py` to write the
files and `python3 tools/gen_swift.py --check` to fail when a file differs from the headers.
Only the Python standard library is used.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADERS = ("capi/include/ricemath_hx.h", "capi/include/ricemath_ht_hx_uncertain.h")
SOURCES = "swift/Sources/RiceMathHtHx"
TESTS = "swift/tests/RiceMathHtHxTests"
PAGE = "swift/README.md"
LEFT_OUT = "swift/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT. Written by python3 tools/gen_swift.py from the C headers.\n"
HELPERS = {"rm_hx_error_kind", "rm_hx_error_kind_name", "rm_hx_version", "rm_ht_hx_note_text"}
NUMBER_REASON = "the forms of this language come with its own task"
PROPAGATE_REASON = (
    "lower-level propagate call; the package calls the measured form, which propagates the "
    "standard deviation itself"
)
# Function numbers of the replay data, in the order of the data file.
REPLAY_NAMES = (
    "crossflow_cmax_mixed_effectiveness",
    "crossflow_cmin_mixed_effectiveness",
    "crossflow_both_mixed_effectiveness",
    "crossflow_cmax_mixed_ntu",
    "crossflow_cmin_mixed_ntu",
    "crossflow_both_mixed_peak",
    "crossflow_both_mixed_ntu",
    "crossflow_unmixed_effectiveness",
    "crossflow_unmixed_effectiveness_approx",
    "crossflow_unmixed_ntu",
    "counterflow_ntu",
    "parallel_flow_ntu",
    "phase_change_ntu",
    "shell_tube_correction_factor",
    "shell_tube_max_p",
    "correction_factor",
    "log_mean_temperature_difference",
    "counterflow_lmtd",
    "parallel_flow_lmtd",
    "p_and_r",
    "mean_temperature_difference",
    "ua_from_temperatures",
    "shell_tube_effectiveness",
    "shell_tube_ntu",
    "series_counterflow_effectiveness",
    "series_counterflow_unit_effectiveness",
    "series_parallel_effectiveness",
    "series_parallel_unit_effectiveness",
    "counterflow_effectiveness",
    "parallel_flow_effectiveness",
    "phase_change_effectiveness",
    "counterflow_temperatures_at",
    "parallel_flow_temperatures_at",
    "effectiveness",
    "rate",
    "ntu",
    "size_ua",
)
# Result shapes: name and the Swift field names, in the order of the C struct or array.
SHAPES = {
    "peak": ("Peak", ("ntu", "effectiveness")),
    "rating": ("Rating", ("duty", "tHotOut", "tColdOut")),
    "p_and_r": ("PAndR", ("p", "r")),
    "temperatures_at": ("Temperatures", ("tHot", "tCold")),
}
FLAVORS = (
    ("", False, False),
    ("Float", True, False),
    ("Measured", False, True),
    ("MeasuredFloat", True, True),
)


@dataclass
class Proto:
    """One C prototype of the headers."""

    name: str
    params: list[tuple[str, str]]
    comment: str
    pair: bool = False

    @property
    def kind(self) -> str:
        """Return plain, measured or propagate."""
        if self.name.endswith(("_ratio", "_i64")):
            return "number_form"
        if self.name.endswith(("_propagate", "_propagate_f32")):
            return "propagate"
        return "measured" if self.name.endswith("_u") else "plain"

    @property
    def single(self) -> bool:
        """Return True for the 32-bit form."""
        return self.name.endswith(("_f32", "_f32_u"))

    @property
    def base(self) -> str:
        """Return the shared name of the 64-bit, 32-bit and measured forms."""
        text = re.sub(r"^rm_(ht_)?hx_", "", self.name)
        text = re.sub(r"_u$", "", text)
        text = re.sub(r"_propagate(_f32)?$", "", text)
        return re.sub(r"_f32$", "", text)


def camel(snake: str) -> str:
    """Return the lowerCamelCase spelling of a snake_case name."""
    head, *tail = snake.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def normal(name: str) -> str:
    """Return the name that tools/check_pages.py compares."""
    return name.replace("_", "").lower()


def parse(root: Path) -> list[Proto]:
    """Read every function prototype of the two headers."""
    found: list[Proto] = []
    for header in HEADERS:
        comment = ""
        for line in (root / header).read_text().splitlines():
            note = re.match(r"^/\* (\w+): (.+) \*/$", line)
            if note:
                comment = note.group(2)
            match = re.match(r"^(?:int32_t|const char \*)\s*(rm_\w+)\((.*?)\);(.*)$", line)
            if not match:
                continue
            raw = [] if match.group(2) == "void" else match.group(2).split(", ")
            params = [tuple(part.rsplit(" ", 1)) for part in raw]
            proto = Proto(match.group(1), [(a.replace(" *", "*"), b) for a, b in params], comment)
            proto.pair = "2 measured outputs" in match.group(3)
            found.append(proto)
            comment = ""
    pairs = {p.base for p in found if p.pair}
    for proto in found:
        proto.pair = proto.kind != "propagate" and proto.base in pairs
    return found


def swift_params(proto: Proto) -> list[tuple[str, str, str]]:
    """Return the Swift label, type and C argument of each input."""
    single = proto.single
    real = "Float" if single else "Double"
    kinds = {"int32_t": ("Arrangement", ".rawValue"), "uint32_t": ("UInt32", "")}
    result = []
    for ctype, name in proto.params[:-2]:
        if ctype in kinds:
            result.append((camel(name), kinds[ctype][0], camel(name) + kinds[ctype][1]))
        elif ctype.startswith("rm_measured"):
            result.append(
                (camel(name), "Measured" + ("Float" if single else ""), camel(name) + ".raw")
            )
        elif ctype in {"double", "float"}:
            result.append((camel(name), real, camel(name)))
        else:
            message = f"{proto.name}: unknown parameter type {ctype}"
            raise SystemExit(message)
    return result


def shape_of(proto: Proto) -> str:
    """Return the shape key of a result with several values."""
    ctype = proto.params[-2][0].rstrip("*")
    match = re.match(r"rm_hx_(peak|rating)", ctype)
    if match:
        return match.group(1)
    if proto.pair:
        for key in ("p_and_r", "temperatures_at"):
            if proto.base.endswith(key):
                return key
    return ""


def result_type(proto: Proto) -> str:
    """Return the Swift result type of a plain or measured call."""
    ctype = proto.params[-2][0].rstrip("*")
    suffix = ("Measured" if proto.kind == "measured" else "") + ("Float" if proto.single else "")
    shape = shape_of(proto)
    if shape:
        return SHAPES[shape][0] + suffix
    if ctype in {"double", "float", "rm_measured_out", "rm_measured_out_f32"}:
        if proto.kind == "measured":
            return "MeasuredResult" + ("Float" if proto.single else "")
        return "Float" if proto.single else "Double"
    message = f"{proto.name}: unknown result type {ctype}"
    raise SystemExit(message)


def out_lines(proto: Proto) -> tuple[list[str], str]:
    """Return the lines that declare the output and the expression that reads it."""
    ctype = proto.params[-2][0].rstrip("*")
    shape = shape_of(proto)
    result = result_type(proto)
    real = "Float" if proto.single else "Double"
    measured = proto.kind == "measured"
    if shape in {"peak", "rating"}:
        fields = SHAPES[shape][1]
        cfields = {"tHotOut": "t_hot_out", "tColdOut": "t_cold_out"}
        wrap = f"MeasuredResult{'Float' if proto.single else ''}" if measured else ""
        parts = [f"{f}: {wrap}(out.{cfields.get(f, f)})" for f in fields]
        return [f"var out = {ctype}()"], f"{result}({', '.join(parts)})"
    if proto.pair:
        fields = SHAPES[shape][1]
        if measured:
            init = f"[{ctype}](repeating: {ctype}(), count: 2)"
            parts = [
                f"{f}: MeasuredResult{'Float' if proto.single else ''}(out[{i}])"
                for i, f in enumerate(fields)
            ]
        else:
            init = f"[{real}](repeating: 0, count: 2)"
            parts = [f"{f}: out[{i}]" for i, f in enumerate(fields)]
        return [f"var out = {init}"], f"{result}({', '.join(parts)})"
    if measured:
        return [f"var out = {ctype}()"], f"{result}(out)"
    return [f"var out: {real} = 0"], "out"


def function_text(proto: Proto) -> str:
    """Return the Swift source of one wrapper function."""
    params = swift_params(proto)
    declared = ", ".join(f"{label}: {kind}" for label, kind, _ in params)
    lines, value = out_lines(proto)
    arguments = ", ".join([arg for _, _, arg in params] + ["&out", "&detail"])
    body = [f"    {line}" for line in lines]
    body += [
        "    var detail = rm_hx_error_detail()",
        f"    let status = {proto.name}({arguments})",
        "    try throwIfFailed(status, detail)",
        f"    return {value}",
    ]
    head = f"/// {proto.comment}\n" if proto.comment else ""
    signature = f"public func {camel(proto.base)}({declared}) throws -> {result_type(proto)} {{"
    return head + signature + "\n" + "\n".join(body) + "\n}\n"


def types_text() -> str:
    """Return the source of the result structs."""
    out = [BANNER, "// Result structs of the package. Each one is Sendable.\n"]
    for name, fields in SHAPES.values():
        for suffix, single, measured in FLAVORS:
            real = "MeasuredResult" if measured else "Double"
            real += "Float" if measured and single else ""
            real = real if measured else ("Float" if single else "Double")
            out.append(f"\npublic struct {name}{suffix}: Sendable {{")
            out.extend(f"    public let {field}: {real}" for field in fields)
            out.append("}\n")
    return "\n".join(out)


def wrappers_text(protos: list[Proto], kind: str) -> str:
    """Return the source of all wrapper functions of one kind."""
    chosen = [p for p in protos if p.kind == kind and p.name not in HELPERS]
    head = f"{BANNER}\nimport CRiceMathHtHx\n"
    return head + "\n" + "\n".join(function_text(p) for p in chosen)


def replay_text(protos: list[Proto]) -> str:
    """Return the source of the table that the replay test calls."""
    plain = {p.base: p for p in protos if p.kind == "plain" and not p.single}
    out = [
        BANNER,
        "@testable import RiceMathHtHx\n",
        "func replayCall(_ index: Int, single: Bool, _ a: [Double]) throws -> [String] {",
        "    switch (index, single) {",
    ]
    for index, name in enumerate(REPLAY_NAMES):
        if name not in plain:
            message = f"replay name {name} is not in the headers"
            raise SystemExit(message)
        for single in (False, True):
            proto = plain[name]
            args = []
            for i, (ctype, label) in enumerate(proto.params[:-2]):
                if ctype == "int32_t":
                    value = f"try arrangement(a[{i}])"
                elif ctype == "uint32_t":
                    value = f"count(a[{i}])"
                else:
                    value = f"Float(a[{i}])" if single else f"a[{i}]"
                args.append(f"{camel(label)}: {value}")
            call = f"        return try {camel(name)}({', '.join(args)}).replayBits"
            out.extend((f"    case ({index}, {str(single).lower()}):", call))
    out += ["    default:", "        throw ReplayError.unknownFunction(index)", "    }", "}\n"]
    names = ", ".join(f'"{camel(n)}"' for n in REPLAY_NAMES)
    out.extend(
        (f"let replayNames: Set<String> = [{names}]", f"let REPLAY_COUNT = {len(REPLAY_NAMES)}\n")
    )
    for name, fields in SHAPES.values():
        for suffix in ("", "Float"):
            body = ", ".join(f"Double({f}).bitPattern" for f in fields)
            out.extend(
                (
                    f"extension {name}{suffix}: ReplayBits {{",
                    f"    var replayBits: [String] {{ bitStrings([{body}]) }}",
                    "}\n",
                )
            )
    return "\n".join(out)


def reference(root: Path) -> dict[str, dict[str, str]]:
    """Read the sections of docs/pages/functions.md: heading, plain words, inputs, result."""
    source = (root / "docs/pages/functions.md").read_text()
    clean = re.sub(r"(?ms)^(`{3,}|~{3,}).*?^\1[^\n]*$", "", source)
    found = {}
    for heading, body in re.findall(r"(?ms)^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", clean):
        tail = body.partition("**In plain words:**")[2].lstrip().split("\n\n", 1)[0]
        inputs = re.findall(r"(?m)^- `(\w+)`: ([^;\n]*)", body)
        result = re.search(r"(?m)^\*\*Result:\*\* (.*)$", body)
        found[heading.strip("`")] = {
            "plain": " ".join(tail.splitlines()).strip(),
            "inputs": ", ".join(f"`{n}` ({u})" for n, u in inputs) or "none",
            "result": result.group(1).replace("|", "/") if result else "",
        }
    return found


def page_region(protos: list[Proto], root: Path) -> str:
    """Return the text between the two markers of the page."""
    docs = reference(root)
    by_norm = {normal(key): value for key, value in docs.items()}
    bases = sorted(
        {
            p.base
            for p in protos
            if p.kind not in ("propagate", "number_form") and p.name not in HELPERS
        }
    )
    rows = ["| Function | Inputs (with units) | Result (with unit) |", "| --- | --- | --- |"]
    sections = []
    for base in bases:
        plain = next(p for p in protos if p.base == base and p.kind == "plain" and not p.single)
        labels = "".join(f"{label}:" for label, _, _ in swift_params(plain))
        item = by_norm.get(normal(base), {"plain": "", "inputs": "see the C header", "result": ""})
        rows.append(f"| `{camel(base)}({labels})` | {item['inputs']} | {item['result']} |")
        if item["plain"]:
            sections.append(f"### `{camel(base)}`\n\n**In plain words:** {item['plain']}\n")
    known = {normal(base) for base in bases}
    omitted = [
        word
        for key in docs
        for word in re.findall(r"[A-Za-z_]\w*", key)
        if normal(word) not in known
    ]
    lines = [
        BEGIN,
        "",
        *rows,
        "",
        "Not in this language: " + ", ".join(omitted),
        "",
        "\n".join(sections),
        END,
    ]
    return "\n".join(lines)


def left_out_text(protos: list[Proto]) -> str:
    """Return the list of header functions that the package does not wrap."""
    return "".join(
        f"{p.name}\t{PROPAGATE_REASON if p.kind == 'propagate' else NUMBER_REASON}\n"
        for p in sorted(protos, key=lambda p: p.name)
        if p.kind in ("propagate", "number_form")
    )


def outputs(root: Path) -> dict[str, str]:
    """Return the text of every generated file, by path."""
    protos = parse(root)
    page = root / PAGE
    text = page.read_text() if page.is_file() else ""
    head, _, rest = text.partition(BEGIN)
    tail = rest.partition(END)[2]
    result = {
        f"{SOURCES}/Types.swift": types_text(),
        f"{SOURCES}/Plain.swift": wrappers_text(protos, "plain"),
        f"{SOURCES}/Measured.swift": wrappers_text(protos, "measured"),
        f"{TESTS}/ReplayTable.swift": replay_text(protos),
        LEFT_OUT: left_out_text(protos),
    }
    if rest:
        result[PAGE] = head + page_region(protos, root) + tail
    return result


def main(arguments: list[str]) -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in arguments
    bad = []
    for name, text in outputs(ROOT).items():
        path = ROOT / name
        if check:
            if not path.is_file() or path.read_text() != text:
                bad.append(name)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    for name in bad:
        sys.stderr.write(f"gen_swift: {name} differs from the headers; run tools/gen_swift.py\n")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
