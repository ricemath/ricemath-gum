"""Check the user pages (standard library only). Run: check_pages.py [--self-test]."""

import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-gum/blob/main/"
_LANGS = [
    ("Rust", BASE + "README.md"),
    ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"),
    ("R", BASE + "r/README.md"),
    ("Perl", BASE + "docs/perl.md"),
    ("Java", BASE + "java/README.md"),
    ("Ada", BASE + "docs/ada.md"),
    ("Kotlin", BASE + "kotlin/README.md"),
    ("Fortran", BASE + "fortran/README.md"),
    ("COBOL", BASE + "cobol/README.md"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET", BASE + "csharp/README.md"),
    ("Excel", BASE + "docs/excel.md"),
    ("PHP", BASE + "php/README.md"),
    ("Swift", BASE + "swift/README.md"),
    ("Visual Basic", BASE + "vb/README.md"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
_HOME = "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes"
FOOTER = (
    "---\n"
    f"{_HOME} this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARKER = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
    "fortran/README.md", "csharp/README.md", "cobol/README.md",
    "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
]
# Pages that must have a section for every function of docs/pages/functions.md, or its name
# on the line "Not in this language".
STRICT_PAGES = [
    "r/README.md", "java/README.md", "csharp/README.md", "fortran/README.md", "cobol/README.md",
    "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
]
# A page with this line is checked for the Languages line, footer, release notes and banned
# words, but not for functions. Without the line, all checks of a language page apply.
IN_PREPARATION = "<!-- package: in preparation -->"
# A function that a language knows under another name: the header of functions.md -> the name here.
ALIASES = {"decision": "conformitydecision"}
NO_RELEASE_NOTES = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"


def norm(name: str) -> str:
    """Return the name without case and without any sign that is not a letter or digit."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def public_functions(lib_text: str, generated: set[str] | None = None) -> list[str]:
    """Return the function names of the `pub use` lists of src/lib.rs."""
    names: set[str] = set()
    for block in re.findall(r"pub use [^;]*;", lib_text, re.DOTALL):
        found = re.findall(r"\b[a-z][a-z0-9_]*\b(?!::)", block.split("{", 1)[-1])
        names.update(n for n in found if "_" in n or n == "sample")
    # Generated forms follow their plain function in the language pages.
    return sorted(names - (generated or set()))


def plain_words(text: str) -> dict[str, str | None]:
    """Map the normalised name of each ### header to its In plain words line."""
    found: dict[str, str | None] = {}
    current = None
    for line in text.split("\n"):
        if line.startswith("### "):
            current = norm(line[4:])
            found[current] = None
        elif line.startswith("#"):
            current = None
        elif current and line.startswith(PLAIN) and found[current] is None:
            found[current] = line
    return found


def check_functions_page(text: str, functions: list[str]) -> list[str]:
    """Return the faults of functions.md: a function with no header or no paragraph."""
    faults = []
    found = plain_words(text)
    for f in functions:
        line = found.get(norm(f), "")
        if norm(f) not in found:
            faults.append(f"function without ### header: {f}")
        elif not line or len(line) <= len(PLAIN) + 1:
            faults.append(f"function without In plain words paragraph: {f}")
    return faults


def function_headers(text: str) -> list[str]:
    """Return the names of the ### headers of functions.md, in order."""
    return [line[4:].strip() for line in text.split("\n") if line.startswith("### ")]


def not_in_language(text: str) -> set[str]:
    """Return the normalised names of the Not in this language lines."""
    names: set[str] = set()
    for line in text.split("\n"):
        if line.startswith("Not in this language:"):
            parts = re.split(r"[,\s]+", line.split(":", 1)[1])
            names.update(norm(p).removeprefix("new") for p in parts)
    return names


def check_coverage(name: str, text: str, functions: list[str], reference: dict) -> list[str]:
    """Return the faults of the function sections.

    A fault is a function with no section and not on the Not in this language line,
    or an In plain words line that differs from functions.md.
    """
    faults = []
    headers = {k.removeprefix("new"): v for k, v in plain_words(text).items()}
    left_out = not_in_language(text)
    lines = text.split("\n")
    for f in functions:
        key = norm(f)
        ref = reference.get(key)
        if key not in headers and ALIASES.get(key) in headers:
            key = ALIASES[key]
        if key not in headers:
            if key not in left_out and not name.endswith(NO_RELEASE_NOTES):
                faults.append(f"function missing (no header, no Not in this language line): {f}")
        elif norm(f) in left_out:
            faults.append(f"function has a section and is on the Not in this language line: {f}")
        elif ref and ref not in lines:
            faults.append(f"In plain words paragraph differs from functions.md: {f}")
    return faults


def check_user_page(
    name: str, text: str, functions: list[str], reference: dict, *, coverage: bool = True
) -> list[str]:
    """Return the faults of one page that has the user-page line."""
    faults = []
    if LANGUAGES_LINE not in text:
        faults.append("Languages line missing")
    if FOOTER not in text:
        faults.append("footer text missing")
    if not name.endswith(NO_RELEASE_NOTES) and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes missing")
    body = text.split("\n## Technical notes", 1)[0]
    faults.extend(f"banned text: {word}" for word in BANNED if word in body)
    if coverage:
        faults.extend(check_coverage(name, text, functions, reference))
    return faults


def run(root: Path) -> int:
    """Check functions.md and every user page under root; return the exit status."""
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    functions = public_functions((root / "src/lib.rs").read_text(encoding="utf-8"), generated)
    fpage = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    reference = plain_words(fpage)
    problems = [("docs/pages/functions.md", m) for m in check_functions_page(fpage, functions)]
    found = sorted(p.relative_to(root).as_posix() for p in (root / "docs").glob("*.md"))
    found += sorted(p.relative_to(root).as_posix() for p in (root / "docs/pages").glob("*.md"))
    for page in dict.fromkeys(PAGES + found):
        path = root / page
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8")
        if page in STRICT_PAGES:
            every = list(dict.fromkeys([*functions, *function_headers(fpage)]))
            if MARKER in text.split("\n"):
                prep = IN_PREPARATION in text.split("\n")
                found_faults = check_user_page(page, text, every, reference, coverage=not prep)
                problems.extend((page, m) for m in found_faults)
            else:
                problems.extend((page, m) for m in check_coverage(page, text, every, reference))
            continue
        if MARKER in text.split("\n"):
            problems.extend((page, m) for m in check_user_page(page, text, functions, reference))
    for page, message in problems:
        print(f"FAIL {page}: {message}")
    print(f"check_pages: {len(functions)} function(s), {len(problems)} fault(s)")
    return 1 if problems else 0


def self_test() -> int:
    """Run the cases: each fault is found and a good page passes."""
    fns = ["rafter_length", "slope"]
    pw = PLAIN + " Tells you how long to cut a rafter."
    ref = {"rafterlength": pw, "slope": PLAIN + " Tells you the slope."}
    parts = [LANGUAGES_LINE, "### RafterLength", pw, "### slope", ref["slope"]]
    ok = "\n".join([*parts, "## Release notes", "x", FOOTER])
    assert check_user_page("p.md", ok, fns, ref) == []
    good = "### rafter_length\n" + pw + "\n### slope\n" + ref["slope"]
    assert check_functions_page(good, fns) == []
    assert check_functions_page("### rafter_length\n" + pw, fns)
    assert check_functions_page("### rafter_length\n" + pw + "\n### slope\n", fns)
    missing = ok.replace("### slope\n" + ref["slope"] + "\n", "")
    cases = {
        "missing function": missing,
        "changed words": ok.replace("cut a rafter", "cut a beam"),
        "missing footer": ok.replace(FOOTER, ""),
        "missing languages": ok.replace(LANGUAGES_LINE, ""),
        "missing release notes": ok.replace("## Release notes", "## News"),
        "banned text": ok.replace("x\n", "See PLAN.md\n"),
    }
    for label, case in cases.items():
        assert check_user_page("p.md", case, fns, ref), label
    left = missing + "\nNot in this language: Slope\n"
    assert check_user_page("p.md", left, fns, ref) == []
    tech = ok.replace(FOOTER, FOOTER + "\n## Technical notes\nSee PLAN.md\n")
    assert "banned text: PLAN.md" not in check_user_page("p.md", tech, fns, ref)
    go = ok.replace("### RafterLength", "### NewRafterLength")
    assert check_user_page("p.md", go, fns, ref) == []
    # Coverage of a page that has no user-page line (the Java page) and the alias of decision.
    assert function_headers("## A\n### a_b\nx\n### decision\n") == ["a_b", "decision"]
    ref2 = {"ab": PLAIN + " Ab.", "decision": PLAIN + " Decides."}
    page = "### ab\n" + ref2["ab"] + "\n### conformity_decision\n" + ref2["decision"] + "\n"
    assert not check_coverage("j.md", page, ["a_b", "decision"], ref2)
    assert check_coverage("j.md", page.replace("### ab\n", "### cd\n"), ["a_b", "decision"], ref2)
    assert check_coverage("j.md", page.replace("Decides", "Chooses"), ["a_b", "decision"], ref2)
    assert check_coverage("j.md", page + "Not in this language: a_b\n", ["a_b", "decision"], ref2)
    gone = page.replace("### ab\n" + ref2["ab"] + "\n", "")
    assert check_coverage("j.md", gone, ["a_b", "decision"], ref2)
    listed = gone + "Not in this language: `a_b`.\n"
    assert not check_coverage("j.md", listed, ["a_b", "decision"], ref2)
    assert public_functions("pub use a::{x_y, Foo, sample};") == ["sample", "x_y"]
    # Only names declared by generated files are exempt; handwritten suffixes stay checked.
    exported = "pub use a::{plain, plain_ratio, hand_ratio, hand_f32};"
    assert public_functions(exported, {"plain_ratio"}) == ["hand_f32", "hand_ratio"]

    # A page that is in preparation needs no functions; without the line it is a fault.
    prep = f"{IN_PREPARATION}\n{LANGUAGES_LINE}\n## Release notes\nx\n{FOOTER}"
    assert not check_user_page("k.md", prep, fns, ref, coverage=False)
    assert check_user_page("k.md", prep.replace(IN_PREPARATION + "\n", ""), fns, ref)
    print("check_pages self-test: OK")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else run(Path()))
