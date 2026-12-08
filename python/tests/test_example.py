# Copyright (c) 2026 Kevin J. Rice
"""Check the runnable example and the public API documentation."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

import pyrmathgum as g
import pytest

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Read a nonempty text block following the example's exact output marker."""
    marker = f"<!-- expected output of {example} -->"
    _, tail = document.split(marker, 1)
    match = re.match(r"\s*```text\n(.+?)```", tail, re.DOTALL)
    if match is None:
        pytest.fail(f"missing output block after {marker}")
    output = match[1]
    if not output.strip():
        pytest.fail("expected output must not be empty")
    return output


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = output_block(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    if expected != output_block(c_document, "capi/examples/example.c"):
        pytest.fail("Python and C documented outputs differ")
    process = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=20,
    )
    if process.stdout != expected or process.stderr:
        pytest.fail(f"example output differs: {process.stdout!r}; stderr: {process.stderr!r}")


def test_document_covers_public_api() -> None:
    """Given the document, when inspected, then all sections and exports are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in (
        "Status",
        "Why ctypes",
        "Install",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    ):
        if f"## {section}\n" not in document:
            pytest.fail(f"missing section: {section}")
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = {
        name
        for line in api.splitlines()
        if line.startswith("|")
        for name in re.findall(r"`(\w+)`", line.split("|")[1])
    }
    exports = set(vars(g)["__all__"])
    if names != exports:
        pytest.fail(f"API table differs from __all__: {names ^ exports}")
