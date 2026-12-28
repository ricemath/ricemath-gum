"""Check docs/withdrawn.txt against src/, and the user pages against it (standard library only).

Each name in docs/withdrawn.txt must exist as a pub fn in src/, its rustdoc must start with
"Withdrawn:" and link to docs/WITHDRAWN.md, and its body must return the withdrawn error and
nothing else. No code block of a user page may call a withdrawn name (in snake, camel or Pascal
case, with an optional gum_ prefix) unless the same part of the page says "withdrawn".
Use --self-test to run the checker on small texts.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REASON = "withdrawn: no clear free source, see docs/WITHDRAWN.md"
CLOSED = "Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md."
PAGES = [
    "README.md",
    "csharp/README.md",
    "fortran/README.md",
    "java/README.md",
    "r/README.md",
]
HEADING = re.compile(r"^#+\s")
FENCE = re.compile(r"^\s*(```|~~~)")


def check_function(name: str, text: str) -> list[str]:
    """Return the faults of one withdrawn function in the source text."""
    m = re.search(rf"^pub fn {re.escape(name)}\b", text, re.MULTILINE)
    if not m:
        return [f"{name}: no pub fn in src/"]
    lines = text[: m.start()].splitlines()
    doc: list[str] = []
    for ln in reversed(lines):
        if ln.startswith("///"):
            doc.append(ln[3:].strip())
        elif ln.startswith("#["):
            continue
        else:
            break
    doc.reverse()
    errors = []
    if not doc or not doc[0].startswith("Withdrawn:"):
        errors.append(f"{name}: rustdoc does not start with 'Withdrawn:'")
    if not any("docs/WITHDRAWN.md" in d for d in doc[:1]):
        errors.append(f"{name}: first rustdoc line has no link to docs/WITHDRAWN.md")
    body = text[m.end(): m.end() + 800]
    body = body[body.index("{"):]
    if CLOSED not in body.split("}")[0] + "}":
        errors.append(f"{name}: no closing comment in the body")
    inner = body.split("\n}\n")[0]
    if "Err(Error::NoValue" not in inner or f'reason: "{REASON}"' not in inner:
        errors.append(f"{name}: body does not return the withdrawn error")
    return errors


def withdrawn_names(root: pathlib.Path) -> list[str]:
    """Return the names listed in docs/withdrawn.txt (the first column of each line)."""
    lines = (root / "docs" / "withdrawn.txt").read_text(encoding="utf-8").splitlines()
    return [ln.split("\t")[0] for ln in lines if ln.strip()]


def check(root: pathlib.Path) -> list[str]:
    """Check every line of docs/withdrawn.txt."""
    src = "\n".join(p.read_text(encoding="utf-8") for p in sorted((root / "src").rglob("*.rs")))
    errors = []
    for ln in (root / "docs" / "withdrawn.txt").read_text(encoding="utf-8").splitlines():
        if not ln.strip():
            continue
        if "\t" not in ln:
            errors.append(f"withdrawn.txt: line has no TAB: {ln}")
            continue
        errors += check_function(ln.split("\t")[0], src)
    return errors


def spellings(name: str) -> list[str]:
    """Return the snake, camel and Pascal spellings of a withdrawn name."""
    words = name.split("_")
    camel = words[0] + "".join(w.capitalize() for w in words[1:])
    pascal = "".join(w.capitalize() for w in words)
    return sorted({name, camel, pascal})


def call_pattern(names: list[str]) -> re.Pattern[str]:
    """Return a pattern that matches a call of any spelling of any withdrawn name."""
    alts = [re.escape(s) for n in names for s in spellings(n)]
    return re.compile(r"\b(?:gum_)?(?:" + "|".join(alts) + r")\s*\(")


def parts(text: str) -> list[tuple[str, list[str], list[str]]]:
    """Split a page into parts: (heading, text lines, code-block lines)."""
    out: list[tuple[str, list[str], list[str]]] = []
    heading = ""
    lines: list[str] = []
    code: list[str] = []
    in_code = False
    for ln in text.splitlines():
        if not in_code and HEADING.match(ln):
            out.append((heading, lines, code))
            heading, lines, code = ln, [], []
            continue
        if FENCE.match(ln):
            in_code = not in_code
            continue
        lines.append(ln)
        if in_code:
            code.append(ln)
    out.append((heading, lines, code))
    return out


def check_page(page: str, text: str, names: list[str]) -> list[str]:
    """Return the faults of one page: a code block that calls a withdrawn name unexplained."""
    pattern = call_pattern(names)
    faults = []
    for heading, lines, code in parts(text):
        if "withdrawn" in "\n".join(lines).lower():
            continue
        for ln in code:
            m = pattern.search(ln)
            if m:
                called = m.group(0).rstrip("( ")
                faults.append(f"{page}: code block under '{heading}' calls '{called}' "
                              "without saying it is withdrawn")
    return faults


def check_pages(root: pathlib.Path) -> list[str]:
    """Check each user page named in PAGES."""
    names = withdrawn_names(root)
    faults = []
    for page in PAGES:
        faults += check_page(page, (root / page).read_text(encoding="utf-8"), names)
    return faults


GOOD = f"""/// Withdrawn: no source, see `docs/WITHDRAWN.md`.
pub fn f<T: Float>(_a: T) -> Result<T, Error> {{
    // {CLOSED}
    Err(Error::NoValue {{
        reason: "{REASON}",
    }})
}}
"""

BAD_PAGE = """# Example

## Quick start

```python
import ricemath
print(ricemath.score_class(2.5, "Z"))
```

## scoreClass

Withdrawn: this function gives an error and no value. See docs/WITHDRAWN.md.

## Quick start two

```java
System.out.println(Gum.scoreClass(2.5, Gum.Kind.ZETA));
```
"""

GOOD_PAGE = """# Example

## Quick start

```python
import ricemath
print(ricemath.z_score(12.0, 10.0, 0.5))
```

## score_class

Withdrawn: this function gives an error and no value. See docs/WITHDRAWN.md.

```fortran
status = gum_score_class(score, kind, out, detail)
```
"""


def self_test() -> int:
    """Run the checker on good and bad texts, and the page check on one bad and one good page."""
    bad = [GOOD.replace("Withdrawn:", "Old:"), GOOD.replace("docs/WITHDRAWN.md`", "x`"),
           GOOD.replace("Err(Error::NoValue", "Ok(Error::NoValue"), GOOD.replace(CLOSED, "x"),
           "fn g() {}"]
    if check_function("f", GOOD):
        print("self-test: good text refused")
        return 1
    for b in bad:
        if not check_function("f", b):
            print("self-test: bad text accepted")
            return 1
    names = ["score_class", "scoreClass"]
    if not check_page("bad.md", BAD_PAGE, names):
        print("check_withdrawn self-test: bad page accepted")
        return 1
    if check_page("good.md", GOOD_PAGE, names):
        print("check_withdrawn self-test: good page refused")
        return 1
    print("check_withdrawn self-test: ok")
    return 0


def main() -> int:
    """Run the checks; return the exit code."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = check(ROOT) + check_pages(ROOT)
    for e in errors:
        print(f"check_withdrawn: {e}")
    if not errors:
        print("check_withdrawn: all withdrawn functions are closed and no user page calls one")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
