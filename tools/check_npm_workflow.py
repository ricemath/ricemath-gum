"""Check .github/workflows/npm.yml: a publish runs only on a tag, from environment npm.

Standard library only. Usage:
  python3 tools/check_npm_workflow.py FILE
  python3 tools/check_npm_workflow.py --self-test

Each failure prints FILE:LINE: rule. Exit 0 when the file passes.
"""

import re
import sys
from pathlib import Path

PUBLISH_RE = re.compile(r"\bnpm\s+publish\b")
DRY_RUN = "--dry-run"
TAG_IF = "github.ref_type == 'tag'"
TAG_PREFIX_IF = "startsWith(github.ref_name, 'npm-v')"
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PIN_RE = re.compile(r"@[0-9a-f]{40}(?:\s|$)")
TAG_LINE_RE = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")
IF_RE = re.compile(r"^    if:")
ENV_RE = re.compile(r"^    environment:\s*npm\s*$")
DISPATCH_DRY_RUN = "npm publish --dry-run --access public"


def split_jobs(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return {job name: (first line index, end line index)} for the jobs: block."""
    names: list[tuple[str, int]] = []
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" "):
            in_jobs = False
        if in_jobs:
            match = JOB_RE.match(line)
            if match:
                names.append((match[1], index))
    jobs: dict[str, tuple[int, int]] = {}
    for position, (name, index) in enumerate(names):
        end = names[position + 1][1] if position + 1 < len(names) else len(lines)
        jobs[name] = (index, end)
    return jobs


def job_of(jobs: dict[str, tuple[int, int]], index: int) -> str | None:
    """Return the name of the job that holds the line index, or None."""
    for name, (first, last) in jobs.items():
        if first <= index < last:
            return name
    return None


def check_tag_pattern(lines: list[str]) -> list[str]:
    """Return problems for a push trigger whose tags are not exactly npm-v*."""
    problems: list[str] = []
    for index, line in enumerate(lines):
        match = TAG_LINE_RE.match(line)
        if match:
            items = match[1].split(",")
            tags = [item.strip().strip("'\"") for item in items if item.strip()]
            if tags != ["npm-v*"]:
                problems.append(
                    f"{index + 1}: the tag pattern is not npm-v* (tags must be ['npm-v*'])"
                )
    return problems


def check_publish_line(lines: list[str], jobs: dict[str, tuple[int, int]], index: int) -> list[str]:
    """Return problems for one npm publish line that has no --dry-run."""
    name = job_of(jobs, index)
    if name is None:
        return [f"{index + 1}: npm publish without --dry-run is outside any job"]
    first, last = jobs[name]
    job_lines = lines[first:last]
    condition = " ".join(line for line in job_lines if IF_RE.match(line))
    problems: list[str] = []
    if TAG_IF not in condition or TAG_PREFIX_IF not in condition:
        problems.append(
            f"{index + 1}: npm publish without --dry-run can run on workflow_dispatch "
            f"(job {name} needs if: {TAG_IF} and {TAG_PREFIX_IF})"
        )
    if not any(ENV_RE.match(line) for line in job_lines):
        problems.append(f"{index + 1}: the publish in job {name} has no environment: npm")
    return problems


def check_publishes(lines: list[str], jobs: dict[str, tuple[int, int]]) -> list[str]:
    """Return problems for every npm publish line that runs without --dry-run."""
    problems: list[str] = []
    for index, line in enumerate(lines):
        if PUBLISH_RE.search(line) and DRY_RUN not in line:
            problems.extend(check_publish_line(lines, jobs, index))
    return problems


def check_dry_run_step(text: str) -> list[str]:
    """Return a problem when the manual dry-run publish step is missing."""
    if DISPATCH_DRY_RUN not in text:
        return ["1: no npm publish --dry-run --access public step for a manual run"]
    return []


def check_tag_version(text: str) -> list[str]:
    """Return a problem when the tag/version check is missing."""
    if "wasm/js/package.json" not in text or "npm-v" not in text or "GITHUB_REF_NAME" not in text:
        return ["1: the tag/version check is missing (tag must be npm-v + package.json version)"]
    return []


def check_pins(lines: list[str]) -> list[str]:
    """Return problems for every action that is not pinned by a 40-character commit sha."""
    problems: list[str] = []
    for index, line in enumerate(lines):
        match = USES_RE.match(line)
        if match and not PIN_RE.search(match[1] + " "):
            problems.append(
                f"{index + 1}: action {match[1]} is not pinned by a 40-character commit sha"
            )
    return problems


def check(text: str) -> list[str]:
    """Return a list of 'LINE: rule' strings for the workflow text."""
    lines = text.split("\n")
    jobs = split_jobs(lines)
    return (
        check_tag_pattern(lines)
        + check_publishes(lines, jobs)
        + check_dry_run_step(text)
        + check_tag_version(text)
        + check_pins(lines)
    )


def report(path: str, problems: list[str]) -> int:
    """Print each problem as FILE:LINE: rule on stderr and return the exit code."""
    for problem in problems:
        line, _, rule = problem.partition(": ")
        print(f"{path}:{line}: {rule}", file=sys.stderr)
    return 1 if problems else 0


CHECKOUT_OLD = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2"
PUBLISH_IF = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"

GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: check the tag against the package version
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          test "$GITHUB_REF_NAME" = "npm-v$version"
      - name: dry run of the publish (manual run only)
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

# Each case: (label, workflow text, expected problem text or None for a clean file).
CASES: list[tuple[str, str, str | None]] = [
    ("good file", GOOD, None),
    (
        "publish on dispatch",
        GOOD.replace(PUBLISH_IF, ""),
        "can run on workflow_dispatch",
    ),
    (
        "no environment",
        GOOD.replace("    environment: npm\n", ""),
        "has no environment: npm",
    ),
    (
        "tag pattern",
        GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "the tag pattern is not npm-v*",
    ),
    (
        "no tag check",
        GOOD.replace("GITHUB_REF_NAME", "GITHUB_SHA").replace("wasm/js/package.json", "x.json"),
        "the tag/version check is missing",
    ),
    (
        "unpinned action",
        GOOD.replace(CHECKOUT_OLD, "actions/checkout@v4"),
        "is not pinned by a 40-character commit sha",
    ),
    (
        "no dry run step",
        GOOD.replace(DISPATCH_DRY_RUN, "echo skipped"),
        "no npm publish --dry-run",
    ),
]


def self_test() -> int:
    """Run each CASES entry through check() and return 0 when all match."""
    failures: list[str] = []
    for label, text, wanted in CASES:
        problems = check(text)
        if wanted is None:
            if problems:
                failures.append(f"{label}: expected no problem, got {problems}")
        elif not any(wanted in problem for problem in problems):
            failures.append(f"{label}: expected {wanted!r}, got {problems}")
    if failures:
        for failure in failures:
            print(f"self-test: {failure}", file=sys.stderr)
        return 1
    print("self-test: ok", file=sys.stderr)
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named in argv."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    text = Path(path).read_text(encoding="utf-8")
    return report(path, check(text))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
