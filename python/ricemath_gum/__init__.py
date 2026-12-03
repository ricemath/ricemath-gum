# Copyright (c) 2026 Kevin J. Rice
"""Python bindings of the C library, including summaries, Monte Carlo and budgets.

The budget accepts a compatibility `work` buffer; the C library manages that workspace.
"""

from __future__ import annotations

from ricemath_gum import _functions
from ricemath_gum._errors import (
    GumError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ricemath_gum._functions import Distribution, DistributionKind
from ricemath_gum._native import LibraryNotFoundError

globals().update(_functions.FUNCTIONS)
__version__ = _functions.__version__
__all__ = list(_functions.FUNCTIONS)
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
