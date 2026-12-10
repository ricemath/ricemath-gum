# Copyright (c) 2026 Kevin J. Rice
"""Check workflow files: a `before-script-linux` value runs `cd` only inside a subshell.

Standard library only. Usage:
  python3 tools/check_wheels_before_script.py PATH   (a file or a folder of .yml files)
  python3 tools/check_wheels_before_script.py --self-test

Each failure prints FILE:LINE: rule. Exit 0 when all files pass.
"""

import re
import sys
from pathlib import Path

KEY_RE = re.compile(r"^\s*(?:-\s+)?before-script-linux:\s*(.*)$")
CD_RE = re.compile(r"(?<![\w./-])cd(?=\s|;|&|$)")


def top_level_cd(script: str) -> bool:
    """Return True when `cd` appears at parenthesis depth 0 (quoted text skipped)."""
    depth = 0
    quote = ""
    out = []
    for char in script:
        if quote:
            if char == quote:
                quote = ""
            out.append(" ")
        elif char in "'\"":
            quote = char
            out.append(" ")
        elif char == "(":
            depth += 1
            out.append(" ")
        elif char == ")":
            depth -= 1
            out.append(" ")
        else:
            out.append(char if depth <= 0 else " ")
    return CD_RE.search("".join(out)) is not None


def check_text(name: str, text: str) -> list[str]:
    """Return the failure lines for one file text."""
    failures = []
    lines = text.splitlines()
    for number, line in enumerate(lines, 1):
        match = KEY_RE.match(line)
        if not match:
            continue
        value = match.group(1)
        if value in ("|", ">", "|-", ">-"):
            indent = len(line) - len(line.lstrip())
            block = []
            for follow in lines[number:]:
                if follow.strip() and len(follow) - len(follow.lstrip()) <= indent:
                    break
                block.append(follow)
            value = "\n".join(block)
        if top_level_cd(value):
            failures.append(f"{name}:{number}: before-script-linux uses cd outside a subshell")
    return failures


def self_test() -> int:
    """Run the checks on small texts."""
    bad = "      before-script-linux: if [ -f x ]; then cd ..; fi; cargo build\n"
    good = "      before-script-linux: ( if [ -f x ]; then cd ..; fi; cargo build )\n"
    block = "      before-script-linux: |\n        cd ..\n        make\n"
    plain = "      before-script-linux: cargo build\n"
    ok = (
        check_text("t", bad)
        and not check_text("t", good)
        and check_text("t", block)
        and not check_text("t", plain)
    )
    if not ok:
        print("check_wheels_before_script: self-test failed")
        return 1
    return 0


def main(argv: list[str]) -> int:
    """Run the check."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print(__doc__)
        return 2
    path = Path(argv[0])
    files = sorted(path.glob("*.yml")) if path.is_dir() else [path]
    failures = []
    for file in files:
        failures += check_text(str(file), file.read_text(encoding="utf-8"))
    for failure in failures:
        print(failure)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
