# Copyright (c) 2026 Kevin J. Rice
"""Check the maturin build config, the wheel workflow and the Python docs (plain pytest)."""

from __future__ import annotations

import re
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PLATFORMS = (
    "name: linux-x86_64, os: ubuntu-24.04,",
    "name: linux-aarch64, os: ubuntu-24.04-arm,",
    "name: musllinux-x86_64, os: ubuntu-24.04,",
    "name: musllinux-aarch64, os: ubuntu-24.04-arm,",
    "name: macos-x86_64, os: macos-15-intel,",
    "name: macos-arm64, os: macos-15,",
    "name: windows-x64, os: windows-2025,",
    "name: windows-arm64, os: windows-11-arm,",
)


def _check(condition: object, message: str) -> None:
    """Fail the test with `message` unless `condition` is true."""
    if not condition:
        pytest.fail(message)


def test_maturin_build_config() -> None:
    """Given pyproject.toml, then the backend is maturin with pyo3, the module name and abi3."""
    config = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    _check(config["build-system"]["build-backend"] == "maturin", "build backend is not maturin")
    maturin = config["tool"]["maturin"]
    _check(maturin["bindings"] == "pyo3", "bindings is not pyo3")
    _check(maturin["module-name"] == "pyrmathgum._native_pyo3", "module-name")
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    features = manifest["features"]
    _check(features["default"] == ["abi3"], "abi3 is not the default feature")
    _check(features["abi3"] == ["pyo3/abi3-py311"], "abi3 feature missing")
    _check("free-threaded" in features, "free-threaded feature missing")
    _check(maturin["locked"] is True, "maturin build is not --locked")
    _check({"path": "pyrmathgum/_lib/*", "format": "wheel"} in maturin["include"], "C library")
    cargo = (ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8")
    _check('"pyo3/abi3-py311"' in cargo, "pyo3 crate is not abi3")
    _check(not (ROOT / "python/setup.py").exists(), "setup.py is still present")


def test_wheel_workflow_has_no_publish() -> None:
    """Given wheels.yml, then maturin builds all template platforms with no publish or secret."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    _check("python -m maturin build" in text, "the maturin module does not build")
    _check("cibuildwheel" not in text, "cibuildwheel is still used")
    for platform in PLATFORMS:
        _check(platform in text, f"platform missing: {platform}")
    build_jobs = text.split("\n  publish:\n", 1)[0].split("\njobs:", 1)[1]
    forbidden = r"publish|upload\s|twine|secrets\."
    _check(not re.search(forbidden, build_jobs), "publish in the build job")
    _check("secrets." not in text, "secret in wheels.yml")
    uses = re.findall(r"uses: (\S+)", text)
    _check(all(re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", use) for use in uses), f"unpinned {uses}")


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, then it names the compiled module and the call-overhead note."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    _check("The wheel uses the compiled module" in text, "compiled module sentence")
    _check("`pyrmathgum._native_pyo3`" in text, "module name")
    _check("### Call overhead: ctypes compared with pyo3" in text, "overhead note")
    _check("OVERHEAD_TABLE" not in text, "overhead numbers are missing")
