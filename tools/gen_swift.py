"""Write the Swift wrapper files and the function table of swift/README.md.

The input is capi/include/ricemath_gum.h and docs/pages/functions.md.
Run without an argument to write the files. Run with --check to find a difference.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

HEADER_FILE = Path("capi/include/ricemath_gum.h")
FUNCTIONS = Path("docs/pages/functions.md")
OUT = Path("swift/Sources/RiceMathGum")
README = Path("swift/README.md")
TSV = Path("swift/not-in-this-package.tsv")
BEGIN = "<!-- swift-functions:begin -->"
END = "<!-- swift-functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_gum.h.\n"
PLAIN = "**In plain words:**"
CALLBACK_REASON = "the function takes a C callback or a distribution list; not in this release"
SCALAR = {
    "double": "Double",
    "float": "Float",
    "uint32_t": "UInt32",
    "int32_t": "Int32",
    "uint64_t": "UInt64",
    "size_t": "Int",
}
# The number of values that a function writes in its out buffer (the header does not say).
OUT_COUNT = {
    "acceptance_limits": 2,
    "acceptance_limits_guarded": 2,
    "degree_of_equivalence": 3,
    "pairwise_degree_of_equivalence": 3,
    "degree_of_equivalence_to_weighted_mean": 3,
    "consistency_chi_square": 3,
    "consensus_dersimonian_laird": 3,
    "consensus_mandel_paule": 3,
}
KEYWORDS = {"in", "is", "as", "func", "let", "var", "init", "repeat", "default", "operator"}
PROTOTYPE = re.compile(r"^int32_t (rm_gum_\w+)\((.*)\);$")
NAME_LINE = re.compile(r"^(?:int32_t|const char \*)\s*(rm_gum_\w+)\(")


@dataclass
class Param:
    """Hold one C parameter and how Swift passes it."""

    name: str
    ctype: str
    mode: str = "scalar"
    length: str = ""


@dataclass
class Func:
    """Hold one C function of the header."""

    cname: str
    base: str
    single: bool
    params: list[Param] = field(default_factory=list)

    @property
    def callback(self) -> bool:
        """Return true when the function takes a callback or a distribution."""
        return any("_fn" in p.ctype or "distribution" in p.ctype for p in self.params)


def camel(name: str) -> str:
    """Return the snake_case name in lowerCamelCase."""
    head, *rest = name.split("_")
    return head + "".join(part.capitalize() for part in rest)


def safe(name: str) -> str:
    """Return a Swift identifier for a C name."""
    word = camel(name)
    return f"`{word}`" if word in KEYWORDS else word


def split_param(text: str) -> tuple[str, str]:
    """Split one C parameter into its type and its name."""
    match = re.match(r"^(.*?)(\w+)$", text.strip())
    if match is None:
        message = f"cannot read the parameter: {text}"
        raise SystemExit(message)
    return match.group(1).replace(" ", "").replace("const", "const "), match.group(2)


def classify(raw: list[tuple[str, str]], base: str) -> list[Param]:
    """Give each parameter its mode: scalar, in, inout, out, detail or length."""
    params: list[Param] = []
    names = [n for _, n in raw]
    for ctype, name in raw:
        param = Param(name, ctype)
        if name == "detail":
            param.mode = "detail"
        elif name.startswith("out") and ctype.endswith("*"):
            param.mode = "out"
        elif ctype.endswith("*") and f"{name}_len" in names:
            param.mode = "in" if ctype.startswith("const") else "inout"
            param.length = f"{name}_len"
        elif name.endswith("_len") and name[:-4] in names:
            param.mode = "length"
        params.append(param)
    del base
    return params


def parse_header(text: str) -> list[Func]:
    """Return the functions of the header that report an error detail."""
    funcs: list[Func] = []
    for line in text.split("\n"):
        match = PROTOTYPE.match(line)
        if match is None or "rm_gum_error_detail *detail" not in line:
            continue
        cname = match.group(1)
        raw = [split_param(p) for p in match.group(2).split(", ")]
        base = cname.removeprefix("rm_gum_")
        single = base.endswith("_f32")
        base = base.removesuffix("_f32")
        funcs.append(Func(cname, base, single, classify(raw, base)))
    return funcs


def swift_scalar(func: Func, param: Param) -> str:
    """Return the Swift type of a scalar parameter."""
    if param.name == "rule":
        return "Rule"
    if param.name == "kind" and func.base == "score_class":
        return "ScoreKind"
    return SCALAR[param.ctype]


def ptr_base(ctype: str) -> str:
    """Return the C element type of a pointer type."""
    return ctype.removeprefix("const ").rstrip("*")


def out_params(func: Func) -> list[Param]:
    """Return the output parameters of a function."""
    return [p for p in func.params if p.mode == "out"]


def out_type(func: Func, param: Param) -> str:
    """Return the Swift type of one output value."""
    base = ptr_base(param.ctype)
    if base.startswith("rm_gum_mc_summary_values"):
        return "McSummaryValuesFloat" if base.endswith("_f32") else "McSummaryValues"
    if param.name == "out_decision":
        return "Bool"
    if func.base == "score_class":
        return "ScoreClass"
    one = SCALAR[base]
    return f"[{one}]" if func.base in OUT_COUNT else one


def return_type(func: Func) -> str:
    """Return the Swift result type of a function."""
    outs = out_params(func)
    if len(outs) == 1:
        return out_type(func, outs[0])
    return "(" + ", ".join(f"{out_label(p)}: {out_type(func, p)}" for p in outs) + ")"


def arguments(func: Func) -> list[Param]:
    """Return the parameters that the Swift caller gives."""
    return [p for p in func.params if p.mode in {"scalar", "in", "inout"}]


def swift_arg_type(func: Func, param: Param) -> str:
    """Return the Swift type of one argument."""
    if param.mode == "scalar":
        return swift_scalar(func, param)
    return f"[{SCALAR[ptr_base(param.ctype)]}]"


def swift_name(func: Func) -> str:
    """Return the Swift method name of a function."""
    return camel(func.base)


def signature(func: Func, name: str) -> str:
    """Return the Swift declaration text up to the throws arrow."""
    args = []
    for p in arguments(func):
        kind = swift_arg_type(func, p)
        args.append(f"{safe(p.name)}: {'inout ' if p.mode == 'inout' else ''}{kind}")
    return f"{name}({', '.join(args)}) throws -> {return_type(func)}"


def method_names(funcs: list[Func]) -> dict[str, str]:
    """Map each C name to its Swift name; a Float form with equal argument types gets Float."""
    names: dict[str, str] = {}
    shapes: dict[str, list[str]] = {}
    for f in funcs:
        shape = [swift_arg_type(f, p) for p in arguments(f)]
        key = swift_name(f)
        taken = shapes.get(key)
        names[f.cname] = key
        if taken is not None and taken == shape:
            names[f.cname] = key + "Float"
        shapes[key] = shapes.get(key, shape)
    return names


def call_args(func: Func) -> str:
    """Return the argument list of the C call."""
    parts = []
    for p in func.params:
        if p.mode == "scalar":
            suffix = ".rawValue" if swift_scalar(func, p) in {"Rule", "ScoreKind"} else ""
            parts.append(safe(p.name) + suffix)
        elif p.mode in {"in", "inout"}:
            parts.append(("&" if p.mode == "inout" else "") + safe(p.name))
        elif p.mode == "length":
            parts.append(safe(p.name))
        elif p.mode == "detail":
            parts.append("&detail")
        else:
            parts.append("&" + safe(p.name))
    return ", ".join(parts)


def out_label(param: Param) -> str:
    """Return the label of one output value in a tuple."""
    return "accept" if param.name == "out_decision" else param.name.removeprefix("out_")


def out_declaration(func: Func, param: Param) -> str:
    """Return the Swift line that makes one output variable."""
    base = ptr_base(param.ctype)
    name = safe(param.name)
    if base.startswith("rm_gum_mc_summary_values"):
        return f"var {name} = {base}()"
    if func.base in OUT_COUNT:
        zero = "0" if SCALAR[base] != "Double" else "0.0"
        return f"var {name} = [{SCALAR[base]}](repeating: {zero}, count: {OUT_COUNT[func.base]})"
    return f"var {name}: {SCALAR[base]} = 0"


def out_value(func: Func, param: Param) -> str:
    """Return the Swift expression of one output value."""
    base = ptr_base(param.ctype)
    name = safe(param.name)
    if base.startswith("rm_gum_mc_summary_values"):
        return f"{out_type(func, param)}({name})"
    if param.name == "out_decision":
        return f"{name} == 0"
    if func.base == "score_class":
        return f"ScoreClass(rawValue: {name}) ?? .unsatisfactory"
    return name


def length_line(param: Param) -> str:
    """Return the Swift line that reads the length of an array."""
    array = safe(param.name.removesuffix("_len"))
    return f"        let {safe(param.name)} = {array}.count\n"


def render_method(func: Func, name: str) -> str:
    """Return the Swift source of one wrapper method."""
    lines = [f"    /// Calls `{func.cname}`; throws `GumError` on a rejected input.\n"]
    lines.append(f"    public static func {signature(func, name)} {{\n")
    lines.extend(length_line(p) for p in func.params if p.mode == "length")
    lines.append("        var detail = rm_gum_error_detail()\n")
    outs = out_params(func)
    lines.extend(f"        {out_declaration(func, p)}\n" for p in outs)
    lines.append(f"        let status = {func.cname}({call_args(func)})\n")
    lines.append("        try check(status, detail)\n")
    values = [out_value(func, p) for p in outs]
    if len(values) == 1:
        lines.append(f"        return {values[0]}\n")
    else:
        labels = [out_label(p) for p in outs]
        pairs = ", ".join(f"{a}: {v}" for a, v in zip(labels, values, strict=True))
        lines.append(f"        return ({pairs})\n")
    lines.append("    }\n\n")
    return "".join(lines)


def render_gum(funcs: list[Func]) -> str:
    """Return the text of Gum.swift."""
    names = method_names([f for f in funcs if not f.callback])
    body = [f"{BANNER}\nimport CRiceMathGum\n\nextension Gum {{\n"]
    body.extend(render_method(f, names[f.cname]) for f in funcs if not f.callback)
    return "".join(body).rstrip("\n") + "\n}\n"


def render_types() -> str:
    """Return the text of Types.swift."""
    return BANNER + TYPES


TYPES = """
import CRiceMathGum

