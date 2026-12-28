"""Check that no code block of a user page calls a withdrawn function (standard library only).

A name of docs/withdrawn.txt may appear in a code block only when the same part of the page (the
text from one heading to the next) says "withdrawn". The name is checked in each spelling: snake
case (score_class), camel case (scoreClass) and Pascal case (ScoreClass), with an optional gum_
prefix (gum_score_class). Run: check_withdrawn_pages.py [--self-test].
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGES = [
    "README.md",
    "csharp/README.md",
    "fortran/README.md",
    "java/README.md",
    "r/README.md",
]
HEADING = re.compile(r"^#+\s")
FENCE = re.compile(r"^\s*(```|~~~)")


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
                faults.append(f"{page}: code block under '{heading}' calls '{m.group(0).rstrip('( ')}' "
                              "without saying it is withdrawn")
    return faults


def withdrawn_names(root: pathlib.Path) -> list[str]:
    """Return the names listed in docs/withdrawn.txt (the first column of each line)."""
    lines = (root / "docs" / "withdrawn.txt").read_text(encoding="utf-8").splitlines()
    return [ln.split("\t")[0] for ln in lines if ln.strip()]


def check(root: pathlib.Path) -> list[str]:
    """Check each user page named in PAGES."""
    names = withdrawn_names(root)
    faults = []
    for page in PAGES:
        faults += check_page(page, (root / page).read_text(encoding="utf-8"), names)
    return faults


BAD = """# Example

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

GOOD = """# Example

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
    """Run the check on one bad page and one good page."""
    names = ["score_class", "scoreClass"]
    if check_page("bad.md", BAD, names) == []:
        print("check_withdrawn_pages self-test: bad page accepted")
        return 1
    if check_page("good.md", GOOD, names):
        print("check_withdrawn_pages self-test: good page refused")
        return 1
    print("check_withdrawn_pages self-test: ok")
    return 0


def main() -> int:
    """Run the check; return the exit code."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = check(ROOT)
    for e in errors:
        print(f"check_withdrawn_pages: {e}")
    if not errors:
        print("check_withdrawn_pages: no code block of a user page calls a withdrawn function")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
