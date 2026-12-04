# Copyright (c) 2026 Kevin J. Rice
"""Check the runnable example and the public API documentation."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

import ricemath_gum as g

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Read a nonempty text block following the example's exact output marker."""
    marker = f"<!-- expected output of {example} -->"
    _, tail = document.split(marker, 1)
    match = re.match(r"\s*```text\n(.+?)```", tail, re.DOTALL)
    assert match is not None, f"missing output block after {marker}"
    output = match[1]
    assert output.strip(), "expected output must not be empty"
    return output


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = output_block(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == output_block(c_document, "capi/examples/example.c")
    process = subprocess.run(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=20,
    )
    assert process.stdout == expected
    assert not process.stderr


def test_document_covers_public_api() -> None:
    """Given the document, when inspected, then all sections and exports are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = {
        name
        for line in api.splitlines()
        if line.startswith("|")
        for name in re.findall(r"`(\w+)`", line.split("|")[1])
    }
    assert names == set(g.__all__)
