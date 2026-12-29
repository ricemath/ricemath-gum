"""Writes the function part of vb/README.md from the sections of csharp/README.md.

Run: python3 -I vb/gen_page.py          (rewrites vb/README.md)
     python3 -I vb/gen_page.py --check  (fails when vb/README.md is not what this script writes)
Visual Basic calls the same assembly, so the names and the "In plain words" lines \
are those of the C# page.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-gum/blob/main/"
PLAIN = "**In plain words:**"
START = "<!-- functions: start -->"
END = "<!-- functions: end -->"


def sections(text: str) -> list[tuple[str, str]]:
    """Return (name, In plain words line) for each ### section of a page."""
    found = []
    name = None
    for line in text.split("\n"):
        m = re.match(r"### `(\w+)`", line)
        if m:
            name = m.group(1)
        elif line.startswith("#"):
            name = None
        elif name and line.startswith(PLAIN):
            found.append((name, line))
            name = None
    return found


def build(csharp_text: str) -> str:
    """Return the table and the sections of the functions."""
    funcs = sections(csharp_text)
    out = [START, "", "| Function | What it does |", "|---|---|"]
    for name, line in funcs:
        out.append(
            f"| [`{name}`](#{name.lower()}) | "
            f"{line[len(PLAIN):].strip().split('. ')[0].rstrip('.')}. |"
        )
    out.append("")
    for name, line in funcs:
        out += [
            f"### `{name}`",
            "",
            line,
            "",
            (
                f"Call: `Gum.{name}(...)`. The inputs, the unit and the result "
                "are those of the same function on the page "
                f"[C# and .NET]({BASE}csharp/README.md)."
            ),
            "",
        ]
    out.append(END)
    return "\n".join(out)


def main() -> int:
    """Write or check the page."""
    page = ROOT / "vb/README.md"
    text = page.read_text(encoding="utf-8")
    block = build((ROOT / "csharp/README.md").read_text(encoding="utf-8"))
    head, rest = text.split(START, 1)
    tail = rest.split(END, 1)[1]
    new = head + block + tail
    if "--check" in sys.argv:
        if new != text:
            print("vb/README.md differs from the output of vb/gen_page.py")
            return 1
        return 0
    page.write_text(new, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
