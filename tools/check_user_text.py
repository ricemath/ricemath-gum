"""Check that the text for users has no names of work items.

The public pages copy the citations of spec/ and the doc comments of src/. A user cannot
look up the names of tasks, plan rows or private files, so this check fails on them.

Standard library only. Run ``python3 tools/check_user_text.py`` to check the repository, or
``python3 tools/check_user_text.py --self-test`` to test the rules.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT: Path = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry has the reason it is not checked.
WORK_NOTES: dict[str, str] = {
    "docs/sverif/expansion.md": "work note of the expansion plan; no page links to it",
    "docs/sverif/dod.md": "work note of the definition of done; no page links to it",
    "docs/sverif/report.md": "work note of the validation report; no page links to it",
}

# Work notes that the rule of the task text excludes from the scan.
EXCLUDED_DIRS: tuple[str, ...] = ("cobol", "docs/planning", "docs/expansion", "docs/sources")
EXCLUDED_FILES: tuple[str, ...] = ("PROVENANCE.md", "PLAN.md")

PLAN_ROW: re.Pattern[str] = re.compile(r"plan rows?", re.IGNORECASE)
TASK_NAME: re.Pattern[str] = re.compile(r"(?<![A-Za-z0-9-])GUM-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")
ROW_PREFIX: re.Pattern[str] = re.compile(r"\b(?:Row|task) `?GUM-[A-Z0-9]")
CITATION_KEY: re.Pattern[str] = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):")
FENCE: re.Pattern[str] = re.compile(r"^\s*(```|~~~)")


def problems_in_line(line: str) -> list[str]:
    """Return the rule names that the line breaks."""
    found: list[str] = []
    if PLAN_ROW.search(line):
        found.append("plan row")
    if TASK_NAME.search(line):
        found.append("task name")
    if ROW_PREFIX.search(line):
        found.append("Row or task before a task name")
    return found


def scan_lines(lines: list[str], kind: str) -> list[tuple[int, str]]:
    """Return (line number, rule) for each problem in the lines of one file.

    kind is "markdown" (code blocks are skipped), "spec" (citation fields only),
    "rust" (doc comments only) or "plain".
    """
    results: list[tuple[int, str]] = []
    in_fence = False
    for number, line in enumerate(lines, start=1):
        if kind == "markdown":
            if FENCE.match(line):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
            checked = line
        elif kind == "spec":
            if not CITATION_KEY.match(line):
                continue
            checked = line
        elif kind == "rust":
            stripped = line.lstrip()
            if not (stripped.startswith(("//!", "///"))):
                continue
            checked = stripped
        else:
            checked = line
        results.extend((number, rule) for rule in problems_in_line(checked))
    return results


def kind_of(relative: str) -> str:
    """Return the scan kind of a repository path."""
    if relative.endswith(".md"):
        return "markdown"
    if relative.startswith("spec/"):
        return "spec"
    if relative.startswith("src/") and relative.endswith(".rs"):
        return "rust"
    return "plain"


def files_to_check(root: Path) -> list[str]:
    """Return the repository paths that the check reads, in sorted order."""
    patterns: list[str] = [
        "README.md",
        "CHANGELOG.md",
        "*/README.md",
        "docs/*.md",
        "docs/pages/**/*",
        "docs/guide/**/*",
        "docs/validation/**/*",
        "spec/*.yaml",
        "src/**/*.rs",
    ]
    found: set[str] = set()
    for pattern in patterns:
        found.update(
            path.relative_to(root).as_posix() for path in root.glob(pattern) if path.is_file()
        )
    excluded_prefixes: tuple[str, ...] = tuple(d + "/" for d in EXCLUDED_DIRS)
    return sorted(
        relative
        for relative in found
        if relative not in WORK_NOTES
        and relative not in EXCLUDED_FILES
        and not relative.startswith(excluded_prefixes)
    )


def check_repository(root: Path) -> list[str]:
    """Return one message per problem: file, line and rule."""
    messages: list[str] = []
    for relative in files_to_check(root):
        try:
            text = (root / relative).read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        for number, rule in scan_lines(text.splitlines(), kind_of(relative)):
            messages.append(f"{relative}:{number}: {rule}")
    return messages


def self_test() -> list[str]:
    """Return the failures of the self-test; an empty list means it passed."""
    failures: list[str] = []
    cases: list[tuple[str, str, bool]] = [
        ("the plan row says so", "plan row", False),
        ("see the plan rows", "plan rows", False),
        ("a task GUM-VALIDATION-BY-MONTE-CARLO here", "task name", False),
        ("Row GUM-COMPARISON-SCORES-AND-CONSENSUS-RS", "Row task name", False),
        ("the value 0 (RM-GUM-OK) means success", "COBOL name", True),
        ("RM-GUM-MC-SUMMARY-VALUES is a record", "COBOL record", True),
        ("the text that asked for this function", "clean text", True),
    ]
    for text, label, should_pass in cases:
        passed = not problems_in_line(text)
        if passed != should_pass:
            failures.append(f"self-test: {label}: expected pass={should_pass}, got {passed}")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, otherwise check the repository."""
    if "--self-test" in argv:
        failures = self_test()
        for failure in failures:
            print(failure, file=sys.stderr)
        if failures:
            return 1
        print("check_user_text: self-test passed")
        return 0
    messages = check_repository(ROOT)
    for message in messages:
        print(f"check_user_text: ERROR: {message}", file=sys.stderr)
    if messages:
        return 1
    print("check_user_text: user text has no names of work items")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
