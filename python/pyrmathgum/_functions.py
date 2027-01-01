# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import enum
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any, cast

from pyrmathgum import _contracts, _native
from pyrmathgum._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, MutableSequence, Sequence


class DistributionKind(enum.IntEnum):
    """Distribution tags of the C library (`RM_GUM_DIST_*`).

    Binding contract: kind/tags dimensionless, a/b/c in input units except Student t c (degrees of freedom). Tags 0..4: normal finite mean/nonnegative deviation; rectangular/arcsine lower < upper; triangular lower <= mode <= upper, lower < upper; Student t finite mean, scale >= 0, nu > 0. Construction stores values; sample validates fields in declaration order before drawing. Distribution is immutable; rng state advances during sampling.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """

    NORMAL = 0
    RECTANGULAR = 1
    TRIANGULAR = 2
    ARCSINE = 3
    STUDENT_T = 4


@dataclass(frozen=True)
class Distribution:
    """A distribution for `sample`: the meaning of a, b and c depends on the kind.

    Binding contract: kind/tags dimensionless, a/b/c in input units except Student t c (degrees of freedom). Tags 0..4: normal finite mean/nonnegative deviation; rectangular/arcsine lower < upper; triangular lower <= mode <= upper, lower < upper; Student t finite mean, scale >= 0, nu > 0. Construction stores values; sample validates fields in declaration order before drawing. Distribution is immutable; rng state advances during sampling.
    Citation: project-defined ctypes ABI; source: capi/src/lib.rs and this declaration; locator: declaration; read: direct.
    Precision: Python numbers transport C double/float; integer tags and error metadata are exact.
    Example: python/examples/sverif_examples.py (both precisions, callbacks, buffers and errors).
    """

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
EXTRA = (
    ("type_a_evaluation", "values", "a", "4"),
    ("type_a_covariance_of_means", "x y", "aa", "x"),
    ("type_a_correlation", "x y", "aa", "x"),
    ("mc_summary", "values p", "ox", "s"),
    ("gum_validation", "y u_expanded low high u_mc significant_digits", "xxxxxm", "4"),
    ("mc_multivariate_summary", "values m estimate covariance", "anoo", "u"),
    ("mc_coverage_region_factor", "values m estimate covariance p work", "anaaxo", "x"),
    ("monte_carlo_fixed", "model inputs rng p x values", "qgrxoo", "s"),
    ("monte_carlo_fixed_correlated", "model mean v rng p work values", "qaarxoo", "s"),
    (
        "monte_carlo_adaptive",
        "model inputs rng p significant_digits x values",
        "qgrxmoo",
        "h",
    ),
    ("effective_degrees_of_freedom", "c u nu", "aaa", "x"),
    ("type_b_degrees_of_freedom", "relative_uncertainty", "x", "x"),
    ("type_b_rectangular", "half_width", "x", "x"),
    ("type_b_triangular", "half_width", "x", "x"),
    ("type_b_arcsine", "half_width", "x", "x"),
    ("type_b_trapezoidal", "half_width beta", "xx", "x"),
    ("type_b_curvilinear_trapezoidal", "half_width d", "xx", "x"),
    ("uncertainty_budget", "model x u nu r p work c", "faaaaxwo", "5"),
    ("uncertainty_contributions", "c u out", "aao", "x"),
    ("contribution_shares", "c u out", "aao", "x"),
    ("relative_uncertainty_power_model", "p x u", "aaa", "x"),
)
TABLE += tuple((name, params) for name, params, _, _ in EXTRA)
KINDS = {name: (kinds, result) for name, kinds, result in _native.PROTOTYPES}
KINDS.update({name: (kinds, result) for name, _, kinds, result in EXTRA})


def _records(real: type[ctypes.c_double | ctypes.c_float]) -> tuple[type, type]:
    summary = real * 6

    class Adaptive(ctypes.Structure):
        _fields_ = [
            ("summary", summary),
            ("trials", ctypes.c_uint64),
            ("batches", ctypes.c_uint64),
            ("numerical_tolerance", real),
        ]

    return summary, Adaptive


RECORDS = {real: _records(real) for real in (ctypes.c_double, ctypes.c_float)}


def _model(real: type) -> type:
    return ctypes.CFUNCTYPE(
        real, ctypes.POINTER(real), ctypes.c_size_t, ctypes.c_void_p
    )


