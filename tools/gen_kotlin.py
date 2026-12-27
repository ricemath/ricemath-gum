#!/usr/bin/env python3
"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

The input is java/src/main/java/com/ricemath/gum/Gum.java and docs/pages/functions.md.
Run without an argument to write the files. Run with --check to find a difference.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

JAVA = Path("java/src/main/java/com/ricemath/gum/Gum.java")
FUNCTIONS = Path("docs/pages/functions.md")
OUT = Path("kotlin/src/main/kotlin/com/ricemath/gum/kotlin")
README = Path("kotlin/README.md")
BEGIN = "<!-- kotlin-functions:begin -->"
END = "<!-- kotlin-functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PRIMITIVE = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "long": "Long",
    "boolean": "Boolean",
    "String": "String",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "Double": "Double?",
    "Float": "Float?",
}
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "object", "when", "typealias"}
SIGNATURE = re.compile(
    r"((?:/\*\*(?:(?!\*/).)*?\*/\s*)?)public static (\S+) (\w+)\(([^)]*)\) \{", re.DOTALL
)
PLAIN = "**In plain words:**"


class Method:
    """Hold one public static method of the Java class Gum."""

    def __init__(self, doc: str, ret: str, name: str, params: list[tuple[str, str]]) -> None:
        """Store the parts of the method."""
        self.doc = doc
        self.ret = ret
        self.name = name
        self.params = params


def kotlin_type(java_type: str, nested: set[str]) -> str:
    """Return the Kotlin type of a Java type."""
    if java_type in PRIMITIVE:
        return PRIMITIVE[java_type]
    if java_type.endswith("[]"):
        return "Array<" + kotlin_type(java_type[:-2], nested) + ">"
    return "JavaGum." + java_type if java_type in nested else java_type


def parse_methods(text: str) -> list[Method]:
    """Return the public static methods of Gum.java in file order."""
    found = []
    for doc, ret, name, raw in SIGNATURE.findall(text):
        params = []
        for part in filter(None, (p.strip() for p in raw.split(","))):
            kind, ident = part.replace("final ", "").rsplit(" ", 1)
            params.append((ident, kind))
        found.append(Method(doc, ret, name, params))
    return found


def kdoc(method: Method) -> str:
    """Return the KDoc comment of a method, from its Javadoc."""
    lines = []
    for raw in method.doc.replace("/**", "").replace("*/", "").split("\n"):
        line = raw.strip().lstrip("*").strip()
        line = re.sub(r"\{@code ([^}]*)\}", r"`\1`", line)
        if line:
            lines.append(line)
    if not lines or lines[0].startswith("@"):
        lines.insert(0, "Calls " + method.name + " of the Java package.")
    return "    /**\n" + "".join(f"     * {line}\n" for line in lines) + "     */\n"


def render_method(method: Method, nested: set[str]) -> str:
    """Return the Kotlin source of one wrapper function."""
    params = []
    for ident, kind in method.params:
        shown = f"`{ident}`" if ident in KEYWORDS else ident
        default = " = null" if kind in ("Double", "Float") else ""
        params.append(f"{shown}: {kotlin_type(kind, nested)}{default}")
    args = ", ".join(f"`{i}`" if i in KEYWORDS else i for i, _ in method.params)
    ret = kotlin_type(method.ret, nested)
    head = f"    fun {method.name}({', '.join(params)}): {ret} ="
    call = f"JavaGum.{method.name}({args})"
    if len(head) + len(call) + 1 <= 100:
        body = f"{head} {call}\n"
    else:
        body = f"{head}\n        {call}\n"
    if len(params) > 3:
        body = body.replace("(" + ", ".join(params) + ")", "(\n        " + ",\n        ".join(params) + ",\n    )")
    return kdoc(method) + body


def render_gum(methods: list[Method], nested: set[str]) -> str:
    """Return the source of Gum.kt."""
    out = [
        HEADER,
        "package com.ricemath.gum.kotlin\n\n",
        "import com.ricemath.gum.Gum as JavaGum\n\n",
        "/** The functions of the library. Each one calls the Java package. */\n",
        "object Gum {\n",
    ]
    out.append("\n".join(render_method(m, nested) for m in methods))
    out.append("}\n")
    return "".join(out)