/// The kind of an error of the library.
public enum GumErrorKind: Int, Sendable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
}

/// An error of the library. `field` and `reason` are empty when the library gives no detail.
public struct GumError: Error, Sendable, Equatable {
    /// The status code of the C library.
    public let code: Int32
    /// The kind of the error.
    public let kind: GumErrorKind
    /// The position of the input that is wrong, or -1 when there is none.
    public let position: Int
    /// The name of the input that is wrong.
    public let field: String
    /// What is wrong.
    public let reason: String

    init(code: Int32, detail: rm_gum_error_detail) {
        self.code = code
        self.kind = GumErrorKind(rawValue: Int(code & 255)) ?? .unknownError
        self.position = Int(code >> 8) - 1
        self.field = text(of: detail.field)
        self.reason = text(of: detail.reason)
    }
}

/// A rule for a conformity decision.
public enum Rule: Int32, Sendable {
    case simpleAcceptance = 0
    case guardBand = 1
    case minProbability = 2
}

/// The kind of a laboratory comparison score.
public enum ScoreKind: Int32, Sendable {
    case en = 0
    case zeta = 1
    case z = 2
    case zPrime = 3
}

/// The class of a score.
public enum ScoreClass: Int32, Sendable {
    case satisfactory = 0
    case questionable = 1
    case unsatisfactory = 2
}

