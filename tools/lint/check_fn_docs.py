"""Gate check of the rustdoc sections (standard library only).

python3 -I tools/lint/check_fn_docs.py [ROOT]

Each `pub fn` of ROOT/src/**/*.rs (ROOT is the repository by default) needs the headings
`# Usage`, `# Examples` and `# See also` in the `///` block above it, and `# Errors` when
its return type names a Result. A heading inside a code fence does not count. `pub(crate)`
and other restricted functions are not public and are not checked.
"""

import pathlib
import re
import sys

REQUIRED = ("# Usage", "# Examples", "# See also")
PUB_FN = re.compile(r'(?:#\[[^\]]*\]\s*)*pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*'
                    r"fn\s+(\w+)")


def returns_result(lines: list[str]) -> bool:
    """Tell whether the signature that starts at lines[0] returns a Result."""
    text = " ".join(line.split("//", 1)[0] for line in lines).replace("->", "\x00")
    depth = 0
    start = None
    end = len(text)
    for i, ch in enumerate(text):
        if ch in "([<":
            depth += 1
        elif ch in ")]>":
            depth -= 1
        elif depth == 0 and ch == "\x00":
            start = i
        elif depth == 0 and ch in "{;":
            end = i
            break
    if start is None or start > end:
        return False
    return_type = re.split(r"\bwhere\b", text[start:end])[0]
    return re.search(r"\b\w*Result\b", return_type) is not None


def headings(docs: list[str]) -> set[str]:
    """Return the heading lines of a doc block, without those in code fences."""
    found = set()
    fenced = False
    for doc in docs:
        line = doc.strip()
        if line.startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced and line.startswith("#"):
            found.add(line)
    return found


def check_file(text: str) -> tuple[int, list[tuple[int, str, list[str]]]]:
    """Return the count of public functions and (line, name, missing) for each bad one."""
    lines = text.splitlines()
    count = 0
    bad = []
    docs: list[str] = []
    attribute_depth = 0
    for number, raw in enumerate(lines, start=1):
        line = raw.strip()
        if line.startswith("///") and not line.startswith("////"):
            docs.append(line[3:])
            continue
        match = PUB_FN.match(line)
        if match is None:
            if attribute_depth > 0 or line.startswith("#["):
                attribute_depth += line.count("[") - line.count("]")
            elif line and not line.startswith("//"):
                docs = []
            continue
        count += 1
        have = headings(docs)
        required: list[str] = list(REQUIRED)
        if returns_result(lines[number - 1:]):
            required.append("# Errors")
        missing = [h for h in required if h not in have]
        if missing:
            bad.append((number, match.group(1), missing))
        docs = []
        attribute_depth = 0
    return count, bad


def main(argv: list[str]) -> int:
    """Run the check; return the exit code."""
    root = pathlib.Path(argv[0]) if argv else pathlib.Path(__file__).resolve().parents[2]
    total = 0
    failed = 0
    for path in sorted((root / "src").glob("**/*.rs")):
        # Generated number forms inherit the documentation of their plain function.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        count, bad = check_file(path.read_text(encoding="utf-8"))
        total += count
        failed += len(bad)
        for number, name, missing in bad:
            print(f"{path.relative_to(root)}:{number}: pub fn {name} lacks {', '.join(missing)}",
                  file=sys.stderr)
    if total == 0:
        print(f"check_fn_docs: no public function found under {root / 'src'}", file=sys.stderr)
        return 1
    if failed:
        print(f"check_fn_docs: {failed} of {total} public functions lack sections",
              file=sys.stderr)
        return 1
    print(f"check_fn_docs: {total} public functions have their sections")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
