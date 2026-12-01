"""The measurement models of the fixtures, for the oracle (sympy, mpmath) and route X (numpy).

The same models are in tests/common/models.rs. Each model is a function of a list of inputs
that uses only + - * /, sqrt, exp, log, sin, cos and integer powers, so that one definition
serves sympy (exact derivatives, route O), mpmath (numerical derivatives, route S) and numpy
complex numbers (the complex-step derivative, route X).
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

import sympy

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence
    from types import ModuleType

    import mpmath
    import numpy as np

    # A value of a model: a sympy expression, an mpmath number or a numpy (complex) scalar.
    Num = sympy.Expr | mpmath.mpf | mpmath.mpc | np.number | float | complex
    # The functions sqrt, exp, log, sin and cos: a module (mpmath, numpy) or a class.
    Functions = ModuleType | type


def _linear(x: Sequence[Any], k: Callable[[float], Any], _f: Functions) -> Num:
    return x[0] + k(2) * x[1] - k(3) * x[2]


def _product(x: Sequence[Any], _k: Callable[[float], Any], _f: Functions) -> Num:
    return x[0] * x[1] / x[2]


def _power(x: Sequence[Any], _k: Callable[[float], Any], f: Functions) -> Num:
    return x[0] ** 2 * f.sqrt(x[1]) / x[2] ** 3


def _decay(x: Sequence[Any], _k: Callable[[float], Any], f: Functions) -> Num:
    return x[0] * f.exp(-(x[1] * x[2]))


def _trig(x: Sequence[Any], _k: Callable[[float], Any], f: Functions) -> Num:
    return x[0] * f.sin(x[1]) + f.cos(x[0] * x[1])


def _log_ratio(x: Sequence[Any], _k: Callable[[float], Any], f: Functions) -> Num:
    return x[2] * f.log(x[0] / x[1])


def _gauge(x: Sequence[Any], k: Callable[[float], Any], _f: Functions) -> Num:
    return (x[0] * (k(1) + x[1] * x[2]) + x[3]) / (k(1) + x[4] * x[2])


def _product2(x: Sequence[Any], _k: Callable[[float], Any], _f: Functions) -> Num:
    return x[0] * x[1]


def _first(x: Sequence[Any], _k: Callable[[float], Any], _f: Functions) -> Num:
    return x[0]


def _square(x: Sequence[Any], _k: Callable[[float], Any], _f: Functions) -> Num:
    return x[0] * x[0]


# name: (number of inputs, definition)
MODELS: dict[str, tuple[int, Callable[..., Any]]] = {
    "linear": (3, _linear),
    "product": (3, _product),
    "power": (3, _power),
    "decay": (3, _decay),
    "trig": (2, _trig),
    "log_ratio": (3, _log_ratio),
    "gauge": (5, _gauge),
    "product2": (2, _product2),
    "first": (1, _first),
    "square": (1, _square),
}


class _Sympy:
    sqrt = staticmethod(sympy.sqrt)
    exp = staticmethod(sympy.exp)
    log = staticmethod(sympy.log)
    sin = staticmethod(sympy.sin)
    cos = staticmethod(sympy.cos)


def symbols(n: int) -> list[sympy.Symbol]:
    """Return the input symbols x0 .. x(n-1) (real)."""
    return list(sympy.symbols(f"x0:{n}", real=True))


def expression(name: str) -> tuple[list[sympy.Symbol], sympy.Expr]:
    """Return the symbols and the sympy expression of a model."""
    n, fn = MODELS[name]
    xs = symbols(n)
    return xs, fn(xs, sympy.Integer, _Sympy)


def evaluate(
    name: str, x: Sequence[Any], functions: Functions, constant: Callable[[float], Any]
) -> Num:
    """Evaluate a model with the given functions (mpmath, numpy) and constant maker."""
    return MODELS[name][1](list(x), constant, functions)
