"""The oracle of every function of the crate (route O) and its second calculation (route S).

All functions take mpmath numbers (the exact values of the type-rounded inputs) and return
mpmath numbers at the working precision of the caller (`mpmath.mp.dps`). Route S functions use
another method: exact rational arithmetic (fractions), quadrature, or numerical derivatives.
"""

from __future__ import annotations

from fractions import Fraction
from typing import TYPE_CHECKING, Any

import mpmath
import sympy
from models import MODELS, evaluate, expression

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

# The values of the oracle: mpmath numbers, and the exact inputs (Python floats, fractions).
Num = mpmath.mpf | Fraction | float | int

mp = mpmath.mp
INF = mpmath.inf


# ---------------------------------------------------------------- combine


def combined(c: Sequence[Any], u: Sequence[Any]) -> Num:
    """Return sqrt(sum (c_i u_i)^2)."""
    return mpmath.sqrt(mpmath.fsum((ci * ui) ** 2 for ci, ui in zip(c, u, strict=True)))


def combined_cov(c: Sequence[Any], v: Sequence[Any]) -> Num:
    """Return sum_i sum_j c_i c_j v_ij (the variance; may be negative)."""
    n = len(c)
    return mpmath.fsum(c[i] * c[j] * v[i * n + j] for i in range(n) for j in range(n))


def corr_to_cov(u: Sequence[Any], r: Sequence[Any]) -> list[Any]:
    """Return the covariance matrix u_i u_j r_ij."""
    n = len(u)
    return [u[i] * u[j] * r[i * n + j] for i in range(n) for j in range(n)]


def exact_variance(c: Sequence[float], v: Sequence[float]) -> Fraction:
    """Route S: the variance in exact rational arithmetic."""
    n = len(c)
    fc = [Fraction(x) for x in c]
    fv = [Fraction(x) for x in v]
    return sum((fc[i] * fc[j] * fv[i * n + j] for i in range(n) for j in range(n)), Fraction(0))


def frac_sqrt(f: Fraction) -> Num:
    """Return the square root of an exact fraction at the working precision."""
    return mpmath.sqrt(mpmath.mpf(f.numerator) / f.denominator)


# ---------------------------------------------------------------- welch


def effective_dof(c: Sequence[Any], u: Sequence[Any], nu: Sequence[Any]) -> Num:
    """Return the Welch-Satterthwaite effective degrees of freedom (inf when all nu are)."""
    t2 = [(ci * ui) ** 2 for ci, ui in zip(c, u, strict=True)]
    den = mpmath.fsum(t * t / n for t, n in zip(t2, nu, strict=True) if n != INF)
    if den == 0:
        return INF
    return mpmath.fsum(t2) ** 2 / den


def effective_dof_exact(c: Sequence[float], u: Sequence[float], nu: Sequence[float]) -> Num:
    """Route S: the same in exact rational arithmetic."""
    t2 = [(Fraction(ci) * Fraction(ui)) ** 2 for ci, ui in zip(c, u, strict=True)]
    den = sum(
        (t * t / Fraction(n) for t, n in zip(t2, nu, strict=True) if n != float("inf")), Fraction(0)
    )
    if den == 0:
        return INF
    f = sum(t2, Fraction(0)) ** 2 / den
    return mpmath.mpf(f.numerator) / f.denominator


# ---------------------------------------------------------------- normal and t


def npdf(z: Num) -> Num:
    """Return the standard normal density."""
    return mpmath.npdf(z)


def ncdf(z: Num) -> Num:
    """Return the standard normal distribution function."""
    return mpmath.ncdf(z)


def ncdf_quad(z: Num) -> Num:
    """Route S: the normal distribution function by quadrature of the density."""
    if z <= 0:
        return mpmath.quad(npdf, [-INF, z])
    return 1 - mpmath.quad(npdf, [z, INF])


def nquantile(p: Num) -> Num:
    """Return the normal quantile: the root of ncdf(x) = p, solved in the smaller tail."""
    if p == mpmath.mpf(1) / 2:
        return mpmath.mpf(0)
    q = min(p, 1 - p)
    x0 = -mpmath.sqrt(-2 * mpmath.log(q))
    x = mpmath.findroot(lambda x: mpmath.log(ncdf(x)) - mpmath.log(q), x0)
    return x if p <= mpmath.mpf(1) / 2 else -x


