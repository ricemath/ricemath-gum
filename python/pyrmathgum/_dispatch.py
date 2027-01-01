# Copyright (c) 2026 Kevin J. Rice
"""Select number forms while retaining the existing backend for plain calls."""

from __future__ import annotations

import ctypes
import inspect
import math
import sys
from fractions import Fraction
from functools import wraps
from typing import TYPE_CHECKING

from pyrmathgum import _errors, _native
from pyrmathgum._number_forms import FORMS

if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import SupportsFloat, SupportsIndex


class _Ratio(ctypes.Structure):
    """The scalar exact-input C ABI."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> bool:
    """Recognize numpy scalars only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked_float(value: SupportsFloat | SupportsIndex) -> float:
    """Reject integers whose conversion would discard bits."""
    result = float(value)
    if isinstance(value, int) and (not math.isfinite(result) or int(result) != value):
        msg = "integer is not exactly representable in f64"
        raise ValueError(msg)
    return result


def _ratio(value: int | Fraction) -> _Ratio:
    """Keep exact inputs inside the signed 64-bit C ABI."""
    fraction = Fraction(value)
    if not -(1 << 63) <= fraction.numerator < 1 << 63 or not 0 < fraction.denominator < 1 << 63:
        msg = "ratio numerator or denominator does not fit int64"
        raise OverflowError(msg)
    return _Ratio(fraction.numerator, fraction.denominator)


def _exact_call(
    name: str,
    values: tuple,
    scalar: tuple[str, ...],
    mode: str,
    *,
    parameters: tuple[str, ...],
) -> object:
    """Call the generated ratio C entry point and preserve exact results."""
    function = getattr(_native.LIB, f"rm_gum_{name}_ratio")
    types = [_Ratio if p in scalar else ctypes.c_uint32 for p in parameters]
    count = FORMS[name][3]
    result = _Ratio if mode == "exact" else ctypes.c_double
    function.argtypes = [*types, ctypes.POINTER(result), ctypes.POINTER(_native.Detail)]
    function.restype = ctypes.c_int32
    args = [_ratio(v) if p in scalar else v for p, v in zip(parameters, values, strict=True)]
    out, detail = (result * count)(), _native.Detail()
    _errors.check(function(*args, out, ctypes.byref(detail)), detail)
    if mode == "exact":
        return Fraction(out[0].num, out[0].den)
    return out[0] if count == 1 else tuple(out)


def _wrapper(name: str, plain: Callable, narrow: Callable) -> Callable:
    """Build one wrapper from generated metadata and the original signature."""
    scalar, arrays, mode, _count = FORMS[name]
    signature = inspect.signature(plain)
    parameters = tuple(signature.parameters)

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        inputs = [bound.arguments[p] for p in scalar if bound.arguments[p] is not None]
        inputs.extend(v for p in arrays for v in bound.arguments[p])
        if any(isinstance(v, bool) for v in inputs):
            msg = "bool is not a real number input"
            raise TypeError(msg)
        if inputs and all(_is_float32(v) for v in inputs):
            return narrow(*bound.args, **bound.kwargs)
        if (
            mode != "-"
            and inputs
            and all(bound.arguments[p] is not None for p in scalar)
            and all(isinstance(v, (int, Fraction)) for v in inputs)
        ):
            return _exact_call(name, bound.args, scalar, mode, parameters=parameters)
        if any(isinstance(v, (int, Fraction)) for v in inputs):
            for p in scalar:
                if bound.arguments[p] is not None:
                    bound.arguments[p] = _checked_float(bound.arguments[p])
            for p in arrays:
                bound.arguments[p] = [_checked_float(v) for v in bound.arguments[p]]
        return plain(*bound.args, **bound.kwargs)

    return call


def _install(public: dict[str, Callable]) -> None:
    """Wrap existing plain exports without adding public suffix names."""
    for name in FORMS:
        if name in public and name + "_f32" in public:
            public[name] = _wrapper(name, public[name], public[name + "_f32"])