/// A summary of Monte Carlo values: the mean, the standard uncertainty and two ranges.
public struct McSummaryValues: Sendable, Equatable {
    public let mean: Double
    public let standardUncertainty: Double
    public let symmetricLow: Double
    public let symmetricHigh: Double
    public let shortestLow: Double
    public let shortestHigh: Double

    init(_ c: rm_gum_mc_summary_values) {
        mean = c.mean
        standardUncertainty = c.standard_uncertainty
        symmetricLow = c.symmetric_low
        symmetricHigh = c.symmetric_high
        shortestLow = c.shortest_low
        shortestHigh = c.shortest_high
    }
}

/// The single precision form of `McSummaryValues`.
public struct McSummaryValuesFloat: Sendable, Equatable {
    public let mean: Float
    public let standardUncertainty: Float
    public let symmetricLow: Float
    public let symmetricHigh: Float
    public let shortestLow: Float
    public let shortestHigh: Float

    init(_ c: rm_gum_mc_summary_values_f32) {
        mean = c.mean
        standardUncertainty = c.standard_uncertainty
        symmetricLow = c.symmetric_low
        symmetricHigh = c.symmetric_high
        shortestLow = c.shortest_low
        shortestHigh = c.shortest_high
    }
}

func text<T>(of tuple: T) -> String {
    withUnsafeBytes(of: tuple) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
}

func check(_ status: Int32, _ detail: rm_gum_error_detail) throws {
    if status != 0 {
        throw GumError(code: status, detail: detail)
    }
}

/// The functions of the library.
public enum Gum {
    /// Calls `rm_gum_version`.
    public static func version() -> String {
        String(cString: rm_gum_version())
    }

    /// Calls `rm_gum_error_kind`.
    public static func errorKind(code: Int32) -> Int32 {
        rm_gum_error_kind(code)
    }

    /// Calls `rm_gum_error_kind_name`.
    public static func errorKindName(code: Int32) -> String {
        String(cString: rm_gum_error_kind_name(code))
    }
}
"""


def norm(name: str) -> str:
    """Return the name in lower case without a sign that is not a letter or digit."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def sections(text: str) -> dict[str, list[str]]:
    """Map the normalised name of each ### header of functions.md to its lines."""
    found: dict[str, list[str]] = {}
    current: list[str] | None = None
    for line in text.split("\n"):
        if line.startswith("### "):
            current = found.setdefault(norm(line[4:]), [line[4:].strip()])
        elif line.startswith("#"):
            current = None
        elif current is not None:
            current.append(line)
    return found