def nquantile_erfinv(p: Num) -> Num:
    """Route S: the normal quantile by the inverse error function at a higher precision."""
    digits = int(-mpmath.log10(min(p, 1 - p))) + mp.dps + 20
    with mpmath.workdps(digits):
        return mpmath.sqrt(2) * mpmath.erfinv(2 * mpmath.mpf(p) - 1)


def tpdf(t: Num, nu: Num) -> Num:
    """Return the density of the t distribution."""
    lg = mpmath.loggamma((nu + 1) / 2) - mpmath.loggamma(nu / 2)
    return mpmath.exp(lg - mpmath.log(nu * mpmath.pi) / 2 - (nu + 1) / 2 * mpmath.log1p(t * t / nu))


def tcdf(t: Num, nu: Num) -> Num:
    """Return the distribution function of the t distribution (regularized beta form)."""
    if t == -INF:
        return mpmath.mpf(0)
    if t == INF:
        return mpmath.mpf(1)
    if t == 0:
        return mpmath.mpf(1) / 2
    x = nu / (nu + t * t)
    tail = mpmath.betainc(nu / 2, mpmath.mpf(1) / 2, 0, x, regularized=True) / 2
    return tail if t < 0 else 1 - tail


def tcdf_or_zero(t: Num, nu: Num) -> Num:
    """Return tcdf, or 0 where mpmath reports a value too small to compute (bracketing only)."""
    try:
        return tcdf(t, nu)
    except (ValueError, mpmath.libmp.NoConvergence):
        return mpmath.mpf(0)


def tcdf_quad(t: Num, nu: Num) -> Num:
    """Route S: the t distribution function by quadrature of the density."""
    if t <= 0:
        return mpmath.quad(lambda s: tpdf(s, nu), [-INF, t])
    return 1 - mpmath.quad(lambda s: tpdf(s, nu), [t, INF])


def tquantile(p: Num, nu: Num) -> Num:
    """Return the t quantile: the root of tcdf(t) = p, solved in the smaller tail."""
    if nu == INF:
        return nquantile(p)
    if p == mpmath.mpf(1) / 2:
        return mpmath.mpf(0)
    q = min(p, 1 - p)
    lo = mpmath.mpf(-1)
    while tcdf_or_zero(lo, nu) > q:
        lo *= 4
    hi = lo / 4 if lo < -1 else mpmath.mpf(0)
    for _ in range(400):  # bisection in a log scale, then Newton steps
        mid = -mpmath.sqrt(lo * hi) if hi < 0 else (lo + hi) / 2
        if tcdf_or_zero(mid, nu) > q:
            hi = mid
        else:
            lo = mid
        if abs(hi - lo) <= abs(hi) * mpmath.mpf(10) ** -12:
            break
    x = (lo + hi) / 2
    for _ in range(16):
        fx = tcdf(x, nu)
        x -= (mpmath.log(fx) - mpmath.log(q)) * fx / tpdf(x, nu)
    if abs(tcdf(x, nu) - q) > q * mpmath.mpf(10) ** -50:
        msg = f"t quantile did not converge: p={p} nu={nu}"
        raise ValueError(msg)
    return x if p <= mpmath.mpf(1) / 2 else -x


def tquantile_closed(p: Num, nu: Num) -> Num:
    """Route S: the closed forms of the t quantile for nu = 1 and nu = 2 (else None)."""
    if nu == 1:
        return mpmath.tan(mpmath.pi * (p - mpmath.mpf(1) / 2))
    if nu == 2:
        return (2 * p - 1) / mpmath.sqrt(2 * p * (1 - p))
    return None


def dtcdf_dnu(t: Num, nu: Num) -> Num:
    """Return the derivative of the t distribution function with respect to nu."""
    if nu == INF or t in (0, INF, -INF):
        return mpmath.mpf(0)
    return mpmath.diff(lambda v: tcdf(t, v), nu)


def coverage_factor(p: Num, nu: Num) -> Num:
    """Return the coverage factor: the t (or normal) quantile at (1 + p) / 2."""
    q = (1 - p) / 2
    return -tquantile(q, nu)


def coverage_probability(k: Num, nu: Num) -> Num:
    """Return the probability of [-k, k] under the t (or normal) distribution."""
    tail = ncdf(-k) if nu == INF else tcdf(-k, nu)
    return 1 - 2 * tail


# ---------------------------------------------------------------- models and derivatives


class _Mp:
    sqrt = staticmethod(mpmath.sqrt)
    exp = staticmethod(mpmath.exp)
    log = staticmethod(mpmath.log)
    sin = staticmethod(mpmath.sin)
    cos = staticmethod(mpmath.cos)


