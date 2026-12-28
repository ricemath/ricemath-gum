"""Generate the PHP package files from the C header (standard library only).

Run: gen_php.py [--check]. It writes php/src/declarations.h, php/src/Gum.php and the function
part of php/README.md. With --check it writes nothing and fails when a file is out of date.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

HEADER = Path("capi/include/ricemath_gum.h")
DECL = Path("php/src/declarations.h")
GUM = Path("php/src/Gum.php")
PAGE = Path("php/README.md")
SKIP = Path("php/not-in-this-package.tsv")
FUNCS_MD = Path("docs/pages/functions.md")
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
CALLBACKS = {
    "rm_gum_model_fn": "model",
    "rm_gum_model_fn_f32": "model",
    "rm_gum_taylor_fn": "taylor",
    "rm_gum_taylor_fn_f32": "taylor",
    "rm_gum_random_fn": "random",
}
MULTI = {
    "acceptance_limits": 2,
    "acceptance_limits_guarded": 2,
    "degree_of_equivalence": 3,
    "pairwise_degree_of_equivalence": 3,
    "degree_of_equivalence_to_weighted_mean": 3,
    "consistency_chi_square": 3,
    "consensus_dersimonian_laird": 3,
    "consensus_mandel_paule": 3,
}
NULLABLE_FUNCS = {
    "conformity_probability",
    "nonconformance_probability",
    "conformity_decision",
    "consumer_risk",
    "producer_risk",
}
NULLABLE_NAMES = {"lower", "upper", "a_lower", "a_upper"}
ALIASES = {"decision": "conformity_decision"}
SCALARS = {"double": "float", "float": "float"}
INTS = {"size_t", "uint32_t", "int32_t", "uint64_t"}
RESULT_CLASSES = {
    "rm_gum_mc_summary_values": "McSummaryValues",
    "rm_gum_mc_summary_values_f32": "McSummaryValues",
    "rm_gum_mc_result": "McResult",
    "rm_gum_mc_result_f32": "McResult",
}


@dataclass
class Func:
    """One C function: its name, its parameters and the comment before it."""

    name: str
    params: list[tuple[str, str]]
    doc: str
    ret: str = "int32_t"


@dataclass
class Arg:
    """The PHP side of one or more C arguments."""

    decl: str = ""
    pre: list[str] = field(default_factory=list)
    call: list[str] = field(default_factory=list)
    post: list[str] = field(default_factory=list)


def norm(name: str) -> str:
    """Return the name in lower case without any sign that is not a letter or digit."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def camel(name: str) -> str:
    """Return the snake case name in camel case."""
    first, *rest = name.split("_")
    return first + "".join(p[:1].upper() + p[1:] for p in rest)


def split_param(text: str) -> tuple[str, str]:
    """Return the type and the name of one C parameter."""
    text = text.strip()
    match = re.match(r"^(.*?)(\w+)(\[\d+\])?$", text)
    if not match:
        message = f"cannot read the parameter: {text}"
        raise ValueError(message)
    return match.group(1).replace(" *", "*").strip().replace("*", " *").replace("  ", " "), match.group(2)


def parse(text: str) -> tuple[list[str], list[Func]]:
    """Return the typedef lines and the functions of the header text."""
    typedefs: list[str] = []
    funcs: list[Func] = []
    doc = ""
    for line in text.split("\n"):
        comment = re.match(r"^/\* (.*) \*/$", line)
        if comment:
            doc = comment.group(1)
        elif line.startswith("typedef "):
            typedefs.append(line)
        elif line.startswith(("int32_t ", "const char ")) and line.endswith(");"):
            match = re.match(r"^(.*?)\*?(rm_gum_\w+)\((.*)\);$", line)
            if match:
                raw = [] if match.group(3) == "void" else match.group(3).split(", ")
                params = [split_param(p) for p in raw]
                funcs.append(Func(match.group(2), params, doc, match.group(1).strip()))
            doc = ""
    return typedefs, funcs


def skipped() -> dict[str, str]:
    """Return the functions of the skip list with their reasons."""
    found: dict[str, str] = {}
    if SKIP.is_file():
        for line in SKIP.read_text(encoding="utf-8").split("\n"):
            if line and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                found[name] = reason
    return found


