# Copyright (c) 2026 Kevin J. Rice
"""The public functions of the pyo3 module against the ctypes layer.

Row GUM-PYTHON-PYO3-PYRMATHGUM-2.

The gate builds the module into the folder RICEMATH_GUM_PYO3_DIR. The functions with a Python
callback are in CALLBACKS: a continuation row adds them to the pyo3 module.
"""

from __future__ import annotations

import array
import ast
import importlib
import importlib.util
import inspect
import os
import pathlib
import subprocess
import sys
from typing import TYPE_CHECKING

import pyrmathgum
import pytest
from pyrmathgum import _functions

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]
HALF = 0.5  # the standard normal CDF at zero
CALLBACKS = frozenset(
    {
        "sample",
        "sensitivity_coefficients",
        "mixed_derivatives",
        "second_order_standard_uncertainty",
        "monte_carlo_fixed",
        "monte_carlo_fixed_correlated",
        "monte_carlo_adaptive",
        "uncertainty_budget",
    },
)
BASES = [name for name, _ in _functions.TABLE if name not in CALLBACKS]
NAMES = [f"{name}{suffix}" for name in BASES for suffix in ("", "_f32")]
# Inputs that make the core return an error: (function name, arguments).
ERRORS = (
    ("normal_quantile", (2.0,)),
    ("student_t_cdf", (0.0, -1.0)),
    ("coverage_region_factor", (2.0, 1)),
    ("type_b_rectangular", (-1.0,)),
    ("combined_standard_uncertainty", ([1.0], [1.0, 2.0])),
    ("type_a_evaluation", ([1.0],)),
    ("mc_summary", ([1.0, 2.0, 3.0], 2.0)),
    ("output_correlation", ([1.0, 2.0], 2, [0.0])),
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


def _error(function: Callable[..., object], args: tuple) -> BaseException:
    """Return the exception that `function(*args)` raises."""
    try:
        function(*[list(a) if isinstance(a, list) else a for a in args])
    except (ValueError, TypeError, ArithmeticError) as error:
        return error
    pytest.fail(f"{function.__name__}{args} raised nothing")


def test_same_public_names() -> None:
    """Each public function of the ctypes layer (without a callback) is in the pyo3 module."""
    native = _module()
    missing = [name for name in NAMES if not callable(getattr(native, name, None))]
    _check(not missing, f"missing in the pyo3 module: {missing}")
    pending = [f"{n}{s}" for n in sorted(CALLBACKS) for s in ("", "_f32")]
    _check(
        all(n in _functions.FUNCTIONS for n in pending),
        "CALLBACKS names a non-public name",
    )


def test_same_signatures() -> None:
    """The parameter names, order and defaults are those of the ctypes layer."""
    native = _module()
    for name in NAMES:
        ours = inspect.signature(_functions.FUNCTIONS[name]).parameters
        theirs = inspect.signature(getattr(native, name)).parameters
        _check(list(ours) == list(theirs), f"{name}: {list(ours)} != {list(theirs)}")
        for p, q in zip(ours.values(), theirs.values(), strict=True):
            _check(p.default == q.default, f"{name}.{p.name}: default differs")
            _check(
                q.kind is inspect.Parameter.POSITIONAL_OR_KEYWORD,
                f"{name}.{p.name}: kind",
            )


def test_f64_and_f32_forms() -> None:
    """Each function has an f64 form and an `_f32` form with the same parameters."""
    native = _module()
    for name in BASES:
        wide, narrow = getattr(native, name), getattr(native, f"{name}_f32")
        same = list(inspect.signature(wide).parameters) == list(
            inspect.signature(narrow).parameters,
        )
        _check(same, f"{name}: the f64 and f32 parameters differ")
    _check(native.normal_cdf(0.0) == HALF, "normal_cdf(0) is not 0.5")
    third = native.normal_cdf_f32(0.43)
    _check(third == array.array("f", [third])[0], "normal_cdf_f32 is not an f32 value")


@pytest.mark.parametrize(("name", "args"), ERRORS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_same_error_classes(name: str, args: tuple, suffix: str) -> None:
    """An input that makes the ctypes layer raise a class makes pyo3 raise the same class."""
    native = _module()
    ours = _error(_functions.FUNCTIONS[name + suffix], args)
    theirs = _error(getattr(native, name + suffix), args)
    _check(
        type(ours).__name__ == type(theirs).__name__,
        f"{name}: {ours!r} != {theirs!r}",
    )
    _check(isinstance(theirs, native.GumError), f"{name}: not a GumError: {theirs!r}")
    _check(ours.kind == theirs.kind, f"{name}: kind {ours.kind} != {theirs.kind}")


def test_buffer_protocol_inputs() -> None:
    """array.array, bytes and memoryview inputs go through the buffer protocol."""
    native = _module()
    c, u = [1.0, 2.0], [0.5, 0.25]
    expected = _functions.FUNCTIONS["combined_standard_uncertainty"](c, u)
    wide = array.array("d", c), array.array("d", u)
    for x, y in (
        wide,
        (wide[0].tobytes(), wide[1].tobytes()),
        tuple(map(memoryview, wide)),
    ):
        _check(
            native.combined_standard_uncertainty(x, y) == expected,
            f"{type(x)} differs",
        )
    narrow = _functions.FUNCTIONS["combined_standard_uncertainty_f32"](c, u)
    got = native.combined_standard_uncertainty_f32(
        array.array("f", c),
        array.array("f", u).tobytes(),
    )
    _check(got == narrow, "the f32 buffer result differs")


def test_output_slices_are_written() -> None:
    """An output list and an output array get the values that the ctypes layer writes."""
    native = _module()
    expected = [0.0] * 4
    _functions.FUNCTIONS["output_correlation"]([1.0, 0.5, 0.5, 4.0], 2, expected)
    for out in ([0.0] * 4, array.array("d", [0.0] * 4)):
        native.output_correlation(array.array("d", [1.0, 0.5, 0.5, 4.0]), 2, out)
        _check(list(out) == expected, f"{type(out)}: {list(out)} != {expected}")


@pytest.mark.parametrize(
    ("mode", "expected"),
    [
        ("present", "_native_pyo3 _functions pyrmathgum._native_pyo3\ncaught"),
        ("blocked", "_functions _functions pyrmathgum._errors\ncaught"),
    ],
)
def test_import_switch(mode: str, expected: str) -> None:
    """pyo3 is used when present; the ctypes layer is used when it is blocked."""
    library = next(_folder().glob("_native_pyo3*"))
    env = {
        **os.environ,
        "PYTHONPATH": str(ROOT / "python"),
        "PYTHONDONTWRITEBYTECODE": "1",
        "PYO3_LIBRARY": str(library),
        "PYO3_MODE": mode,
    }
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            """
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location("pyrmathgum._native_pyo3", os.environ["PYO3_LIBRARY"])
if os.environ["PYO3_MODE"] == "present":
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    sys.modules["pyrmathgum._native_pyo3"] = module
else:
    sys.modules["pyrmathgum._native_pyo3"] = None
import pyrmathgum
from pyrmathgum import _errors
for name in pyrmathgum.ERRORS:
    if getattr(pyrmathgum, name).__doc__ != getattr(_errors, name).__doc__:
        raise SystemExit("exception documentation differs")
tail = [f.__module__.rsplit(".", 1)[-1] for f in (pyrmathgum.normal_cdf, pyrmathgum.sample)]
print(*tail, pyrmathgum.InvalidInputError.__module__)
try:
    pyrmathgum.mc_summary([1.0, 2.0], 2.0)
except pyrmathgum.InvalidInputError:
    print("caught")
""",
        ],
        capture_output=True,
        text=True,
        env=env,
        check=False,
        timeout=50,
    )
    _check(done.stdout.strip() == expected, f"{mode}: {done.stdout!r} {done.stderr!r}")


def test_stubs_match() -> None:
    """Each public function of the pyo3 module has a stub with the same parameters."""
    native = _module()
    tree = ast.parse(
        (ROOT / "python" / "pyrmathgum" / "__init__.pyi").read_text(encoding="utf-8"),
    )
    stubs = {
        f.name: [a.arg for a in f.args.args] for f in tree.body if isinstance(f, ast.FunctionDef)
    }
    for name in NAMES:
        params = list(inspect.signature(getattr(native, name)).parameters)
        _check(stubs.get(name) == params, f"{name}: stub {stubs.get(name)} != {params}")
