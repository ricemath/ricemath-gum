# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return True when the GIL is on (a Python before 3.13 always has it)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def agree(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the pair is right: equal with a lock, both off for a free-threaded build."""
    before, after = pair
    return (not before and not after) if free_threaded else before == after


def main() -> None:
    """Read the state, import the package, read it again and print both."""
    before = gil_enabled()
    importlib.import_module("pyrmathgum")

    sys.stdout.write(json.dumps({"before": before, "after": gil_enabled()}) + "\n")


if __name__ == "__main__":
    main()