def render_types(text: str) -> str:
    """Return the source of Types.kt: names of the Java types, with KDoc."""
    names = ["Distribution", "DistributionF32", "ErrorKind", "GumException", "McResult"]
    names += ["McResultF32", "McSummaryValues", "McSummaryValuesF32", "Model", "ModelF32"]
    names += ["RandomSource", "TaylorModel", "TaylorModelF32"]
    out = [HEADER, "package com.ricemath.gum.kotlin\n\n"]
    for name in names:
        out.append(f"/** The Java type `{name}`, with the same fields and methods. */\n")
        out.append(f"typealias {name} = com.ricemath.gum.{name}\n\n")
    for name in re.findall(r"public (?:enum|record) (\w+)", text):
        out.append(f"/** The Java type `{name}` of the class Gum. */\n")
        out.append(f"typealias {name} = com.ricemath.gum.Gum.{name}\n\n")
    return "".join(out)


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
    cut = re.split(r"(?<=[.])\s", text.strip(), maxsplit=1)[0]
    return cut.replace("|", "/")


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


def table_rows(by_name: dict[str, list[Method]], docs: dict[str, list[str]]) -> list[str]:
    """Return one table line for each function name."""
    rows = []
    for name, methods in by_name.items():
        lines = docs.get(norm(name), [])
        inputs = [first_sentence(b[2:]) for b in part_of(lines, "**Inputs:**")]
        if not inputs:
            inputs = [f"`{i}`" for i, _ in methods[0].params]
        result = part_of(lines, "**Result:**")
        text = first_sentence(result[0]) if result else "The value that the Java method returns."
        rows.append(f"| `{name}` | {'; '.join(inputs) or 'none'} | {text} |")
    return rows


def signatures(methods: list[Method], nested: set[str]) -> str:
    """Return the Kotlin signature lines of the forms of one function."""
    lines = []
    for m in methods:
        params = ", ".join(f"{i}: {kotlin_type(k, nested)}" for i, k in m.params)
        lines.append(f"Gum.{m.name}({params}): {kotlin_type(m.ret, nested)}")
    return "\n".join(lines)


def function_sections(by_name: dict[str, list[Method]], docs: dict[str, list[str]]) -> list[str]:
    """Return the page sections: one for each function of functions.md."""
    nested = {"Rule", "Kind", "ScoreClass", "ConformityDecision", "ConformityDecisionF32"}
    out: list[str] = []
    missing = []
    wanted = {norm(n): n for n in by_name}
    for key, lines in docs.items():
        name = wanted.get(key) or wanted.get(key.removeprefix("conformity"))
        if name is None:
            missing.append(lines[0])
            continue
        plain = next((x for x in lines if x.startswith(PLAIN)), PLAIN)
        out += [f"### {lines[0]}", "", plain, "", "```kotlin", signatures(by_name[name], nested)]
        out += ["```", ""]
        inputs = part_of(lines, "**Inputs:**")
        if inputs:
            out += ["**Inputs:**", *inputs, ""]
        result = part_of(lines, "**Result:**")
        if result:
            out += ["**Result:** " + " ".join(result), ""]
    if missing:
        out += ["Not in this language: " + ", ".join(missing) + ".", ""]
    return out


def render_table(methods: list[Method], functions_text: str) -> str:
    """Return the text between the two marker comments of the page."""
    by_name: dict[str, list[Method]] = {}
    for m in methods:
        by_name.setdefault(m.name, []).append(m)
    docs = sections(functions_text)
    head = ["| Function | Inputs, with units | Result, with unit |", "| --- | --- | --- |"]
    body = table_rows(by_name, docs)
    note = ["", "Each function has a `Double` form and a `Float` form.", ""]
    return "\n".join([BEGIN, *head, *body, *note, *function_sections(by_name, docs), END])


def update_readme(text: str, table: str) -> str:
    """Return the page text with the generated block replaced."""
    start = text.find(BEGIN)
    stop = text.find(END)
    if start < 0 or stop < start:
        message = "kotlin/README.md has no pair of generator marker comments"
        raise SystemExit(message)
    return text[:start] + table + text[stop + len(END) :]


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check compare them."""
    java_text = JAVA.read_text(encoding="utf-8")
    methods = parse_methods(java_text)
    nested = {"Rule", "Kind", "ScoreClass", "ConformityDecision", "ConformityDecisionF32"}
    table = render_table(methods, FUNCTIONS.read_text(encoding="utf-8"))
    readme = README.read_text(encoding="utf-8")
    wanted = {
        OUT / "Gum.kt": render_gum(methods, nested),
        OUT / "Types.kt": render_types(java_text),
        README: update_readme(readme, table),
    }
    bad = 0
    for path, text in wanted.items():
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"gen_kotlin: {path} differs from the generator output", file=sys.stderr)
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
