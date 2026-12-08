# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme of pyrmathgum: its example, its links and its words."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme() -> str:
    """Read python/README.md."""
    return README.read_text(encoding="utf-8")


def test_readme_example_output_matches(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given the readme, when its first python block runs, then its output equals the text block."""
    block = r"```python\n(.+?)```\s*(?:Output:\s*)?```text\n(.*?)```"
    match = re.search(block, readme(), re.DOTALL)
    if match is None:
        pytest.fail("no python block followed by a text output block")
    code, expected = match[1], match[2]
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    capsys.readouterr()
    runpy.run_path(str(script), run_name="__main__")
    captured = capsys.readouterr()
    if captured.err:
        pytest.fail(f"example wrote to stderr: {captured.err!r}")
    if captured.out != expected:
        pytest.fail(f"example output differs: {captured.out!r} != {expected!r}")


def test_readme_sections_and_install() -> None:
    """Given the readme, when read, then the title, sections and pip command are present."""
    text = readme()
    if not text.startswith("# pyrmathgum\n"):
        pytest.fail("first line must be # pyrmathgum")
    sections = re.findall(r"^## (.+)$", text, re.MULTILINE)
    wanted = [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    if sections != wanted:
        pytest.fail(f"sections differ: {sections}")
    if "pip install pyrmathgum\n" not in text:
        pytest.fail("missing pip install pyrmathgum")
    if "https://crates.io/crates/ricemath-gum" not in text:
        pytest.fail("missing link to the Rust crate")


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are read, then every link starts with https://."""
    text = readme()
    links = re.findall(r"\]\(([^)]*)\)", text)
    links += re.findall(r"<([a-z]+:[^>]*)>", text)
    links += re.findall(r"\b(?:href|src)=\"([^\"]*)\"", text)
    if not links:
        pytest.fail("no links found")
    relative = [link for link in links if not link.startswith("https://")]
    if relative:
        pytest.fail(f"links not absolute: {relative}")
    plain = re.findall(r"\bhttp://\S+", text)
    if plain:
        pytest.fail(f"plain http links: {plain}")


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, when read, then no repository work words occur."""
    text = readme()
    found = [word for word in FORBIDDEN if word in text]
    if found:
        pytest.fail(f"forbidden words: {found}")


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, when read, then readme names the file and the urls are complete."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    if not re.search(r'^readme = "README\.md"$', text, re.MULTILINE):
        pytest.fail('pyproject.toml must have readme = "README.md"')
    urls = text.split("[project.urls]\n", 1)[1].split("\n[", 1)[0]
    keys = set(re.findall(r"^(\w+) = \"https://", urls, re.MULTILINE))
    missing = {"Homepage", "Documentation", "Repository", "Issues"} - keys
    if missing:
        pytest.fail(f"missing [project.urls] keys: {sorted(missing)}")