for _name, _, _kinds, _result_kind in EXTRA:
    for _suffix, _real in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
        _types = {
            "g": [
                ctypes.POINTER(
                    _native.DistributionF32 if _suffix else _native.Distribution
                ),
                ctypes.c_size_t,
            ],
            "q": [_model(_real), ctypes.c_void_p],
            "w": [],
        }
        _args = []
        for _kind in _kinds:
            _args += (
                _types[_kind]
                if _kind in _types
                else _native.argtypes(_kind, "x", _real)[:-2]
            )
        _out = (
            RECORDS[_real][0 if _result_kind == "s" else 1]
            if _result_kind in "sh"
            else _real
        )
        _args += [
            ctypes.POINTER(ctypes.c_uint32)
            if _result_kind == "u"
            else ctypes.POINTER(_out),
            ctypes.POINTER(_native.Detail),
        ]
        _function = getattr(_native.LIB, f"rm_gum_{_name}{_suffix}")
        _function.argtypes, _function.restype = _args, ctypes.c_int32


def _taylor(
    model: Callable[..., tuple[float, Sequence[float]]],
    width: int,
    errors: list[BaseException],
) -> Callable:
    def call(
        x: Sequence[float], n: int, _context: object, out: MutableSequence[float]
    ) -> float:
        try:
            value, coefficients = model(list(x[: n * width]))
            for i, v in enumerate(coefficients):
                out[i] = v
        except (
            ArithmeticError,
            LookupError,
            TypeError,
            ValueError,
            AttributeError,
        ) as error:
            errors.append(error)
            return 0.0
        else:
            return value

    return call


def _plain(model: Callable, errors: list[BaseException]) -> Callable:
    def call(x: Sequence[float], n: int, _context: object) -> float:
        try:
            return float(model(list(x[:n])))
        except (
            ArithmeticError,
            LookupError,
            TypeError,
            ValueError,
            AttributeError,
        ) as error:
            errors.append(error)
            return 0.0

    return call


def _result(out: object, result: str) -> object:
    # The result tag determines the fields of the dynamically created ctypes record.
    record = cast("Any", out)
    if result == "h":
        return (
            *record.summary,
            record.trials,
            record.batches,
            record.numerical_tolerance,
        )
    return tuple(record) if result in "st45" else record.value


def _arguments(
    name: str,
    suffix: str,
    args: tuple[Any, ...],
    errors: list[BaseException],
) -> tuple[list[Any], list[tuple[list[float], Any]]]:
    kinds, _ = KINDS[name]
    real = ctypes.c_float if suffix else ctypes.c_double
    cargs: list[Any] = []
    outs: list[tuple[list[float], Any]] = []
    for kind, value in zip(kinds, args, strict=True):
        if kind == "w":
            continue  # The C budget manages its derivative workspace internally.
        if kind in "ao":
            buffer = (real * len(value))(*value)
            cargs += [buffer, len(value)]
            outs += [(value, buffer)] if kind == "o" else []
        elif kind == "q":
            cargs += [_model(real)(_plain(value, errors)), None]
        elif kind in "dg":
            record_type = _native.DistributionF32 if suffix else _native.Distribution
            records = [
                record_type(d.a, d.b, d.c, int(d.kind))
                for d in ([value] if kind == "d" else value)
            ]
            cargs += [(record_type * len(records))(*records)]
            cargs += [len(records)] if kind == "g" else []
        elif kind == "r":
            cargs += [_native.RANDOM(lambda _c, v=value: v()), None]
        elif kind == "f":
            width = (
                2 if name in ("sensitivity_coefficients", "uncertainty_budget") else 10
            )
            cargs += [_native.taylor(real)(_taylor(value, width, errors)), None]
        else:
            cargs.append(value)
    return cargs, outs


def _call(name: str, suffix: str, args: tuple[object, ...]) -> object:
    _, result = KINDS[name]
    real = ctypes.c_float if suffix else ctypes.c_double
    function = getattr(_native.LIB, f"rm_gum_{name}{suffix}")
    errors: list[BaseException] = []
    cargs, outs = _arguments(name, suffix, args, errors)
    out = {
        "x": real,
        "u": ctypes.c_uint32,
        "t": real * 10,
        "4": real * 4,
        "5": real * 5,
        "s": RECORDS[real][0],
        "h": RECORDS[real][1],
    }[result]()
    detail = _native.Detail()
    code = function(
        *cargs, out if result in "t45" else ctypes.byref(out), ctypes.byref(detail)
    )
    if errors:
        raise errors[0]
    check(code, detail)
    for value, buffer in outs:
        value[:] = buffer
    return _result(out, result)


def _make(name: str, params: str, suffix: str) -> Callable[..., object]:
    names = params.split()
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in names],
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        return _call(name, suffix, bound.args)

    function.__name__ = function.__qualname__ = name + suffix
    function.__doc__ = (
        f"Call `rm_gum_{name}{suffix}` of the C library; see docs/c-api.md.\n"
        + _contracts.DOCS.get(name, "")
    )
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


FUNCTIONS = {
    f"{name}{suffix}": _make(name, params, suffix)
    for name, params in TABLE
    for suffix in ("", "_f32")
}
__version__ = _native.LIB.rm_gum_version().decode()
