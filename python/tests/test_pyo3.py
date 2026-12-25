# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 package python/pyo3 and its error classes (row GUM-PYTHON-PYO3-PYRMATHGUM-1).

The gate builds the module into the folder RICEMATH_GUM_PYO3_DIR and writes the output of
`cargo metadata --no-deps` at the root to `metadata.json` in the parent of that folder.
"""

from __future__ import annotations

import importlib
import json
import os
import pathlib
import re
import tomllib
from typing import TYPE_CHECKING

import pyrmathgum
import pytest
from pyrmathgum import _errors, _native

if TYPE_CHECKING:
    from types import ModuleType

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


def _check(condition: object, message: str) -> None:
    """Fail the test with `message` unless `condition` is true."""
    if not condition:
        pytest.fail(message)


def _folder() -> pathlib.Path:
    """Return the folder of the gate build, or skip when the gate did not set it."""
    folder = os.environ.get("RICEMATH_GUM_PYO3_DIR")
    if not folder:
        pytest.skip("RICEMATH_GUM_PYO3_DIR is not set (the gate sets it)")
    return pathlib.Path(folder)


def _module() -> ModuleType:
    """Import pyrmathgum._native_pyo3 from the folder of the gate build."""
    folder = str(_folder())
    if folder not in pyrmathgum.__path__:
        pyrmathgum.__path__.append(folder)
    return importlib.import_module("pyrmathgum._native_pyo3")


def _manifest(path: pathlib.Path) -> dict:
    """Read a Cargo.toml."""
    return tomllib.loads(path.read_text(encoding="utf-8"))


def _details(status: int, set_bits: int) -> tuple[_native.Detail, object]:
    """Return a ctypes detail record and a pyo3 detail record with the same values."""
    native = _module()
    c_detail = _native.Detail()
    r_detail = native.Detail()
    for detail in (c_detail, r_detail):
        for attribute, value in (("code", status), ("set", set_bits)):
            setattr(detail, attribute, value)
        for attribute, _, value in FIELDS:
            setattr(detail, attribute, value)
    c_detail.field = b"u"
    c_detail.reason = b"must be finite"
    r_detail.field = "u"
    r_detail.reason = "must be finite"
    return c_detail, r_detail


def test_pyo3_package_is_outside_the_workspace() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    metadata = _folder().parent / "metadata.json"
    packages = json.loads(metadata.read_text(encoding="utf-8"))["packages"]
    folders = [pathlib.Path(p["manifest_path"]).parent for p in packages]
    _check(PACKAGE not in folders, f"python/pyo3 is a workspace member: {folders}")
    names = {p["name"] for p in packages}
    want = {"ricemath-gum", "ricemath-gum-capi", "ricemath-gum-wasm"}
    _check(names == want, f"workspace members differ: {names}")
    exclude = _manifest(ROOT / "Cargo.toml")["workspace"]["exclude"]
    _check(exclude == ["python/pyo3"], f"root workspace exclude differs: {exclude}")


def test_pyo3_package_manifest() -> None:
    """Given python/pyo3/Cargo.toml, then cdylib, pinned pyo3 with abi3-py311, root lint tables."""
    manifest = _manifest(PACKAGE / "Cargo.toml")
    root = _manifest(ROOT / "Cargo.toml")
    _check(manifest["lib"]["crate-type"] == ["cdylib"], "crate-type is not cdylib")
    pyo3 = manifest["dependencies"]["pyo3"]
    _check(re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]), "pyo3 is not pinned")
    _check(pyo3["features"] == ["extension-module"], f"pyo3 features differ: {pyo3['features']}")
    _check(manifest["features"]["abi3"] == ["pyo3/abi3-py311"], "abi3 feature differs")
    _check(manifest["dependencies"]["ricemath-gum"]["path"] == "../..", "no path dependency")
    capi = manifest["dependencies"]["ricemath-gum-capi"]["path"]
    _check(capi == "../../capi", "no path dependency on capi")
    _check(manifest["lints"] == {"workspace": True}, "[lints] is not workspace = true")
    _check(
        manifest["workspace"]["lints"] == root["workspace"]["lints"],
        "the lint tables differ from the root tables",
    )
    _check((PACKAGE / "Cargo.lock").is_file(), "python/pyo3/Cargo.lock is missing")


def test_pyo3_no_unsafe_and_no_numpy() -> None:
    """Given the pyo3 crate sources, then no unsafe block and no numpy crate dependency."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        _check(not re.search(r"\bunsafe\b", text), f"unsafe in {path}")
    _check("numpy" not in _manifest(PACKAGE / "Cargo.toml")["dependencies"], "numpy dependency")
    lock = (PACKAGE / "Cargo.lock").read_text(encoding="utf-8")
    _check('name = "numpy"' not in lock, "numpy in Cargo.lock")


