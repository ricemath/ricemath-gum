# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import enum
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from ricemath_gum import _native
from ricemath_gum._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, MutableSequence, Sequence


class DistributionKind(enum.IntEnum):
    """Distribution tags of the C library (`RM_GUM_DIST_*`)."""

    NORMAL = 0
    RECTANGULAR = 1
    TRIANGULAR = 2
    ARCSINE = 3
    STUDENT_T = 4


@dataclass(frozen=True)
class Distribution:
    """A distribution for `sample`: the meaning of a, b and c depends on the kind."""

    kind: DistributionKind
    a: float = 0.0
    b: float = 0.0
    c: float = 0.0


# Name and parameter names in C order. `out` and `c` are lists that the call overwrites on
# success. A Taylor model takes the flat list of dual pairs (width 2) or jet blocks (width 10)
# and returns (value, nonconstant output coefficients).
TABLE = (
    ("normal_cdf", "z"),
    ("normal_quantile", "p"),
    ("student_t_cdf", "t nu"),
    ("student_t_quantile", "p nu"),
    ("coverage_factor", "p nu"),
    ("expanded_uncertainty", "u_c p nu"),
    ("coverage_probability", "k nu"),
    ("combined_standard_uncertainty", "c u"),
    ("combined_standard_uncertainty_correlated", "c u r"),
    ("combined_standard_uncertainty_covariance", "c v"),
    ("uniform_open", "bits"),
    ("sample", "distribution rng"),
    ("sensitivity_coefficients", "model x c"),
    ("mixed_derivatives", "model x i j"),
    ("coverage_factor_trapezoidal", "p beta"),
    ("coverage_probability_trapezoidal", "k beta"),
    ("coverage_factor_arcsine", "p"),
    ("coverage_region_probability", "k m"),
    ("coverage_region_factor", "p m"),
    ("output_covariance", "c m v out"),
    ("output_correlation", "u_y m out"),
    ("second_order_standard_uncertainty", "model x u"),
)
KINDS = {name: (kinds, result) for name, kinds, result in _native.PROTOTYPES}


def _taylor(model: Callable[..., object], width: int, errors: list[BaseException]) -> Callable:
    def call(x: Sequence[float], n: int, _context: object, out: MutableSequence[float]) -> float:
        try:
            value, coefficients = model(list(x[: n * width]))
            for i, v in enumerate(coefficients):
                out[i] = v
            return float(value)
        except (ArithmeticError, LookupError, TypeError, ValueError, AttributeError) as error:
            errors.append(error)
            return 0.0

    return call


def _call(name: str, suffix: str, args: tuple[object, ...]) -> object:
    kinds, result = KINDS[name]
    real = ctypes.c_float if suffix else ctypes.c_double
    function = getattr(_native.LIB, f"rm_gum_{name}{suffix}")
    cargs: list[Any] = []
    outs: list[tuple[list[float], Any]] = []
    errors: list[BaseException] = []
    for kind, value in zip(kinds, args, strict=True):
        if kind in "ao":
            buffer = (real * len(value))(*value)
            cargs += [buffer, len(value)]
            outs += [(value, buffer)] if kind == "o" else []
        elif kind == "d":
            record = (_native.DistributionF32 if suffix else _native.Distribution)(
                value.a,
                value.b,
                value.c,
                int(value.kind),
            )
            cargs.append(ctypes.byref(record))
        elif kind == "r":
            cargs += [_native.RANDOM(lambda _c, v=value: v()), None]
        elif kind == "f":
            width = 2 if name == "sensitivity_coefficients" else 10
            cargs += [_native.taylor(real)(_taylor(value, width, errors)), None]
        else:
            cargs.append(value)
    out = {"x": real, "u": ctypes.c_uint32, "t": real * 10}[result]()
    detail = _native.Detail()
    code = function(*cargs, out if result == "t" else ctypes.byref(out), ctypes.byref(detail))
    if errors:
        raise errors[0]
    check(code, detail)
    for value, buffer in outs:
        value[:] = buffer
    return tuple(out) if result == "t" else out.value


def _make(name: str, params: str, suffix: str) -> Callable[..., object]:
    names = params.split()
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in names],
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        return _call(name, suffix, bound.args)

    function.__name__ = function.__qualname__ = name + suffix
    function.__doc__ = f"Call `rm_gum_{name}{suffix}` of the C library; see docs/c-api.md."
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


FUNCTIONS = {
    f"{name}{suffix}": _make(name, params, suffix)
    for name, params in TABLE
    for suffix in ("", "_f32")
}
__version__ = _native.LIB.rm_gum_version().decode()