def first_sentence(text: str) -> str:
    """Return the first sentence of a text, without a table bar."""
    return re.split(r"(?<=[.])\s", text.strip(), maxsplit=1)[0].replace("|", "/")


def part_of(lines: list[str], label: str) -> list[str]:
    """Return the lines after a bold label up to the next bold label."""
    out: list[str] = []
    active = False
    for line in lines:
        if line.startswith("**"):
            active = line.startswith(label)
            if active and line[len(label) :].strip():
                out.append(line[len(label) :].strip())
        elif active and line.strip():
            out.append(line)
    return out


def table_row(name: str, group: list[Func], docs: dict[str, list[str]]) -> str:
    """Return one table line for one Swift function name."""
    lines = docs.get(norm(name), [])
    inputs = [first_sentence(b[2:]) for b in part_of(lines, "**Inputs:**")]
    if not inputs:
        inputs = [f"`{p.name}`" for p in arguments(group[0])]
    result = part_of(lines, "**Result:**")
    text = first_sentence(result[0]) if result else "The value that the C function gives."
    return f"| `{name}` | {'; '.join(inputs) or 'none'} | {text} |"


def function_section(group: list[Func], lines: list[str], names: dict[str, str]) -> list[str]:
    """Return the page section of one function of functions.md."""
    plain = next((x for x in lines if x.startswith(PLAIN)), PLAIN)
    sigs = "\\n".join(f"Gum.{signature(f, names[f.cname])}" for f in group)
    out = [f"### {lines[0]}", "", plain, "", "```swift", sigs.replace("\\n", "\n"), "```", ""]
    inputs = part_of(lines, "**Inputs:**")
    if inputs:
        out += ["**Inputs:**", *inputs, ""]
    result = part_of(lines, "**Result:**")
    if result:
        out += ["**Result:** " + " ".join(result), ""]
    return out


def groups_of(funcs: list[Func], names: dict[str, str]) -> dict[str, list[Func]]:
    """Group the wrapped functions by Swift name, in header order."""
    grouped: dict[str, list[Func]] = {}
    for f in funcs:
        if not f.callback:
            grouped.setdefault(camel(f.base), []).append(f)
    del names
    return grouped


def render_table(funcs: list[Func], functions_text: str) -> str:
    """Return the text between the two marker comments of the page."""
    names = method_names([f for f in funcs if not f.callback])
    grouped = groups_of(funcs, names)
    docs = sections(functions_text)
    head = ["| Function | Inputs, with units | Result, with unit |", "| --- | --- | --- |"]
    body = [table_row(n, g, docs) for n, g in grouped.items()]
    body.insert(0, "| `version` | none | The version text of the C library. |")
    note = ["", "Each function has a `Double` form and a `Float` form.", ""]
    wanted = {norm(n): n for n in grouped}
    secs: list[str] = []
    missing: list[str] = []
    for key, lines in docs.items():
        if key in wanted:
            secs += function_section(grouped[wanted[key]], lines, names)
        else:
            missing.append(lines[0])
    if missing:
        secs += ["Not in this language: " + ", ".join(missing) + ".", ""]
    return "\n".join([BEGIN, *head, *body, *note, *secs, END])


def render_tsv(funcs: list[Func]) -> str:
    """Return the text of not-in-this-package.tsv."""
    rows = [f"{f.cname}\t{CALLBACK_REASON}\n" for f in funcs if f.callback]
    return "# function\treason (a C function that this package does not wrap)\n" + "".join(rows)


def update_readme(text: str, table: str) -> str:
    """Return the page text with the generated block replaced."""
    start = text.find(BEGIN)
    stop = text.find(END)
    if start < 0 or stop < start:
        message = "swift/README.md has no pair of generator marker comments"
        raise SystemExit(message)
    return text[:start] + table + text[stop + len(END) :]


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check compare them."""
    funcs = parse_header(HEADER_FILE.read_text(encoding="utf-8"))
    table = render_table(funcs, FUNCTIONS.read_text(encoding="utf-8"))
    wanted = {
        OUT / "Gum.swift": render_gum(funcs),
        OUT / "Types.swift": render_types(),
        TSV: render_tsv(funcs),
        README: update_readme(README.read_text(encoding="utf-8"), table),
    }
    bad = 0
    for path, text in wanted.items():
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"gen_swift: {path} differs from the generator output", file=sys.stderr)
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
