"""Check the action pins of the workflow files (standard library only, no network).

A `uses: owner/repo@<ref>` line must pin a full 40-character lowercase commit hash.
The pypa/gh-action-pypi-publish commit aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b does not
exist in that repository, so it is refused by name.

Usage: python3 -I tools/check_action_pins.py [--self-test] [WORKFLOW_DIR]
"""

import pathlib
import re
import sys

WORKFLOW_DIR = ".github/workflows"
GOOD_PYPI_SHA = "7245906fb61fa33a13554f9d5fb856fe61758086"
OLD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
OLD_PYPI_REASON = (
    "this commit does not exist in pypa/gh-action-pypi-publish; "
    "use " + GOOD_PYPI_SHA + " (v1.14.3)"
)
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def problems_in(text: str) -> list[tuple[int, str]]:
    """Return (line number, message) for each uses line of one workflow text that is refused."""
    found: list[tuple[int, str]] = []
    for number, line in enumerate(text.split("\n"), start=1):
        match = USES.match(line)
        if not match:
            continue
        action, ref = match[1], match[2]
        if f"{action}@{ref}" == OLD_PYPI_PIN:
            found.append((number, f"{action}@{ref}: {OLD_PYPI_REASON}"))
        elif not FULL_SHA.match(ref):
            reason = "the ref must be a full 40-character lowercase commit hash"
            found.append((number, f"{action}@{ref}: {reason}"))
    return found


def check_directory(directory: str) -> list[str]:
    """Return one problem string per refused pin, each naming the file and the line."""
    problems: list[str] = []
    for path in sorted(pathlib.Path(directory).glob("*.yml")):
        text = path.read_text(encoding="utf-8")
        for number, message in problems_in(text):
            problems.append(f"{path}:{number}: {message}")
    return problems


def self_test() -> str | None:
    """Check the three self-test cases: the old pypa pin, a short sha, and a correct file."""
    bad_pin = (
        "    steps:\n"
        "      - uses: " + OLD_PYPI_PIN + " # v1.14.3\n"
    )
    short_sha = "    steps:\n      - uses: actions/checkout@3d3c42e5 # v7\n"
    good = (
        "    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish@" + GOOD_PYPI_SHA + " # v1.14.3\n"
    )
    if [number for number, _ in problems_in(bad_pin)] != [2]:
        return "self-test: the old pypa pin was not refused on line 2"
    if [number for number, _ in problems_in(short_sha)] != [2]:
        return "self-test: a short sha was not refused on line 2"
    if problems_in(good):
        return "self-test: the correct pin was refused"
    return None


def main(argv: list[str]) -> None:
    """Run the self-test, or check the workflow directory (default .github/workflows)."""
    failure = self_test()
    if failure:
        sys.exit(f"check_action_pins: {failure}")
    if argv == ["--self-test"]:
        print("check_action_pins: self-test passed")
        return
    directory = argv[0] if argv else WORKFLOW_DIR
    problems = check_directory(directory)
    if problems:
        sys.exit("gate: ERROR: " + "\ngate: ERROR: ".join(problems))


if __name__ == "__main__":
    main(sys.argv[1:])