def php_name(fn: Func) -> str:
    """Return the PHP method name of a C function."""
    base = fn.name.removeprefix("rm_gum_")
    if base.endswith("_f32"):
        return camel(base.removesuffix("_f32")) + "F32"
    return camel(base)


def base_name(fn: Func) -> str:
    """Return the C name without the prefix and without the single precision suffix."""
    return fn.name.removeprefix("rm_gum_").removesuffix("_f32")


def elem_type(ctype: str) -> str:
    """Return the element type of a pointer type."""
    return ctype.replace("const ", "").replace("*", "").strip()


def array_arg(ctype: str, name: str, var: str) -> Arg:
    """Return the Arg of a slice parameter with its length."""
    elem = elem_type(ctype)
    arg = Arg(call=[f"${var}_c", f"count(${var})"])
    arg.pre = [f"${var}_c = Native::buffer($ffi, '{elem}', ${var});"]
    if ctype.startswith("const"):
        arg.decl = f"array ${var}"
    else:
        arg.decl = f"array &${var}"
        arg.post = [f"Native::copyBack(${var}_c, ${var});"]
    return arg


def one_arg(fn: Func, params: list[tuple[str, str]], i: int) -> tuple[Arg, int]:
    """Return the Arg for the parameter at index i and how many parameters it used."""
    ctype, name = params[i]
    var = camel(name)
    nxt = params[i + 1] if i + 1 < len(params) else ("", "")
    if ctype in CALLBACKS:
        kind = CALLBACKS[ctype]
        hint = "callable" if kind != "random" else "callable"
        return Arg(f"{hint} ${var}", [], [f"Native::{kind}(${var})", "null"], []), 2
    if ctype.endswith("*") and nxt[1] == f"{name}_len":
        if "rm_gum_distribution" in ctype:
            elem = elem_type(ctype)
            pre = [f"${var}_c = Native::distributions($ffi, '{elem}', ${var});"]
            return Arg(f"array ${var}", pre, [f"${var}_c", f"count(${var})"], []), 2
        return array_arg(ctype, name, var), 2
    if "rm_gum_distribution" in ctype:
        elem = elem_type(ctype)
        pre = [f"${var}_c = Native::distributions($ffi, '{elem}', [${var}]);"]
        return Arg(f"Distribution ${var}", pre, [f"${var}_c"], []), 1
    if ctype in SCALARS and name in NULLABLE_NAMES and base_name(fn) in NULLABLE_FUNCS:
        return Arg(f"?float ${var}", [], [f"Native::absent(${var})"], []), 1
    if ctype in SCALARS:
        return Arg(f"float ${var}", [], [f"${var}"], []), 1
    return Arg(f"int ${var}", [], [f"${var}"], []), 1


def split_outputs(params: list[tuple[str, str]]) -> tuple[list[tuple[str, str]], list[tuple[str, str]]]:
    """Return the input parameters and the output parameters (`out*`, not `detail`)."""
    body = [p for p in params if p[1] != "detail"]
    outs = [p for p in body if p[1].startswith("out")]
    return [p for p in body if not p[1].startswith("out")], outs


def result_of(fn: Func, outs: list[tuple[str, str]]) -> tuple[str, str, str]:
    """Return the PHP type, the allocation and the return expression of the outputs."""
    base = base_name(fn)
    if base == "conformity_decision":
        elem = "double" if fn.name.endswith("_f32") is False else "float"
        alloc = f"$out = $ffi->new('int32_t[1]'); $prob = $ffi->new('{elem}[1]');"
        return "array", alloc, "['decision' => $out[0], 'probability' => $prob[0]]"
    ctype, _ = outs[0]
    elem = elem_type(ctype)
    if elem in RESULT_CLASSES:
        cls = RESULT_CLASSES[elem]
        return cls, f"$out = $ffi->new('{elem}[1]');", f"{cls}::fromC($out[0])"
    alloc = f"$out = $ffi->new('{elem}[{MULTI.get(base, 1)}]');"
    if elem in SCALARS and MULTI.get(base, 1) > 1:
        return "array", alloc, f"Native::list($out, {MULTI[base]})"
    return SCALARS.get(elem, "int"), alloc, "$out[0]"


