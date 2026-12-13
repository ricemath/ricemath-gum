# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme of pyrmathgum: its examples, its sections, its links and its words."""

from __future__ import annotations

import re
import runpy
import textwrap
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/", "fixture", "PLAN.md", "mutants")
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


def readme() -> str:
    """Read python/README.md."""
    return README.read_text(encoding="utf-8")


def blocks(text: str) -> list[tuple[str, str]]:
    """Return the (language, code) of each fenced block, with its indent removed."""
    found: list[tuple[str, str]] = []
    lines = text.split("\n")
    n = 0
    while n < len(lines):
        match = re.match(r"^( *)```(\w*)$", lines[n])
        if match is None:
            n += 1
            continue
        end = n + 1
        while lines[end] != f"{match[1]}```":
            end += 1
        found.append((match[2], textwrap.dedent("\n".join(lines[n + 1 : end])) + "\n"))
        n = end + 1
    return found


def examples() -> list[tuple[str, str]]:
    """Return each python block that is followed by a text block, with that text block."""
    found = []
    items = blocks(readme())
    for n, (language, code) in enumerate(items[:-1]):
        if language == "python" and items[n + 1][0] == "text":
            found.append((code, items[n + 1][1]))
    return found


def test_readme_has_an_example_for_each_function() -> None:
    """Given the readme, when its examples are counted, then each function has one."""
    stub = (PYTHON / "pyrmathgum" / "__init__.pyi").read_text(encoding="utf-8")
    names = re.findall(r"^def ([a-z0-9_]+)\(", stub, re.MULTILINE)
    names = [name for name in names if not name.endswith("_f32")]
    text = readme()
    missing = [name for name in names if f"### `{name}`\n" not in text]
    if missing:
        pytest.fail(f"functions without a section: {missing}")
    if len(examples()) < len(names) + 2:
        pytest.fail("fewer examples than functions")


def test_readme_examples_run_and_match(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given each example, when it runs, then its output equals the text block after it."""
    for number, (code, expected) in enumerate(examples()):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        capsys.readouterr()
        runpy.run_path(str(script), run_name="__main__")
        captured = capsys.readouterr()
        if captured.err:
            pytest.fail(f"example {number} wrote to stderr: {captured.err!r}")
        if captured.out != expected:
            pytest.fail(f"example {number} output differs: {captured.out!r} != {expected!r}")


def test_readme_sections_and_install() -> None:
    """Given the readme, when read, then the title, sections and pip command are present."""
    text = readme()
    if not text.startswith("# pyrmathgum\n"):
        pytest.fail("first line must be # pyrmathgum")
    sections = re.findall(r"^## (.+)$", text, re.MULTILINE)
    if sections != SECTIONS:
        pytest.fail(f"sections differ: {sections}")
    if "pip install pyrmathgum\n" not in text:
        pytest.fail("missing pip install pyrmathgum")
    if "import pyrmathgum" not in text:
        pytest.fail("missing import line")
    if not text.rstrip().endswith("<!-- user-page -->"):
        pytest.fail("the page must end with the user-page line")


def test_readme_function_sections_have_all_parts() -> None:
    """Given each function section, when read, then it has every part of the form."""
    text = readme()
    start = text.index("\n## Functions\n")
    end = text.index("\n## Errors\n")
    parts = re.split(r"^### ", text[start:end], flags=re.MULTILINE)[1:]
    wanted = ["**In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"]
    for part in parts:
        missing = [item for item in wanted if item not in part]
        if missing:
            pytest.fail(f"{part.splitlines()[0]}: missing {missing}")


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are read, then each is https:// or an in-page # link."""
    text = readme()
    links = re.findall(r"\]\(([^)]*)\)", text)
    links += re.findall(r"<([a-z]+:[^>]*)>", text)
    links += re.findall(r"\b(?:href|src)=\"([^\"]*)\"", text)
    if not links:
        pytest.fail("no links found")
    relative = [link for link in links if not link.startswith(("https://", "#"))]
    if relative:
        pytest.fail(f"links not absolute: {relative}")
    anchors = {f"#{name}" for name in re.findall(r"^### `([^`]+)`$", text, re.MULTILINE)}
    broken = [link for link in links if link.startswith("#") and link not in anchors]
    if broken:
        pytest.fail(f"in-page links without a section: {broken}")
    plain = re.findall(r"\bhttp://\S+", text)
    if plain:
        pytest.fail(f"plain http links: {plain}")


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, when read, then no repository work words occur."""
    text = readme()
    found = [word for word in FORBIDDEN if word in text]
    if found:
        pytest.fail(f"forbidden words: {found}")
    for word in ("ctypes", "pyo3"):
        if word in text:
            pytest.fail(f"implementation detail on the page: {word}")


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, when read, then the readme, the urls and the metadata are right."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    if not re.search(r'^readme = "README\.md"$', text, re.MULTILINE):
        pytest.fail('pyproject.toml must have readme = "README.md"')
    urls = text.split("[project.urls]\n", 1)[1].split("\n[", 1)[0]
    keys = set(re.findall(r"^(\w+) = \"https://", urls, re.MULTILINE))
    missing = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} - keys
    if missing:
        pytest.fail(f"missing [project.urls] keys: {sorted(missing)}")
    description = re.search(r'^description = "(.*)"$', text, re.MULTILINE)
    if description is None or len(description[1]) > 120:
        pytest.fail("description must exist and have at most 120 characters")
    if "keywords = [" not in text:
        pytest.fail("keywords missing")
    if "License ::" in text:
        pytest.fail("no licence classifier: the project uses a licence expression")
