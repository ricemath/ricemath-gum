"""Float mirrors of the stated methods (numpy, the same type), to set the tolerance factors.

Each mirror follows the method of the module doc in src/ step by step, in numpy float64 or
float32. The generator measures the error of the mirror against the oracle and sets the factor
k of each row from it (PLAN.md, design point G9). The mirrors are written for the functions of
the seed and for the Welch-Satterthwaite functions; the other functions have fixed factors.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


def _quadratic_form(
    w: Callable[[int], Any], e: Callable[[int, int], Any], n: int, t: type[np.floating]
) -> np.floating | None:
    s = t(0)
    a = t(0)
    for i in range(n):
        wi = w(i)
        for j in range(i, n):
            g = (wi * w(j)) * e(i, j)
            if j > i:
                g = t(2) * g
            s = s + g
            a = a + abs(g)
    if s >= 0:
        return s
    if -s <= t(n) * t(n) * np.finfo(t).eps * a:
        return t(0)
    return None


def combined(c: Sequence[float], u: Sequence[float], t: type[np.floating]) -> np.floating | None:
    """Mirror of combined_standard_uncertainty."""
    cc = [t(v) for v in c]
    uu = [t(v) for v in u]
    m = t(0)
    for ci, ui in zip(cc, uu, strict=True):
        m = max(m, abs(ci) * ui)
    if m <= 0:
        return t(0)
    s = t(0)
    for ci, ui in zip(cc, uu, strict=True):
        q = (abs(ci) * ui) / m
        s = s + q * q
    return m * np.sqrt(s)


def correlated(
    c: Sequence[float], u: Sequence[float], r: Sequence[float], t: type[np.floating]
) -> np.floating | None:
    """Mirror of combined_standard_uncertainty_correlated."""
    n = len(c)
    tt = [t(ci) * t(ui) for ci, ui in zip(c, u, strict=True)]
    m = t(0)
    for v in tt:
        m = max(m, abs(v))
    if m <= 0:
        return t(0)
    s = _quadratic_form(lambda i: tt[i] / m, lambda i, j: t(r[i * n + j]), n, t)
    return None if s is None else m * np.sqrt(s)


def covariance(c: Sequence[float], v: Sequence[float], t: type[np.floating]) -> np.floating | None:
    """Mirror of combined_standard_uncertainty_covariance."""
    n = len(c)
    cc = [t(x) for x in c]
    vv = [t(x) for x in v]
    mc = t(0)
    for x in cc:
        mc = max(mc, abs(x))
    mv = t(0)
    for x in vv:
        mv = max(mv, abs(x))
    if mc <= 0 or mv <= 0:
        return t(0)
    s = _quadratic_form(lambda i: cc[i] / mc, lambda i, j: vv[i * n + j] / mv, n, t)
    return None if s is None else mc * (np.sqrt(mv) * np.sqrt(s))


def effective_dof(
    c: Sequence[float], u: Sequence[float], nu: Sequence[float], t: type[np.floating]
) -> np.floating | None:
    """Mirror of effective_degrees_of_freedom."""
    tt = [abs(t(ci)) * t(ui) for ci, ui in zip(c, u, strict=True)]
    m = t(0)
    for v in tt:
        m = max(m, v)
    s2 = t(0)
    d = t(0)
    for v, n in zip(tt, nu, strict=True):
        w = v / m
        q = w * w
        s2 = s2 + q
        if np.isfinite(n):
            d = d + (q * q) / t(n)
    if d <= 0:
        return t(np.inf)
    return (s2 * s2) / d


def type_b_dof(r: float, t: type[np.floating]) -> np.floating | None:
    """Mirror of type_b_degrees_of_freedom."""
    rr = t(r)
    return t(1) / (t(2) * (rr * rr))