def model_value(name: str, x: Sequence[Any]) -> Num:
    """Return the value of a model in mpmath."""
    return evaluate(name, x, _Mp, mpmath.mpf)


_EXPR_CACHE: dict[str, Any] = {}
_DERIV_CACHE: dict[tuple[str, tuple[int, ...]], Any] = {}


def model_expr(name: str) -> tuple[list[Any], Any]:
    """Return the symbols and expression of a model (cached)."""
    if name not in _EXPR_CACHE:
        _EXPR_CACHE[name] = expression(name)
    return _EXPR_CACHE[name]


def sym_derivative(name: str, x: Sequence[Any], orders: Sequence[int]) -> Num:
    """Return the partial derivative of a model of the given orders (route O, sympy)."""
    key = (name, tuple(orders))
    if key not in _DERIV_CACHE:
        xs, e = model_expr(name)
        d = e
        for sym, k in zip(xs, orders, strict=True):
            if k:
                d = sympy.diff(d, sym, k)
        _DERIV_CACHE[key] = sympy.lambdify(xs, d, modules="mpmath")
    return mpmath.mpf(_DERIV_CACHE[key](*x))


def num_derivative(name: str, x: Sequence[Any], orders: Sequence[int]) -> Num:
    """Return the same partial derivative by mpmath.diff (route S)."""
    return mpmath.diff(lambda *v: model_value(name, v), list(x), tuple(orders))


def model_inputs(name: str) -> int:
    """Return the number of inputs of a model."""
    return MODELS[name][0]


def unit_orders(n: int, *idx: int) -> list[int]:
    """Return a derivative order vector with 1 added at each index of idx."""
    o = [0] * n
    for i in idx:
        o[i] += 1
    return o


def second_order_variance(
    name: str,
    x: Sequence[Any],
    u: Sequence[Any],
    deriv: Callable[..., Num],
) -> Num:
    """Return the GUM variance with the second-order terms (uncorrelated inputs)."""
    n = len(x)
    c = [deriv(name, x, unit_orders(n, i)) for i in range(n)]
    s = mpmath.fsum((c[i] * u[i]) ** 2 for i in range(n))
    terms = []
    for i in range(n):
        for j in range(n):
            fij = deriv(name, x, unit_orders(n, i, j))
            fijj = deriv(name, x, unit_orders(n, i, j, j))
            terms.append((fij * fij / 2 + c[i] * fijj) * u[i] ** 2 * u[j] ** 2)
    return s + mpmath.fsum(terms)


# ---------------------------------------------------------------- Monte Carlo summary


def exact_mean_u(values: Sequence[float]) -> tuple[Any, Any]:
    """Return the exact mean and the standard deviation (M - 1) of a list of floats."""
    fv = [Fraction(v) for v in values]
    m = sum(fv, Fraction(0)) / len(fv)
    var = sum(((v - m) ** 2 for v in fv), Fraction(0)) / (len(fv) - 1)
    return mpmath.mpf(m.numerator) / m.denominator, frac_sqrt(var)


def coverage_indices(m_count: int, p: float) -> tuple[int, int]:
    """Return (q, r) of the coverage interval (JCGM 101 rule as the crate states it)."""
    q = int(float(p) * float(m_count) + 0.5)
    r = (m_count - q) // 2 if (m_count - q) % 2 == 0 else (m_count - q + 1) // 2
    return q, r


def summary(
    values: Sequence[float],
    p: float,
    sub: Callable[[float, float], float],
) -> dict[str, Any] | None:
    """Return the Monte Carlo summary of a list of floats (None: too few values).

    The mean and u are exact; the interval widths are `sub(high, low)` in the type, as the
    crate computes them.
    """
    s = sorted(values)
    m_count = len(s)
    q, r = coverage_indices(m_count, p)
    if q < 1 or r < 1 or r + q > m_count:
        return None
    mean, u = exact_mean_u(s)
    best = min(range(1, m_count - q + 1), key=lambda k: (sub(s[k + q - 1], s[k - 1]), k))
    return {
        "mean": mean,
        "u": u,
        "sym_low": mpmath.mpf(s[r - 1]),
        "sym_high": mpmath.mpf(s[r + q - 1]),
        "short_low": mpmath.mpf(s[best - 1]),
        "short_high": mpmath.mpf(s[best + q - 1]),
    }
