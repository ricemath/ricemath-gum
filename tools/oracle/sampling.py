"""The random source and the sampling methods of the crate, for the oracle and its mirrors.

SplitMix64 is the random source of the fixtures (tests/common/rng.rs). The sampling methods
follow the stub doc of src/sampling.rs step by step. They run in three arithmetics: mpmath
(route O: every operation exact to the working precision, so each accept or reject decision
of the gamma sampler is the exact one), and numpy float64 or float32 (route X, and the check
that the float decisions equal the exact ones: a row where they differ is not written).
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import mpmath
import numpy as np

# A value of the sampling arithmetic: an mpmath number or a numpy float.
Num = mpmath.mpf | np.floating

MASK = (1 << 64) - 1
GOLDEN = 0x9E3779B97F4A7C15
STEP_LIMIT = 1000


class SplitMix64:
    """The SplitMix64 generator of tests/common/rng.rs."""

    def __init__(self, seed: int) -> None:
        """Start with the state `seed`."""
        self.state = seed & MASK

    def next(self) -> int:
        """Return the next 64-bit output."""
        self.state = (self.state + GOLDEN) & MASK
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return z ^ (z >> 31)


def uniform_open_exact(bits: int, mantissa: int) -> float:
    """Return the value of uniform_open for a type with `mantissa` significand bits (exact).

    The top `mantissa - 1` bits are used, so that `top + 1/2` has at most `mantissa` significant
    bits and the value is exact in the type: in (0, 1), never 0 or 1.
    """
    shift = mantissa - 1
    top = bits >> (64 - shift)
    return (top + 0.5) / float(1 << shift)


@dataclass
class Arith:
    """One arithmetic: mpmath (exact decisions) or a numpy float type."""

    kind: str  # "mp", "f64" or "f32"

    def c(self, v: float) -> Num:
        """Return a constant in this arithmetic."""
        if self.kind == "mp":
            return mpmath.mpf(v)
        if self.kind == "f64":
            return np.float64(v)
        return np.float32(v)

    def fn(self, name: str, v: Num) -> Num:
        """Apply ln, sqrt, sin or cos."""
        if self.kind == "mp":
            return {"ln": mpmath.log, "sqrt": mpmath.sqrt, "sin": mpmath.sin, "cos": mpmath.cos}[
                name
            ](v)
        np_fn = {"ln": np.log, "sqrt": np.sqrt, "sin": np.sin, "cos": np.cos}[name]
        return np_fn(v)

    def pi(self) -> Num:
        """Return pi rounded to the type (exact pi for mpmath)."""
        if self.kind == "mp":
            return mpmath.pi
        return self.c(float(np.pi)) if self.kind == "f64" else np.float32(np.pi)

    def pow(self, a: Num, b: Num) -> Num:
        """Return a ** b."""
        if self.kind == "mp":
            return mpmath.power(a, b)
        return np.power(a, b)


class Sampler:
    """The sampling methods of src/sampling.rs in one arithmetic, with a decision log."""

    def __init__(self, arith: Arith, rng: SplitMix64, mantissa: int) -> None:
        """Bind the arithmetic, the random source and the significand bits of the type."""
        self.a = arith
        self.rng = rng
        self.mantissa = mantissa
        self.decisions: list[bool] = []

    def uniform(self) -> Num:
        """Return the next uniform_open value."""
        return self.a.c(uniform_open_exact(self.rng.next(), self.mantissa))

    def standard_normal(self) -> tuple[Any, Any]:
        """Return (z, r): the Box-Muller value and its radius."""
        a = self.a
        u1 = self.uniform()
        u2 = self.uniform()
        r = a.fn("sqrt", -(a.c(2) * a.fn("ln", u1)))
        z = r * a.fn("cos", (a.c(2) * a.pi()) * u2)
        return z, r

    def gamma(self, alpha: Num) -> Num:
        """Return one gamma value (shape alpha, scale 1; Marsaglia and Tsang)."""
        a = self.a
        if alpha < a.c(1):
            g = self.gamma(alpha + a.c(1))
            u = self.uniform()
            return g * a.pow(u, a.c(1) / alpha)
        d = alpha - a.c(1) / a.c(3)
        c = a.c(1) / a.fn("sqrt", a.c(9) * d)
        for _ in range(STEP_LIMIT):
            z, _r = self.standard_normal()
            v = a.c(1) + c * z
            ok = v > a.c(0)
            self.decisions.append(bool(ok))
            if not ok:
                continue
            v = (v * v) * v
            u = self.uniform()
            accept = a.fn("ln", u) < (((a.c(0.5) * z) * z + d) - d * v) + d * a.fn("ln", v)
            self.decisions.append(bool(accept))
            if accept:
                return d * v
        msg = "gamma sampler: step limit"
        raise RuntimeError(msg)

    def sample(self, dist: str, p: list[float]) -> tuple[Any, Any]:
        """Return (value, magnitude): one sample, and the magnitude of its spread term."""
        a = self.a
        q = [a.c(v) for v in p]
        if dist == "normal":
            z, r = self.standard_normal()
            return q[0] + q[1] * z, q[1] * r
        if dist == "rectangular":
            u = self.uniform()
            w = (q[1] - q[0]) * u
            return q[0] + w, w
        if dist == "triangular":
            lo, mode, hi = q
            u = self.uniform()
            fc = (mode - lo) / (hi - lo)
            self.decisions.append(bool(u < fc))
            if u < fc:
                w = a.fn("sqrt", (u * (hi - lo)) * (mode - lo))
                return lo + w, w
            w = a.fn("sqrt", ((a.c(1) - u) * (hi - lo)) * (hi - mode))
            return hi - w, w
        if dist == "arcsine":
            u = self.uniform()
            mid = a.c(0.5) * (q[0] + q[1])
            half = a.c(0.5) * (q[1] - q[0])
            return mid + half * a.fn("sin", a.pi() * (u - a.c(0.5))), half
        if dist == "student_t":
            z, r = self.standard_normal()
            nu = q[2]
            g = a.c(2) * self.gamma(a.c(0.5) * nu)
            root = a.fn("sqrt", g / nu)
            t = z / root
            return q[0] + q[1] * t, q[1] * (r / root)
        raise ValueError(dist)


def draw(
    dist: str, params: list[float], seed: int, index: int, arithmetic: tuple[str, int]
) -> Num:
    """Return (value, magnitude, decisions) of sample number `index` (from 0) of a seed."""
    kind, mantissa = arithmetic
    s = Sampler(Arith(kind), SplitMix64(seed), mantissa)
    value = magnitude = None
    for _ in range(index + 1):
        value, magnitude = s.sample(dist, params)
    return value, magnitude, s.decisions
