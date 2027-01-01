# Copyright (c) 2026 Kevin J. Rice
"""Run the Python blocks on the worked examples page."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PYTHON = ROOT / "python"
PAGE = ROOT / "docs" / "pages" / "examples.md"
BLOCK = re.compile(r"```(rust|python|text)\n(.*?)```", re.DOTALL)


def test_examples_page_python_blocks_match_printed_results() -> None:
    """Given the worked examples page, when each Python block runs, then its output matches."""
    if not (ROOT / "docs").is_dir():
        pytest.skip("docs/ is not present in this package")
    if not PAGE.is_file():
        pytest.fail(f"worked examples page is missing: {PAGE}")

    text = PAGE.read_text(encoding="utf-8")
    sections = list(re.finditer(r"^## (.+)$", text, re.MULTILINE))
    if not sections:
        pytest.fail("worked examples page has no examples")

    for index, heading in enumerate(sections):
        end = sections[index + 1].start() if index + 1 < len(sections) else len(text)
        _check_example(heading.group(1), text[heading.end() : end])


def _check_example(label: str, body: str) -> None:
    """Check the Python block and output in one heading section."""
    blocks = BLOCK.findall(body)
    languages = [language for language, _ in blocks]
    if "rust" in languages and "python" not in languages:
        pytest.fail(f"{label}: Rust example has no Python block")
    python_blocks = [code for language, code in blocks if language == "python"]
    if not python_blocks:
        pytest.fail(f"{label}: example has no Python block")
    results = [code for language, code in blocks if language == "text"]
    if len(results) != 1:
        pytest.fail(f"{label}: expected one printed result block, found {len(results)}")
    for code in python_blocks:
        _run_example(label, code, results[0])


def _run_example(label: str, code: str, expected: str) -> None:
    """Run one code block and compare its stdout with the documented result."""
    run = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=False,
        cwd=PYTHON,
        env={"PYTHONPATH": str(PYTHON), "PATH": ""},
    )
    if run.returncode or run.stderr:
        pytest.fail(f"{label}: Python example failed: {run.stderr}")
    if run.stdout != expected:
        pytest.fail(f"{label}: printed output differs: {run.stdout!r} != {expected!r}")


def test_wrong_output_failure_names_heading(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given wrong output, when checked, then the failure names its example heading."""
    monkeypatch.setattr(
        subprocess,
        "run",
        lambda *args, **_kwargs: subprocess.CompletedProcess(args[0], 0, "wrong\n", ""),
    )
    with pytest.raises(pytest.fail.Exception, match="Example heading"):
        _run_example("Example heading", "print('wrong')", "expected\n")


def test_missing_python_block_failure_names_heading() -> None:
    """Given no Python block, when checked, then the failure names its example heading."""
    with pytest.raises(pytest.fail.Exception, match="Example heading"):
        _check_example("Example heading", '```rust\nprintln!("x");\n```\n')
