# Copyright (c) 2026 Kevin J. Rice
"""Conformity decisions and laboratory comparison scores over the C library.

An absent tolerance limit is None (it goes to C as NaN). Rules and score kinds are names.
Each function has a `_f32` form with single precision.
"""

from __future__ import annotations

import ctypes
import inspect
import math
from typing import TYPE_CHECKING

from pyrmathgum import _errors, _native

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

RULES = {"simple": 0, "guard_band": 1, "min_probability": 2}
KINDS = {"En": 0, "Zeta": 1, "Z": 2, "ZPrime": 3}
CLASSES = ("satisfactory", "questionable", "unsatisfactory")
_P = ctypes.POINTER
_SIZE = ctypes.c_size_t
_DETAIL = _P(_native.Detail)


def _limit(value: float | None) -> float:
    """Map an absent limit to NaN."""
    return math.nan if value is None else value


def _bind(name: str, args: list[type], out: type) -> Callable[..., int]:
    function = getattr(_native.LIB, name)
    function.argtypes, function.restype = [*args, _P(out), _DETAIL], ctypes.c_int32
    return function


_POS = inspect.Parameter.POSITIONAL_OR_KEYWORD
_RISK = inspect.Signature(
    [
        inspect.Parameter(n, _POS)
        for n in ("y0", "u0", "lower", "upper", "a_lower", "a_upper", "u_m")
    ],
)
_DECISION = inspect.Signature(
    [
        *(inspect.Parameter(n, _POS) for n in ("y", "u", "lower", "upper")),
        inspect.Parameter("rule", _POS, default="simple"),
        inspect.Parameter("parameter", _POS, default=0.0),
    ],
)


def _bound(signature: inspect.Signature, args: tuple, kwargs: dict) -> tuple:
    """Bind a call to a signature (positional or keyword) and return all values in order."""
    bound = signature.bind(*args, **kwargs)
    bound.apply_defaults()
    return tuple(bound.arguments.values())


def _scalars(name: str, count: int, width: int, *, f32: bool) -> Callable[..., tuple[float, ...]]:
    real = ctypes.c_float if f32 else ctypes.c_double
    function = _bind(f"rm_gum_{name}{'_f32' if f32 else ''}", [real] * count, real)

    def call(*args: float) -> tuple[float, ...]:
        out, detail = (real * width)(), _native.Detail()
        _errors.check(function(*args, out, detail), detail)
        return tuple(out)

    return call


def _slices(name: str, *, f32: bool, index: bool = False) -> Callable[..., tuple[float, ...]]:
    real = ctypes.c_float if f32 else ctypes.c_double
    args = [_P(real), _SIZE, _P(real), _SIZE] + ([_SIZE] if index else [])
    function = _bind(f"rm_gum_{name}{'_f32' if f32 else ''}", args, real)

    def call(
        values: Sequence[float],
        uncertainties: Sequence[float],
        *rest: int,
    ) -> tuple[float, ...]:
        a, b = (real * len(values))(*values), (real * len(uncertainties))(*uncertainties)
        out, detail = (real * 3)(), _native.Detail()
        status = function(a, len(a), b, len(b), *rest, out, detail)
        _errors.check(status, detail)
        return tuple(out)

    return call


