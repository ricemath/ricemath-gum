# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 package python/pyo3 and its error classes (row GUM-PYTHON-PYO3-PYRMGUM-1).

The gate builds the module and names its folder in RICEMATH_GUM_PYO3_DIR.
"""

from __future__ import annotations

import importlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import tomllib
from types import ModuleType

import pytest

import pyrmgum
from pyrmgum import _errors, _native

ROOT = pathlib.Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
NAMES = (
    "GumError",
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
FIELDS = (
    ("expected", 1, 3),
    ("found", 2, 5),
    ("index", 4, 7),
    ("expected_value", 8, 1.5),
    ("found_value", 16, -2.5),
)


def _module() -> ModuleType:
    """Import pyrmgum._native_pyo3 from the folder of the gate build."""
    folder = os.environ.get("RICEMATH_GUM_PYO3_DIR")
    if not folder:
        pytest.skip("RICEMATH_GUM_PYO3_DIR is not set (the gate sets it)")
    if folder not in pyrmgum.__path__:
        pyrmgum.__path__.append(folder)
    return importlib.import_module("pyrmgum._native_pyo3")


def _details(status: int, set_bits: int) -> tuple[_native.Detail, object]:
    """Return a ctypes detail record and a pyo3 detail record with the same values."""
    native = _module()
    c_detail = _native.Detail()
    r_detail = native.Detail()
    for detail in (c_detail, r_detail):
        detail.code = status
        detail.set = set_bits
        for attribute, _, value in FIELDS:
            setattr(detail, attribute, value)
    c_detail.field = b"u"
    c_detail.reason = b"must be finite"
    r_detail.field = "u"
    r_detail.reason = "must be finite"
    return c_detail, r_detail


def test_pyo3_package_is_outside_the_workspace() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    cargo = shutil.which("cargo")
    assert cargo is not None
    out = subprocess.run(
        [cargo, "metadata", "--offline", "--format-version", "1", "--no-deps"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=50,
    ).stdout
    members = json.loads(out)["packages"]
    paths = [pathlib.Path(p["manifest_path"]).parent for p in members]
    assert PACKAGE not in paths
    assert {p["name"] for p in members} == {
        "ricemath-gum",
        "ricemath-gum-capi",
        "ricemath-gum-wasm",
    }
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert root["workspace"]["exclude"] == ["python/pyo3"]


def test_pyo3_package_manifest() -> None:
    """Given python/pyo3/Cargo.toml, then cdylib, pinned pyo3 with abi3-py311, root lint tables."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert manifest["dependencies"]["ricemath-gum"]["path"] == "../.."
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert (PACKAGE / "Cargo.lock").is_file()


def test_pyo3_no_unsafe_and_no_numpy() -> None:
    """Given the pyo3 crate sources, then no unsafe block and no numpy crate dependency."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        assert not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert "numpy" not in manifest["dependencies"]
    lock = (PACKAGE / "Cargo.lock").read_text(encoding="utf-8")
    assert 'name = "numpy"' not in lock


def test_pyo3_module_imports() -> None:
    """Given the built module, when import pyrmgum._native_pyo3 runs, then it succeeds."""
    native = _module()
    assert native.__name__ == "pyrmgum._native_pyo3"
    assert native.POSITION_BASE == _errors.POSITION_BASE


def test_pyo3_error_classes_match() -> None:
    """Given _errors.py and the pyo3 module, then names, bases, fields and statuses match."""
    native = _module()
    for name in NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__ == name
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert ours.__doc__ == theirs.__doc__
        assert ours.__module__ == "pyrmgum._native_pyo3"
        for base in ours.__bases__:
            if base.__module__ == "builtins":
                assert base in theirs.__bases__
            else:
                assert base is native.GumError
    assert {k: c.__name__ for k, c in native.KINDS.items()} == {
        k: c.__name__ for k, c in _errors.KINDS.items()
    }
    for status in (1, 2, 3, 4, 5, 6, 99, 769, 2049):
        for set_bits in (0, 31, 5, 18):
            c_detail, r_detail = _details(status, set_bits)
            theirs = _errors.KINDS.get(status & 255, _errors.UnknownError)(status, c_detail)
            ours = native.KINDS.get(status & 255, native.UnknownError)(status, r_detail)
            assert type(ours).__name__ == type(theirs).__name__
            assert vars(ours) == vars(theirs)
            assert str(ours) == str(theirs)
            assert ours.args == theirs.args


@pytest.mark.parametrize("status", [1, 2, 3, 4, 5, 6, 7, 99, 257, 769, 1026])
def test_pyo3_status_maps_to_the_same_class(status: int) -> None:
    """Given each C status, when the pyo3 module raises it, then the ctypes class name matches."""
    native = _module()
    expected = _errors.KINDS.get(status & 255, _errors.UnknownError).__name__
    with pytest.raises(native.GumError) as caught:
        native.raise_status(status)
    assert type(caught.value).__name__ == expected
    assert caught.value.status == status
    assert caught.value.kind == _native.LIB.rm_gum_error_kind(status)
    assert caught.value.kind_name == _native.LIB.rm_gum_error_kind_name(status).decode()


@pytest.mark.parametrize(
    ("kind", "position", "status", "name"),
    [
        (1, 0, 257, "c"),
        (1, 2, 769, "r"),
        (1, None, 1, "other"),
        (2, None, 2, ""),
        (3, None, 3, ""),
    ],
)
def test_pyo3_rust_error_maps_to_the_same_class(
    kind: int, position: int | None, status: int, name: str
) -> None:
    """Given a core Rust error, when the module raises it, then the class of its C status."""
    native = _module()
    expected = _errors.KINDS[status & 255]
    with pytest.raises(native.GumError) as caught:
        native.raise_error(kind, position)
    error = caught.value
    assert type(error).__name__ == expected.__name__
    assert isinstance(error, tuple(b for b in expected.__bases__ if b.__module__ == "builtins"))
    assert error.status == status
    assert error.name == name
    want = (status >> 8) - 1 if status >= _errors.POSITION_BASE else None
    assert error.position == want
    with pytest.raises(ValueError, match="kind must be 1, 2 or 3"):
        native.raise_error(4)
