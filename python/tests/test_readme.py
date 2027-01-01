# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme of pyrmathgum: its sections, examples, links and words."""

from __future__ import annotations

import importlib
import re
import subprocess
import sys
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
_MAX_PROSE_LINE_LENGTH = 120
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/", "PLAN.md", "fixture")
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
STUB = (PYTHON / "pyrmathgum" / "__init__.pyi").read_text(encoding="utf-8")
DEFS = re.findall(r"^def ([a-z0-9_]+)\(", STUB, re.MULTILINE)
NAMES = [n for n in DEFS if not n.endswith("_f32")]
FIELDS = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]
EXAMPLE = re.compile(r"```python\n((?:(?!```).)+)```\s*Output:\s*```text\n(.*?)```", re.DOTALL)


def test_readme_examples_print_the_text_after_them() -> None:
    """Given each python block with an Output block, when it runs, then it prints that output."""
    examples = EXAMPLE.findall(README.read_text(encoding="utf-8"))
    if len(examples) < 2 + len(NAMES):
        pytest.fail(f"too few examples: {len(examples)}")
    for code, expected in examples:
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
            pytest.fail(f"example failed: {code!r}: {run.stderr}")
        if run.stdout != expected:
            pytest.fail(f"example output differs: {run.stdout!r} != {expected!r}")


def test_readme_sections_and_install() -> None:
    """Given the readme, when read, then the title, section order and pip command are present."""
    text = README.read_text(encoding="utf-8")
    if not text.startswith("# pyrmathgum\n"):
        pytest.fail("first line must be # pyrmathgum")
    sections = re.findall(r"^## (.+)$", text, re.MULTILINE)
    if sections != SECTIONS:
        pytest.fail(f"sections differ: {sections}")
    if "pip install pyrmathgum\n" not in text:
        pytest.fail("missing pip install pyrmathgum")
    if "import pyrmathgum as g" not in text:
        pytest.fail("missing the import line")
    if "<!-- user-page -->" not in text.rsplit("\n## Help", 1)[1]:
        pytest.fail("the user-page line must be in the footer")
    found = [word for word in FORBIDDEN if word in text]
    if found:
        pytest.fail(f"forbidden words: {found}")


def test_every_function_has_a_section_with_all_fields() -> None:
    """Given the type stub, when the readme is read, then each function has all its fields."""
    readme = README.read_text(encoding="utf-8")
    text = readme.split("\n## Functions\n", 1)[1].split("\n## Errors\n", 1)[0]
    section = re.compile(r"^### `(\w+)`\n(.*?)(?=^### |\Z)", re.MULTILINE | re.DOTALL)
    parts = {m[1]: m[2] for m in section.finditer(text)}
    names = NAMES
    missing = sorted(set(names) - set(parts))
    if missing:
        pytest.fail(f"functions without a section: {missing}")
    for name in names:
        body = parts[name]
        absent = [f for f in FIELDS if f"**{f}:**" not in body]
        if absent:
            pytest.fail(f"{name} lacks fields: {absent}")
        if f"`{name}_f32`" not in body:
            pytest.fail(f"{name} does not name its _f32 form")
        if f"[`{name}`](#{name})" not in text.split("### ", 1)[0]:
            pytest.fail(f"{name} is not in the index")


def test_readme_links_are_absolute_or_in_page() -> None:
    """Given the readme, when its links are read, then each is https:// or a # link."""
    text = README.read_text(encoding="utf-8")
    links = re.findall(r"\]\(([^)]*)\)", text)
    links += re.findall(r"<([a-z]+:[^>]*)>", text)
    links += re.findall(r"\b(?:href|src)=\"([^\"]*)\"", text)
    if not links:
        pytest.fail("no links found")
    bad = [link for link in links if not link.startswith(("https://", "#"))]
    if bad:
        pytest.fail(f"links not absolute: {bad}")
    anchors = set(re.findall(r"^#+ `?([^`\n]+)`?$", text, re.MULTILINE))
    slugs = {re.sub(r"[^a-z0-9_ -]", "", a.lower()).replace(" ", "-") for a in anchors}
    dead = [link for link in links if link.startswith("#") and link[1:] not in slugs]
    if dead:
        pytest.fail(f"in-page links without a header: {dead}")
    plain = re.findall(r"\bhttp://\S+", text)
    if plain:
        pytest.fail(f"plain http links: {plain}")

    check_pyproject()


def check_pyproject() -> None:
    """Check the readme, description, keywords and licence classifier of pyproject.toml."""
    tomllib = importlib.import_module("tomllib")
    pyproject = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(pyproject)["project"]
    if project["readme"] != "README.md":
        pytest.fail('pyproject.toml must have readme = "README.md"')
    if len(project["description"]) > _MAX_PROSE_LINE_LENGTH:
        pytest.fail("description is longer than 120 characters")
    if not project["keywords"]:
        pytest.fail("no keywords")
    if any(c.startswith("License ::") for c in project["classifiers"]):
        pytest.fail("a licence classifier with a licence expression")
    required = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    missing = required - set(project["urls"])
    if missing:
        pytest.fail(f"missing [project.urls] keys: {sorted(missing)}")