def _make(*, f32: bool) -> dict[str, Callable[..., object]]:
    sfx = "_f32" if f32 else ""
    real = ctypes.c_float if f32 else ctypes.c_double
    one = {
        n: _scalars(n, c, 1, f32=f32)
        for n, c in (
            ("conformity_probability", 5),
            ("nonconformance_probability", 5),
            ("guard_band_simple", 2),
            ("measurement_capability_index", 3),
            ("test_uncertainty_ratio", 3),
            ("consumer_risk", 7),
            ("producer_risk", 7),
            ("en_number", 4),
            ("zeta_score", 4),
            ("z_score", 3),
            ("z_prime_score", 4),
        )
    }
    two = {
        n: _scalars(n, c, 2, f32=f32)
        for n, c in (("acceptance_limits", 4), ("acceptance_limits_guarded", 3))
    }
    three = {
        n: _scalars(n, c, 3, f32=f32)
        for n, c in (("degree_of_equivalence", 5), ("pairwise_degree_of_equivalence", 4))
    }
    chi, dl, mp = (
        _slices(n, f32=f32)
        for n in ("consistency_chi_square", "consensus_dersimonian_laird", "consensus_mandel_paule")
    )
    to_mean = _slices("degree_of_equivalence_to_weighted_mean", f32=f32, index=True)

    def conformity_probability(
        y: float,
        u: float,
        nu: float,
        lower: float | None,
        upper: float | None,
    ) -> float:
        return one["conformity_probability"](y, u, nu, _limit(lower), _limit(upper))[0]

    def nonconformance_probability(
        y: float,
        u: float,
        nu: float,
        lower: float | None,
        upper: float | None,
    ) -> float:
        return one["nonconformance_probability"](y, u, nu, _limit(lower), _limit(upper))[0]

    def risk(name: str) -> Callable[..., float]:
        def call(*args: float | None, **kwargs: float | None) -> float:
            y0, u0, lower, upper, a_lower, a_upper, u_m = _bound(_RISK, args, kwargs)
            values = (y0, u0, _limit(lower), _limit(upper), _limit(a_lower), _limit(a_upper), u_m)
            return one[name](*values)[0]

        return call

    def decision(*args: object, **kwargs: object) -> tuple[str, float]:
        """Return ("accept" or "reject", the conformity probability)."""
        y, u, lower, upper, rule, parameter = _bound(_DECISION, args, kwargs)
        if rule not in RULES:
            msg = f"rule must be one of {sorted(RULES)}"
            raise ValueError(msg)
        out, verdict, detail = real(), ctypes.c_int32(), _native.Detail()
        # The C function has two outputs; call it through the generic pointer types.
        fn = getattr(_native.LIB, f"rm_gum_conformity_decision{sfx}")
        fn.argtypes = [real] * 4 + [ctypes.c_int32, real, _P(ctypes.c_int32), _P(real), _DETAIL]
        status = fn(
            y,
            u,
            _limit(lower),
            _limit(upper),
            RULES[rule],
            parameter,
            verdict,
            out,
            detail,
        )
        _errors.check(status, detail)
        return ("accept" if verdict.value == 0 else "reject"), out.value

    def score_class(score: float, kind: str) -> str:
        if kind not in KINDS:
            msg = f"kind must be one of {sorted(KINDS)}"
            raise ValueError(msg)
        out, detail = ctypes.c_int32(), _native.Detail()
        fn = getattr(_native.LIB, f"rm_gum_score_class{sfx}")
        fn.argtypes = [real, ctypes.c_int32, _P(ctypes.c_int32), _DETAIL]
        _errors.check(fn(score, KINDS[kind], out, detail), detail)
        return CLASSES[out.value]

    def chi_square(
        values: Sequence[float],
        uncertainties: Sequence[float],
    ) -> tuple[float, int, float]:
        q, dof, p = chi(values, uncertainties)
        return q, round(dof), p

    return {
        "conformity_probability": conformity_probability,
        "nonconformance_probability": nonconformance_probability,
        "acceptance_limits": two["acceptance_limits"],
        "guard_band_simple": lambda expanded_uncertainty, multiplier: one["guard_band_simple"](
            expanded_uncertainty,
            multiplier,
        )[0],
        "acceptance_limits_guarded": two["acceptance_limits_guarded"],
        "decision": decision,
        "measurement_capability_index": lambda lower, upper, u: one["measurement_capability_index"](
            lower,
            upper,
            u,
        )[0],
        "test_uncertainty_ratio": lambda lower, upper, expanded_uncertainty: one[
            "test_uncertainty_ratio"
        ](lower, upper, expanded_uncertainty)[0],
        "consumer_risk": risk("consumer_risk"),
        "producer_risk": risk("producer_risk"),
        "en_number": lambda *a: one["en_number"](*a)[0],
        "zeta_score": lambda *a: one["zeta_score"](*a)[0],
        "z_score": lambda *a: one["z_score"](*a)[0],
        "z_prime_score": lambda *a: one["z_prime_score"](*a)[0],
        "score_class": score_class,
        "degree_of_equivalence": three["degree_of_equivalence"],
        "pairwise_degree_of_equivalence": three["pairwise_degree_of_equivalence"],
        "degree_of_equivalence_to_weighted_mean": to_mean,
        "consistency_chi_square": chi_square,
        "consensus_dersimonian_laird": dl,
        "consensus_mandel_paule": mp,
    }


# Parameter names of the wrappers that take positional arguments, for `help` and `inspect`.
_NAMES = {
    "acceptance_limits": ("lower", "upper", "u", "min_probability"),
    "acceptance_limits_guarded": ("lower", "upper", "w"),
    "en_number": ("x", "expanded_u_x", "x_ref", "expanded_u_ref"),
    "zeta_score": ("x", "u_x", "x_ref", "u_ref"),
    "z_score": ("x", "assigned", "sigma_pt"),
    "z_prime_score": ("x", "assigned", "sigma_pt", "u_assigned"),
    "degree_of_equivalence": ("x", "u_x", "x_ref", "u_ref", "covariance"),
    "pairwise_degree_of_equivalence": ("x_i", "u_i", "x_j", "u_j"),
    "degree_of_equivalence_to_weighted_mean": ("values", "uncertainties", "i"),
    "consensus_dersimonian_laird": ("values", "uncertainties"),
    "consensus_mandel_paule": ("values", "uncertainties"),
}


def _named(name: str, function: Callable[..., object]) -> Callable[..., object]:
    explicit = {"decision": _DECISION, "consumer_risk": _RISK, "producer_risk": _RISK}
    if name in explicit:
        function.__dict__["__signature__"] = explicit[name]
    if name in _NAMES:
        kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
        signature = inspect.Signature([inspect.Parameter(n, kind) for n in _NAMES[name]])
        function.__dict__["__signature__"] = signature
    return function


FUNCTIONS: dict[str, Callable[..., object]] = {}
for _name, _function in _make(f32=False).items():
    FUNCTIONS[_name] = _named(_name, _function)
for _name, _function in _make(f32=True).items():
    FUNCTIONS[f"{_name}_f32"] = _named(_name, _function)
