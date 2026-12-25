"""Check that the text a user reads has no names from the work on the library.

Fails, with file and line, on:
  - "plan row" or "plan rows";
  - a task name: GUM- followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a task name (a word in capitals that starts with GUM-).

Scanned: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note),
and the doc comments (/// and //!) of src/. Code blocks in Markdown are skipped.
Not scanned: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/
(COBOL names such as RM-...-OK are real names there).

Usage: python3 -I tools/check_user_text.py [--self-test] [ROOT]
"""

import re
import sys
from collections.abc import Iterable
from pathlib import Path

# Work notes in docs/*.md that no page links to. Each has a reason; they are not user text.
EXEMPT = {
    "docs/git-msg.txt": "commit message draft, not a page",
    "docs/release-checklist-0.1.md": "maintainer checklist, no page links to it",
    "docs/ci-template.md": "CI template notes, no page links to it",
    "docs/validation-report.json": "generated report, not Markdown",
}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bGUM(?:-[A-Z0-9]+){3,}\b")
ROW_OR_TASK = re.compile(r"\b(?:Row|task) (?=GUM-)")
CITATION = re.compile(r"^\s*-?\s*(?:source|via|read|locator|note):")
DOC_COMMENT = re.compile(r"^\s*(?://[/!])")


def problems_in_line(text: str) -> list[str]:
    """Return the labels of the forbidden patterns found in one line of text."""
    checks = ((PLAN_ROW, "plan row"), (TASK_NAME, "task name"), (ROW_OR_TASK, "task or row name"))
    return [label for pattern, label in checks if pattern.search(text)]


def markdown_lines(lines: list[str]) -> list[tuple[int, str]]:
    """Return (number, text) pairs for lines outside fenced code blocks."""
    fenced = False
    kept: list[tuple[int, str]] = []
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            kept.append((number, line))
    return kept


def scan_file(path: Path, root: Path, lines_iter: Iterable[tuple[int, str]]) -> list[str]:
    """Return one report line per forbidden pattern found in the selected lines of a file."""
    rel = path.relative_to(root).as_posix()
    return [
        f"{rel}:{number}: {label}: {line.strip()}"
        for number, line in lines_iter
        for label in problems_in_line(line)
    ]


def _sorted_glob(base: Path, pattern: str) -> list[Path]:
    return sorted(base.glob(pattern)) if base.is_dir() else []


def targets(root: Path) -> list[tuple[Path, str]]:
    """Return (path, kind) pairs; kind is 'md', 'spec' or 'rs'."""
    md = [root / n for n in ("README.md", "CHANGELOG.md") if (root / n).is_file()]
    md += [p for p in _sorted_glob(root, "*/README.md") if p.parent.name != "cobol"]
    md += [
        p for p in _sorted_glob(root, "docs/*.md")
        if p.relative_to(root).as_posix() not in EXEMPT
    ]
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        md += _sorted_glob(root / folder, "**/*.md")
    out = [(p, "md") for p in md]
    out += [(p, "spec") for p in _sorted_glob(root / "spec", "*.yaml")]
    out += [(p, "rs") for p in _sorted_glob(root / "src", "**/*.rs")]
    return out


def check(root: Path) -> list[str]:
    """Return every problem report for the repository rooted at root."""
    problems: list[str] = []
    for path, kind in targets(root):
        lines = path.read_text(encoding="utf-8").splitlines()
        if kind == "md":
            selected = markdown_lines(lines)
        elif kind == "spec":
            selected = [(n, t) for n, t in enumerate(lines, 1) if CITATION.match(t)]
        else:
            selected = [(n, t) for n, t in enumerate(lines, 1) if DOC_COMMENT.match(t)]
        problems.extend(scan_file(path, root, selected))
    return problems


def self_test() -> int:
    """Run the built-in checks; return 0 when all pass, 1 otherwise."""
    failures: list[str] = []

    def expect(text: str, labels: list[str]) -> None:
        got = problems_in_line(text)
        if sorted(got) != sorted(labels):
            failures.append(f"{text!r}: expected {labels}, got {got}")

    expect("the value is in the plan row", ["plan row"])
    expect("see the plan rows", ["plan row"])
    expect("Row GUM-COMPARISON-SCORES-AND-CONSENSUS-RS; tests", ["task or row name", "task name"])
    expect("via: task GUM-TYPE-A-EVALUATION-OF-OBSERVATIONS", ["task or row name", "task name"])
    expect("the RM-PARSE-STATUS-OK field", [])
    expect("cobol name RM-CLASS-NAME-OK is real", [])
    expect("row: GUM-COMPARISON-SCORES-AND-CONSENSUS-RS", ["task name"])
    expect("the specification is in spec/comparison.yaml", [])

    # Code blocks are skipped; a violation outside them is found.
    sample = ["```", "plan row", "```", "plan row outside"]
    kept = [n for n, _ in markdown_lines(sample)]
    if kept != [4]:
        failures.append(f"markdown_lines kept {kept}, expected [4]")

    if failures:
        for item in failures:
            print(f"check_user_text self-test: FAIL {item}", file=sys.stderr)
        return 1
    print("check_user_text self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Command-line entry point; return the process exit code."""
    if "--self-test" in argv:
        return self_test()
    rest = [a for a in argv if not a.startswith("--")]
    root = Path(rest[0]) if rest else Path(__file__).resolve().parent.parent
    problems = check(root)
    for line in problems:
        print(f"check_user_text: {line}", file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} problem(s)", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
