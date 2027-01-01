# Copyright (c) 2026 Kevin J. Rice
"""Errors of the C library: one class per status kind."""

from __future__ import annotations

from pyrmathgum import _native

POSITION_BASE = 256
_FIELDS = (
    ("expected", 1, "expected"),
    ("found", 2, "found"),
    ("index", 4, "index"),
    ("expected_value", 8, "expected_value"),
    ("found_value", 16, "found_value"),
)


class GumError(Exception):
    """Base class: a status code and its detail record.

    Binding contract: status/kind/position/counts/index dimensionless; name/reason/kind_name text; expected_value/found_value follow the input unit, absent numeric fields are None. Construct from encoded status and Detail; copies detail, changes no caller buffer. InvalidInputError is kind 1, NoValueError 2, NoConvergenceError 3, NullPointerError 4, PanicError 5, UnknownError 6. Library calls raise the matching class.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """

    def __init__(self, status: int, detail: _native.Detail) -> None:
        """Copy the fields of the C `detail`; a number field is None when `set` does not mark it."""
        self.status = status
        self.kind = _native.LIB.rm_gum_error_kind(status)
        self.kind_name = _native.LIB.rm_gum_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= POSITION_BASE else None
        for attribute, bit, field in _FIELDS:
            setattr(
                self, attribute, getattr(detail, field) if detail.set & bit else None
            )
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(GumError, ValueError):
    """The input is invalid (kind 1).

    Binding contract: status/kind/position/counts/index dimensionless; name/reason/kind_name text; expected_value/found_value follow the input unit, absent numeric fields are None. Construct from encoded status and Detail; copies detail, changes no caller buffer. InvalidInputError is kind 1, NoValueError 2, NoConvergenceError 3, NullPointerError 4, PanicError 5, UnknownError 6. Library calls raise the matching class.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """


class NoValueError(GumError, ArithmeticError):
    """The function has no value (kind 2).

    Binding contract: status/kind/position/counts/index dimensionless; name/reason/kind_name text; expected_value/found_value follow the input unit, absent numeric fields are None. Construct from encoded status and Detail; copies detail, changes no caller buffer. InvalidInputError is kind 1, NoValueError 2, NoConvergenceError 3, NullPointerError 4, PanicError 5, UnknownError 6. Library calls raise the matching class.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """


class NoConvergenceError(GumError, ArithmeticError):
    """An iteration did not converge (kind 3).

    Binding contract: status/kind/position/counts/index dimensionless; name/reason/kind_name text; expected_value/found_value follow the input unit, absent numeric fields are None. Construct from encoded status and Detail; copies detail, changes no caller buffer. InvalidInputError is kind 1, NoValueError 2, NoConvergenceError 3, NullPointerError 4, PanicError 5, UnknownError 6. Library calls raise the matching class.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """


class NullPointerError(GumError, ValueError):
    """A required pointer is null (kind 4).

    Binding contract: status/kind/position/counts/index dimensionless; name/reason/kind_name text; expected_value/found_value follow the input unit, absent numeric fields are None. Construct from encoded status and Detail; copies detail, changes no caller buffer. InvalidInputError is kind 1, NoValueError 2, NoConvergenceError 3, NullPointerError 4, PanicError 5, UnknownError 6. Library calls raise the matching class.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """


class PanicError(GumError, ArithmeticError):
    """A panic was caught (kind 5).

    Binding contract: status/kind/position/counts/index dimensionless; name/reason/kind_name text; expected_value/found_value follow the input unit, absent numeric fields are None. Construct from encoded status and Detail; copies detail, changes no caller buffer. InvalidInputError is kind 1, NoValueError 2, NoConvergenceError 3, NullPointerError 4, PanicError 5, UnknownError 6. Library calls raise the matching class.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """


class UnknownError(GumError, ArithmeticError):
    """An error variant unknown to this version (kind 6).

    Binding contract: status/kind/position/counts/index dimensionless; name/reason/kind_name text; expected_value/found_value follow the input unit, absent numeric fields are None. Construct from encoded status and Detail; copies detail, changes no caller buffer. InvalidInputError is kind 1, NoValueError 2, NoConvergenceError 3, NullPointerError 4, PanicError 5, UnknownError 6. Library calls raise the matching class.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """


KINDS = {
    1: InvalidInputError,
    2: NoValueError,
    3: NoConvergenceError,
    4: NullPointerError,
    5: PanicError,
}


def check(code: int, detail: _native.Detail) -> None:
    """Raise the error class of `code` unless it is zero."""
    if code:
        raise KINDS.get(code & 255, UnknownError)(code, detail)
