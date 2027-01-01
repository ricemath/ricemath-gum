# Copyright (c) 2026 Kevin J. Rice
"""Python bindings of the C library, including summaries, Monte Carlo and budgets.

The budget accepts a compatibility `work` buffer; the C library manages that workspace.

When the pyo3 module `pyrmathgum._native_pyo3` is present, each public function that it has comes
from it through number-type dispatch; the other functions come from the ctypes layer. The error
classes then come from the pyo3 module, and the ctypes layer raises the same classes.
"""

from __future__ import annotations

import importlib

from pyrmathgum import _conformity, _errors, _functions
from pyrmathgum._dispatch import _install
from pyrmathgum._functions import Distribution, DistributionKind
from pyrmathgum._native import LibraryNotFoundError

ERRORS = (
    "GumError",
    "InvalidInputError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)


def _pyo3() -> object | None:
    """Return the pyo3 module, or None when it is not present (or is blocked)."""
    try:
        return importlib.import_module("pyrmathgum._native_pyo3")
    except ImportError:
        return None


_native_pyo3 = _pyo3()
_backend = "pyo3" if _native_pyo3 is not None else "ctypes"
_public = dict(_functions.FUNCTIONS)
_public.update(_conformity.FUNCTIONS)
_classes = {name: getattr(_errors, name) for name in ERRORS}
if _native_pyo3 is not None:
    _public.update(
        {name: getattr(_native_pyo3, name) for name in _public if hasattr(_native_pyo3, name)},
    )
    _classes = {name: getattr(_native_pyo3, name) for name in ERRORS}
    for _name, _class in _classes.items():
        _class.__doc__ = getattr(_errors, _name).__doc__
    # The ctypes layer raises the pyo3 classes, so that one `except` catches both layers.
    _errors.KINDS = {kind: _classes[cls.__name__] for kind, cls in _errors.KINDS.items()}
    _errors.UnknownError = _classes["UnknownError"]

_install(_public)
globals().update(_public)
globals().update(_classes)
__version__ = _functions.__version__
__all__ = list(_public)
__all__ += [
    "Distribution",
    "DistributionKind",
    "GumError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
