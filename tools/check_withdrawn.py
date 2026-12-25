#!/usr/bin/env python3
"""Check docs/withdrawn.txt against src/ (standard library only).

Each name in docs/withdrawn.txt must exist as a pub fn in src/, its rustdoc must start with
"Withdrawn:" and link to docs/WITHDRAWN.md, and its body must return the withdrawn error and
nothing else. Use --self-test to run the checker on small texts.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REASON = "withdrawn: no clear free source, see docs/WITHDRAWN.md"
CLOSED = "Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md."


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


GOOD = f"""/// Withdrawn: no source, see `docs/WITHDRAWN.md`.
pub fn f<T: Float>(_a: T) -> Result<T, Error> {{
    // {CLOSED}
    Err(Error::NoValue {{
        reason: "{REASON}",
    }})
}}
"""


def self_test() -> int:
    """Run the checker on a good text and on bad texts."""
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
    print("check_withdrawn self-test: ok")
    return 0


def main() -> int:
    """Run the check; return the exit code."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = check(ROOT)
    for e in errors:
        print(f"check_withdrawn: {e}")
    if not errors:
        print("check_withdrawn: all withdrawn functions are closed")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
