# Copyright (c) 2026 Kevin J. Rice
"""Errors of the C library: one class per status kind."""

from __future__ import annotations

from ricemath_gum import _native

POSITION_BASE = 256
_FIELDS = (
    ("expected", 1, "expected"),
    ("found", 2, "found"),
    ("index", 4, "index"),
    ("expected_value", 8, "expected_value"),
    ("found_value", 16, "found_value"),
)


class GumError(Exception):
    """Base class: a status code and its detail record."""

    def __init__(self, status: int, detail: _native.Detail) -> None:
        """Copy the fields of the C `detail`; a number field is None when `set` does not mark it."""
        self.status = status
        self.kind = _native.LIB.rm_gum_error_kind(status)
        self.kind_name = _native.LIB.rm_gum_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= POSITION_BASE else None
        for attribute, bit, field in _FIELDS:
            setattr(self, attribute, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(GumError, ValueError):
    """The input is invalid (kind 1)."""


class NoValueError(GumError, ArithmeticError):
    """The function has no value (kind 2)."""


class NoConvergenceError(GumError, ArithmeticError):
    """An iteration did not converge (kind 3)."""


class NullPointerError(GumError, ValueError):
    """A required pointer is null (kind 4)."""


class PanicError(GumError, ArithmeticError):
    """A panic was caught (kind 5)."""


class UnknownError(GumError, ArithmeticError):
    """An error variant unknown to this version (kind 6)."""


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