def method(fn: Func) -> str:
    """Return the PHP source of the static method of one C function."""
    inputs, outs = split_outputs(fn.params)
    args: list[Arg] = []
    i = 0
    while i < len(inputs):
        arg, used = one_arg(fn, inputs, i)
        args.append(arg)
        i += used
    rtype, alloc, expr = result_of(fn, outs)
    call = [c for a in args for c in a.call]
    if base_name(fn) == "conformity_decision":
        call += ["$out", "$prob"]
    else:
        call.append("$out")
    call.append("$detail")
    lines = [f"    /** Call {fn.name}. {fn.doc} */"]
    decl = ", ".join(a.decl for a in args)
    lines.append(f"    public static function {php_name(fn)}({decl}): {rtype}")
    lines.append("    {")
    lines.append("        $ffi = Native::ffi();")
    lines.extend(f"        {p}" for a in args for p in a.pre)
    lines.append(f"        {alloc}")
    lines.append("        $detail = $ffi->new('rm_gum_error_detail[1]');")
    lines.append(f"        $status = $ffi->{fn.name}({', '.join(call)});")
    lines.extend(f"        {p}" for a in args for p in a.post)
    lines.append("        Native::check($status, $detail);")
    lines.append(f"        return {expr};")
    lines.append("    }")
    return "\n".join(lines)


def declarations(typedefs: list[str], funcs: list[Func]) -> str:
    """Return the text of declarations.h."""
    lines = ["/* DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_gum.h. */"]
    lines.extend(typedefs)
    for fn in funcs:
        params = ", ".join(f"{t} {n}".replace("* ", "*") for t, n in fn.params) or "void"
        ret = fn.ret if fn.ret != "const char" else "const char *"
        lines.append(f"{ret} {fn.name}({params});".replace("  ", " "))
    return "\n".join(lines) + "\n"


def special_methods() -> str:
    """Return the methods of the three functions that have no result slot."""
    return "\n".join(
        [
            "    /** Return the version text of the C library. */",
            "    public static function version(): string",
            "    {",
            "        return Native::ffi()->rm_gum_version();",
            "    }",
            "",
            "    /** Return the error kind (0 to 6) of a status code. */",
            "    public static function errorKind(int $code): int",
            "    {",
            "        return Native::ffi()->rm_gum_error_kind($code);",
            "    }",
            "",
            "    /** Return the name of the error kind of a status code. */",
            "    public static function errorKindName(int $code): string",
            "    {",
            "        return Native::ffi()->rm_gum_error_kind_name($code);",
            "    }",
        ]
    )


def wrapped(funcs: list[Func]) -> list[Func]:
    """Return the functions that get a generated method."""
    left = skipped()
    plain = {"rm_gum_version", "rm_gum_error_kind", "rm_gum_error_kind_name"}
    return [f for f in funcs if f.name not in plain and f.name not in left]


def gum_source(funcs: list[Func]) -> str:
    """Return the text of Gum.php."""
    head = [
        "<?php",
        "// DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_gum.h.",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\Gum;",
        "",
        "/** One static method for each function of the C library. */",
        "final class Gum",
        "{",
        special_methods(),
    ]
    body = [f"\n{method(f)}" for f in wrapped(funcs)]
    return "\n".join(head) + "\n" + "\n".join(body) + "\n}\n"


def md_sections() -> dict[str, dict[str, str]]:
    """Return the parts of each ### section of functions.md by normalised name."""
    found: dict[str, dict[str, str]] = {}
    current: dict[str, str] | None = None
    keys = ("**In plain words:**", "**Result:**", "**It fails when:**")
    for line in FUNCS_MD.read_text(encoding="utf-8").split("\n"):
        if line.startswith("### "):
            name = norm(line[4:])
            current = found.setdefault(ALIASES.get(name, name) and norm(ALIASES.get(line[4:], line[4:])), {})
            continue
        if line.startswith("#"):
            current = None
        elif current is not None:
            for key in keys:
                if line.startswith(key) and key not in current:
                    current[key] = line
            if line.startswith("**Inputs:**"):
                current["inputs"] = ""
            elif "inputs" in current and line.startswith("- "):
                current["inputs"] += line + "\n"
            elif line.startswith("**") and "inputs" in current:
                current["done"] = "1"
    return found


