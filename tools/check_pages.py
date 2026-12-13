#!/usr/bin/env python3
"""Check the user pages (standard library only). Run: check_pages.py [--self-test]."""
import glob
import re
import sys

BASE = "https://github.com/ricemath/ricemath-gum/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R (under construction)", UC + "r"),
    ("Perl", BASE + "docs/perl.md"), ("Java (under construction)", UC + "java"),
    ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"),
    ("Excel", BASE + "docs/excel.md"), ("PHP (under construction)", UC + "php"),
    ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join("[%s](%s)" % p for p in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NO_RELEASE_NOTES = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def public_functions(lib_text):
    """Function names of the `pub use` lists of src/lib.rs (lower-case snake names)."""
    names = []
    for block in re.findall(r"pub use [^;]*;", lib_text, re.S):
        names += [n for n in re.findall(r"\b[a-z][a-z0-9_]*\b(?!::)", block.split("{", 1)[-1])
                  if n not in ("pub", "use", "crate")]
    return sorted(set(n for n in names if "_" in n or n in ("sample",)))


def plain_words(text):
    """Map normalised header name to its 'In plain words' line (None when absent)."""
    found, current = {}, None
    for line in text.split("\n"):
        if line.startswith("### "):
            current = norm(line[4:])
            found[current] = None
        elif line.startswith("#"):
            current = None
        elif current and line.startswith(PLAIN) and found[current] is None:
            found[current] = line
    return found


def check_functions_page(text, functions):
    faults = []
    found = plain_words(text)
    for f in functions:
        if norm(f) not in found:
            faults.append("function without ### header: " + f)
        elif not found[norm(f)] or len(found[norm(f)]) <= len(PLAIN) + 1:
            faults.append("function without In plain words paragraph: " + f)
    return faults


def not_in_language(text):
    names = set()
    for line in text.split("\n"):
        if line.startswith("Not in this language:"):
            for n in re.split(r"[,\s]+", line.split(":", 1)[1]):
                n = norm(n)
                names.add(n[3:] if n.startswith("new") else n)
    return names


def check_user_page(name, text, functions, reference):
    faults = []
    if LANGUAGES_LINE not in text:
        faults.append("Languages line missing")
    if FOOTER not in text:
        faults.append("footer text missing")
    if not name.endswith(NO_RELEASE_NOTES) and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes missing")
    body = text.split("\n## Technical notes", 1)[0]
    for word in BANNED:
        if word in body:
            faults.append("banned text: " + word)
    headers = plain_words(text)
    headers = {(k[3:] if k.startswith("new") else k): v for k, v in headers.items()}
    left_out = not_in_language(text)
    for f in functions:
        key = norm(f)
        if key not in headers:
            if key not in left_out and not name.endswith(("functions.md", "under-construction.md")):
                faults.append("function missing (no header, no Not in this language line): " + f)
        elif reference.get(key) and reference[key] not in text.split("\n"):
            faults.append("In plain words paragraph differs from functions.md: " + f)
    return faults


def run(root):
    def read(p):
        with open(root + "/" + p, encoding="utf-8") as fh:
            return fh.read()
    functions = public_functions(read("src/lib.rs"))
    fpage = read("docs/pages/functions.md")
    reference = plain_words(fpage)
    problems = [("docs/pages/functions.md", m) for m in check_functions_page(fpage, functions)]
    paths = PAGES + sorted(p[len(root) + 1:] for p in glob.glob(root + "/docs/*.md")
                           + glob.glob(root + "/docs/pages/*.md"))
    for p in dict.fromkeys(paths):
        try:
            text = read(p)
        except OSError:
            continue
        if MARKER in text.split("\n"):
            problems += [(p, m) for m in check_user_page(p, text, functions, reference)]
    for p, m in problems:
        print("FAIL %s: %s" % (p, m))
    print("check_pages: %d function(s), %d fault(s)" % (len(functions), len(problems)))
    return 1 if problems else 0


def self_test():
    fns = ["rafter_length", "slope"]
    pw = PLAIN + " Tells you how long to cut a rafter."
    ref = {"rafterlength": pw, "slope": PLAIN + " Tells you the slope."}
    ok = "\n".join([LANGUAGES_LINE, "### RafterLength", pw, "### slope", ref["slope"],
                    "## Release notes", "x", FOOTER])
    assert check_user_page("p.md", ok, fns, ref) == []
    assert check_functions_page("### rafter_length\n" + pw + "\n### slope\n" + ref["slope"], fns) == []
    assert check_functions_page("### rafter_length\n" + pw, fns)
    assert check_functions_page("### rafter_length\n" + pw + "\n### slope\n", fns)
    cases = {
        "missing function": ok.replace("### slope\n" + ref["slope"] + "\n", ""),
        "changed words": ok.replace("cut a rafter", "cut a beam"),
        "missing footer": ok.replace(FOOTER, ""),
        "missing languages": ok.replace(LANGUAGES_LINE, ""),
        "missing release notes": ok.replace("## Release notes", "## News"),
        "banned text": ok + "\nSee PLAN.md\n" + FOOTER,
    }
    for label, text in cases.items():
        if label == "banned text":
            text = ok.replace("x\n", "See PLAN.md\n")
        assert check_user_page("p.md", text, fns, ref), label
    left = cases["missing function"] + "\nNot in this language: Slope\n"
    assert check_user_page("p.md", left, fns, ref) == []
    tech = ok.replace(FOOTER, FOOTER + "\n## Technical notes\nSee PLAN.md\n")
    assert "banned text: PLAN.md" not in check_user_page("p.md", tech, fns, ref)
    go = ok.replace("### RafterLength", "### NewRafterLength")
    assert check_user_page("p.md", go, fns, ref) == []
    assert public_functions("pub use a::{x_y, Foo, sample};") == ["sample", "x_y"]
    print("check_pages self-test: OK")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(run("."))
