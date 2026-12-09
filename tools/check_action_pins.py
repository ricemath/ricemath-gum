#!/usr/bin/env python3
"""Check the action pins of the workflow files (standard library only, no network).

A `uses: owner/repo@<ref>` line must pin a full 40-character lowercase commit hash.
The pypa/gh-action-pypi-publish commit aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b does not
exist in that repository, so it is refused by name.

Usage: check_action_pins.py [--self-test] [WORKFLOW_DIR]
"""

import pathlib
import re
import sys

WORKFLOW_DIR = ".github/workflows"
BAD_PINS = {
    "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b":
        "this commit does not exist in pypa/gh-action-pypi-publish; use "
        "7245906fb61fa33a13554f9d5fb856fe61758086 (v1.14.3)",
}
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def problems_in(text):
    """Return a list of (line number, message) for the uses lines of one workflow text."""
    found = []
    for number, line in enumerate(text.split("\n"), start=1):
        match = USES.match(line)
        if not match:
            continue
        action, ref = match[1], match[2]
        pin = f"{action}@{ref}"
        if pin in BAD_PINS:
            found.append((number, f"{pin}: {BAD_PINS[pin]}"))
        elif not FULL_SHA.match(ref):
            found.append((number, f"{action}@{ref}: the ref must be a full 40-character lowercase commit hash"))
    return found


def check_directory(directory):
    """Return the list of problem strings, each naming the file and line."""
    problems = []
    for path in sorted(pathlib.Path(directory).glob("*.yml")):
        text = path.read_text(encoding="utf-8")
        for number, message in problems_in(text):
            problems.append(f"{path}:{number}: {message}")
    return problems


def self_test():
    bad_pin = "    steps:\n      - uses: pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3\n"
    short_sha = "    steps:\n      - uses: actions/checkout@3d3c42e5 # v7\n"
    good = "    steps:\n      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    if [number for number, _ in problems_in(bad_pin)] != [2]:
        return "self-test: the old pypa pin was not refused on line 2"
    if [number for number, _ in problems_in(short_sha)] != [2]:
        return "self-test: a short sha was not refused on line 2"
    if problems_in(good):
        return "self-test: the correct pin was refused"
    return None


def main(argv):
    if argv[:1] == ["--self-test"]:
        failure = self_test()
        if failure:
            sys.exit(f"check_action_pins: {failure}")
        print("check_action_pins: self-test passed")
        return
    directory = argv[0] if argv else WORKFLOW_DIR
    failure = self_test()
    if failure:
        sys.exit(f"check_action_pins: {failure}")
    problems = check_directory(directory)
    if problems:
        sys.exit("gate: ERROR: " + "\n gate: ERROR: ".join(problems))


if __name__ == "__main__":
    main(sys.argv[1:])
