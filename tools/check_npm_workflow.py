#!/usr/bin/env python3
"""Check .github/workflows/npm.yml: a publish runs only on a tag, from environment npm.

Standard library only. Usage:
  python3 tools/check_npm_workflow.py FILE
  python3 tools/check_npm_workflow.py --self-test

Each failure prints FILE:LINE: rule. Exit 0 when the file passes.
"""

import re
import sys

PUBLISH_RE = re.compile(r"\bnpm\s+publish\b")
DRY_RUN = "--dry-run"
TAG_IF = "github.ref_type == 'tag'"
TAG_PREFIX_IF = "startsWith(github.ref_name, 'npm-v')"
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PIN_RE = re.compile(r"@[0-9a-f]{40}(?:\s|$)")
TAG_LINE_RE = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")


def split_jobs(lines):
    """Return {job name: (first line index, last line index)} for the jobs: block."""
    names = []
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
    jobs = {}
    for position, (name, index) in enumerate(names):
        end = names[position + 1][1] if position + 1 < len(names) else len(lines)
        jobs[name] = (index, end)
    return jobs


def job_of(jobs, index):
    for name, (first, last) in jobs.items():
        if first <= index < last:
            return name
    return None


def check(text):
    """Return a list of 'LINE: rule' strings for the workflow text."""
    lines = text.split("\n")
    problems = []
    jobs = split_jobs(lines)

    # Tag pattern: the push trigger lists exactly npm-v*.
    for index, line in enumerate(lines):
        match = TAG_LINE_RE.match(line)
        if match:
            tags = [item.strip().strip("'\"") for item in match[1].split(",") if item.strip()]
            if tags != ["npm-v*"]:
                problems.append(f"{index + 1}: the tag pattern is not npm-v* (tags must be ['npm-v*'])")

    # Every publish without --dry-run runs only on a tag from environment npm.
    for index, line in enumerate(lines):
        if not PUBLISH_RE.search(line) or DRY_RUN in line:
            continue
        name = job_of(jobs, index)
        if name is None:
            problems.append(f"{index + 1}: npm publish without --dry-run is outside any job")
            continue
        first, last = jobs[name]
        job_lines = lines[first:last]
        condition = [text_line for text_line in job_lines if re.match(r"^    if:", text_line)]
        condition_text = " ".join(condition)
        if TAG_IF not in condition_text or TAG_PREFIX_IF not in condition_text:
            problems.append(
                f"{index + 1}: npm publish without --dry-run can run on workflow_dispatch "
                f"(job {name} needs if: {TAG_IF} and {TAG_PREFIX_IF})"
            )
        if not any(re.match(r"^    environment:\s*npm\s*$", job_line) for job_line in job_lines):
            problems.append(f"{index + 1}: the publish in job {name} has no environment: npm")

    # A manual run dry-runs the publish.
    if "npm publish --dry-run --access public" not in text:
        problems.append("1: no npm publish --dry-run --access public step for a manual run")

    # Tag and package version are compared before the publish.
    if "wasm/js/package.json" not in text or "npm-v" not in text or "GITHUB_REF_NAME" not in text:
        problems.append("1: the tag/version check is missing (tag must be npm-v + package.json version)")

    # Every action is pinned by a full 40-character commit sha.
    for index, line in enumerate(lines):
        match = USES_RE.match(line)
        if match and not PIN_RE.search(match[1] + " "):
            problems.append(f"{index + 1}: action {match[1]} is not pinned by a 40-character commit sha")

    return problems


def report(path, problems):
    for problem in problems:
        line, _, rule = problem.partition(": ")
        print(f"{path}:{line}: {rule}", file=sys.stderr)
    return 1 if problems else 0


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


def self_test():
    failures = []

    def expect(label, text, wanted):
        problems = check(text)
        if wanted is None:
            if problems:
                failures.append(f"{label}: expected no problem, got {problems}")
        elif not any(wanted in problem for problem in problems):
            failures.append(f"{label}: expected {wanted!r}, got {problems}")

    expect("good file", GOOD, None)
    expect(
        "publish on dispatch",
        GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
        "can run on workflow_dispatch",
    )
    expect(
        "no environment",
        GOOD.replace("    environment: npm\n", ""),
        "has no environment: npm",
    )
    expect(
        "tag pattern",
        GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "the tag pattern is not npm-v*",
    )
    expect(
        "no tag check",
        GOOD.replace("GITHUB_REF_NAME", "GITHUB_SHA").replace("wasm/js/package.json", "other.json"),
        "the tag/version check is missing",
    )
    expect(
        "unpinned action",
        GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "actions/checkout@v4"),
        "is not pinned by a 40-character commit sha",
    )
    expect(
        "no dry run step",
        GOOD.replace("npm publish --dry-run --access public", "echo skipped"),
        "no npm publish --dry-run",
    )
    if failures:
        for failure in failures:
            print(f"self-test: {failure}", file=sys.stderr)
        return 1
    print("self-test: ok", file=sys.stderr)
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    return report(path, check(text))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