def signature(fn: Func) -> str:
    """Return the PHP signature line of a function."""
    inputs, outs = split_outputs(fn.params)
    args = []
    i = 0
    while i < len(inputs):
        arg, used = one_arg(fn, inputs, i)
        args.append(arg.decl)
        i += used
    rtype = result_of(fn, outs)[0]
    return f"public static function {php_name(fn)}({', '.join(args)}): {rtype}"


def generic_inputs(fn: Func) -> str:
    """Return Inputs lines for a function that functions.md does not describe."""
    inputs, _ = split_outputs(fn.params)
    lines = []
    for ctype, name in inputs:
        if name.endswith("_ctx") or name.endswith("_len"):
            continue
        what = "a list of numbers" if ctype.endswith("*") else "a number"
        lines.append(f"- `{camel(name)}`: {what}, in the unit of your quantity.")
    return "\n".join(lines) + "\n"


def section(fn: Func, parts: dict[str, str]) -> list[str]:
    """Return the page lines of one function."""
    plain = parts.get("**In plain words:**") or f"**In plain words:** {fn.doc}"
    inputs = parts.get("inputs") or generic_inputs(fn)
    result = parts.get("**Result:**") or "**Result:** A number, in the unit of your quantity."
    fails = parts.get("**It fails when:**", "**It fails when:** an input is not valid.")
    fails = fails.replace("**It fails when:**", "**Errors:**")
    out = [f"### `{php_name(fn)}`", "", plain, "", "```php", signature(fn) + ";", "```", ""]
    out += ["**Inputs:**", inputs.rstrip("\n"), ""]
    out += [f"The method `{php_name(fn)}F32` has the same inputs and works in `float`.", ""]
    out += [result, "", f"{fails} The method throws a `GumException`.", ""]
    return out


def table_row(fn: Func, parts: dict[str, str]) -> str:
    """Return one table line of a function."""
    inputs = parts.get("inputs") or generic_inputs(fn)
    cells = []
    for line in inputs.strip().split("\n"):
        name, _, text = line[2:].partition(": ")
        cells.append(f"{name} ({text.split('. ')[0].rstrip('.')})")
    result = parts.get("**Result:**", "**Result:** A number.").replace("**Result:** ", "")
    return f"| `{php_name(fn)}` | {'; '.join(cells)} | {result.split('. ')[0].rstrip('.')} |"


def page_block(funcs: list[Func]) -> str:
    """Return the generated text between the markers of the page."""
    sections = md_sections()
    double = [f for f in wrapped(funcs) if not f.name.endswith("_f32")]
    known = {norm(base_name(f)) for f in double}
    lines = ["## Functions", ""]
    lines += ["Each function is a static method of `RiceMath\\Gum\\Gum`. The method with the"]
    lines += ["suffix `F32` is the same function in `float`. An uncertain value is a number with its"]
    lines += ["standard uncertainty: you give both as two inputs.", ""]
    lines += ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    lines += [table_row(f, sections.get(norm(base_name(f)), {})) for f in double]
    lines += [""]
    for fn in double:
        lines += section(fn, sections.get(norm(base_name(fn)), {}))
    gone = [h for h in sections if h not in known and ALIASES.get(h) is None]
    left = sorted({base_name(f) for f in funcs if f.name not in {w.name for w in wrapped(funcs)}})
    names = [*left, *[h for h in gone if h not in known]]
    if names:
        lines += ["Not in this language: " + ", ".join(dict.fromkeys(names)), ""]
    return "\n".join(lines)


def page_text(funcs: list[Func]) -> str:
    """Return the page with the generated block in place."""
    text = PAGE.read_text(encoding="utf-8")
    head, _, rest = text.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n{page_block(funcs)}\n{END}{tail}"


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check compare them."""
    typedefs, funcs = parse(HEADER.read_text(encoding="utf-8"))
    files = {
        DECL: declarations(typedefs, funcs),
        GUM: gum_source(funcs),
        PAGE: page_text(funcs),
    }
    status = 0
    for path, text in files.items():
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"gen_php: {path} is out of date; run python3 tools/gen_php.py")
                status = 1
        else:
            path.write_text(text, encoding="utf-8")
    print(f"gen_php: {len(funcs)} function(s) in the header")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