def test_pyo3_module_imports() -> None:
    """Given the built module, when import pyrmathgum._native_pyo3 runs, then it succeeds."""
    native = _module()
    _check(native.__name__ == "pyrmathgum._native_pyo3", f"module name {native.__name__}")
    _check(native.POSITION_BASE == _errors.POSITION_BASE, "POSITION_BASE differs")


def test_pyo3_error_classes_match() -> None:
    """Given _errors.py and the pyo3 module, then names, bases, fields and statuses match."""
    native = _module()
    for name in NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        _check(ours.__name__ == theirs.__name__ == name, f"name of {name}")
        bases = ([b.__name__ for b in ours.__bases__], [b.__name__ for b in theirs.__bases__])
        _check(bases[0] == bases[1], f"bases of {name}: {bases}")
        _check(ours.__doc__ == theirs.__doc__, f"document of {name}")
        _check(ours.__module__ == "pyrmathgum._native_pyo3", f"module of {name}")
        for base in ours.__bases__:
            same = (
                base in theirs.__bases__
                if base.__module__ == "builtins"
                else base is native.GumError
            )
            _check(same, f"base {base} of {name}")
    kinds = (
        {k: c.__name__ for k, c in native.KINDS.items()},
        {k: c.__name__ for k, c in _errors.KINDS.items()},
    )
    _check(kinds[0] == kinds[1], f"status numbers differ: {kinds}")
    for status in (1, 2, 3, 4, 5, 6, 99, 769, 2049):
        for set_bits in (0, 31, 5, 18):
            c_detail, r_detail = _details(status, set_bits)
            theirs = _errors.KINDS.get(status & 255, _errors.UnknownError)(status, c_detail)
            ours = native.KINDS.get(status & 255, native.UnknownError)(status, r_detail)
            where = f"status {status}, set {set_bits}"
            _check(type(ours).__name__ == type(theirs).__name__, f"class at {where}")
            _check(vars(ours) == vars(theirs), f"fields at {where}: {vars(ours)} {vars(theirs)}")
            _check(ours.args == theirs.args, f"message at {where}")


@pytest.mark.parametrize("status", [1, 2, 3, 4, 5, 6, 7, 99, 257, 769, 1026])
def test_pyo3_status_maps_to_the_same_class(status: int) -> None:
    """Given each C status, when the pyo3 module raises it, then the ctypes class name matches."""
    native = _module()
    expected = _errors.KINDS.get(status & 255, _errors.UnknownError).__name__
    with pytest.raises(native.GumError) as caught:
        native.raise_status(status)
    error = caught.value
    _check(type(error).__name__ == expected, f"status {status}: {type(error).__name__}")
    _check(error.status == status, f"status {status}: status field {error.status}")
    _check(error.kind == _native.LIB.rm_gum_error_kind(status), f"status {status}: kind")
    kind_name = _native.LIB.rm_gum_error_kind_name(status).decode()
    _check(error.kind_name == kind_name, f"status {status}: kind name {error.kind_name}")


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
def test_pyo3_rust_error_class(kind: int, position: int | None, status: int, name: str) -> None:
    """Given a core Rust error, when the module raises it, then the class of its C status."""
    native = _module()
    expected = _errors.KINDS[status & 255]
    with pytest.raises(native.GumError) as caught:
        native.raise_error(kind, position)
    error = caught.value
    _check(type(error).__name__ == expected.__name__, f"class {type(error).__name__}")
    builtin = tuple(b for b in expected.__bases__ if b.__module__ == "builtins")
    _check(isinstance(error, builtin), f"not an instance of {builtin}")
    _check(error.status == status, f"status {error.status}")
    _check(error.name == name, f"name {error.name}")
    want = (status >> 8) - 1 if status >= _errors.POSITION_BASE else None
    _check(error.position == want, f"position {error.position}")
    with pytest.raises(ValueError, match="kind must be 1, 2 or 3"):
        native.raise_error(4)
