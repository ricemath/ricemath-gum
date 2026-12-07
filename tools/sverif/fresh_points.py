"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The inputs are chosen inside the main range, near the ends of each range_note and on each side of a
regime change. Every input is rounded to float32 first, so the same row serves f32 and f64. The
oracle evaluates the specified mathematics independently with mpmath at 60 digits.
With `--upstream-src PATH` the script tries to import scipy from PATH (route X);
a missing package gives `-`.
"""

from __future__ import annotations

import argparse
import importlib
import struct
import sys
from datetime import UTC, datetime
from itertools import chain
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]

<<<<<<< HEAD
fm = None if "--replay-only" in sys.argv else importlib.import_module("formulas")
=======
def model_value(name: str, x: list[mp.mpf]) -> mp.mpf:
    """Evaluate the ten specified analytic test models with mpmath only."""
    a = x[0]
    b = x[1] if len(x) > 1 else mp.mpf(0)
    c = x[2] if len(x) > 2 else mp.mpf(0)
    models = {
        "linear": lambda: a + 2*b - 3*c,
        "product": lambda: a*b/c,
        "power": lambda: a*a*mp.sqrt(b)/c**3,
        "decay": lambda: a*mp.exp(-b*c),
        "trig": lambda: a*mp.sin(b)+mp.cos(a*b),
        "log_ratio": lambda: c*mp.log(a/b),
        "gauge": lambda: (a*(1+b*c)+x[3])/(1+x[4]*c),
        "product2": lambda: a*b,
        "first": lambda: a,
        "square": lambda: a*a,
    }
    return models[name]()


def unit_orders(n: int, i: int) -> list[int]:
    """Return one first-partial derivative order."""
    return [int(k == i) for k in range(n)]


def derivative(name: str, x: list[mp.mpf], orders: list[int]) -> mp.mpf:
    """Differentiate the analytic model independently at working precision."""
    # These variables are polynomials of known degree. Avoid residual numerical
    # differentiation noise for their mathematically exact zero higher partials.
    degrees = {"linear": {0: 1, 1: 1, 2: 1}, "product": {0: 1, 1: 1},
               "power": {0: 2}, "decay": {0: 1}, "log_ratio": {2: 1},
               "gauge": {0: 1, 1: 1, 3: 1}, "product2": {0: 1, 1: 1},
               "first": {0: 1}, "square": {0: 2}}
    if any(orders[i] > degree for i, degree in degrees.get(name, {}).items()):
        return mp.mpf(0)
    if name == "linear" and sum(orders) > 1:
        return mp.mpf(0)
    return mp.diff(lambda *a: model_value(name, list(a)), tuple(x), tuple(orders))


def combined(c: list[mp.mpf], u: list[mp.mpf]) -> mp.mpf:
    """Evaluate the Euclidean norm in high precision."""
    return mp.sqrt(mp.fsum((a*b)**2 for a, b in zip(c, u, strict=True)))


def combined_cov(c: list[mp.mpf], v: list[mp.mpf]) -> mp.mpf:
    """Evaluate the covariance quadratic form."""
    n = len(c)
    return mp.fsum(c[i]*v[i*n+j]*c[j] for i in range(n) for j in range(n))


def corr_to_cov(u: list[mp.mpf], r: list[mp.mpf]) -> list[mp.mpf]:
    """Convert correlations to covariances."""
    n = len(u)
    return [u[i]*u[j]*r[i*n+j] for i in range(n) for j in range(n)]


def effective_dof(c: list[mp.mpf], u: list[mp.mpf], nu: list[mp.mpf]) -> mp.mpf:
    """Evaluate the fourth-power quotient, omitting infinite degrees of freedom."""
    den = mp.fsum((a*b)**4/n for a, b, n in zip(c, u, nu, strict=True) if not mp.isinf(n))
    return combined(c, u)**4/den if den else mp.inf


def second_variance(name: str, x: list[mp.mpf], u: list[mp.mpf]) -> mp.mpf:
    """Evaluate the first, Hessian and first-times-third contributions."""
    n = len(x)
    c = [derivative(name, x, unit_orders(n, i)) for i in range(n)]
    terms = [(c[i]*u[i])**2 for i in range(n)]
    for i in range(n):
        for j in range(n):
            orders = unit_orders(n, i)
            orders[j] += 1
            h = derivative(name, x, orders)
            orders[j] += 1
            t = derivative(name, x, orders)
            terms.append((h*h/2+c[i]*t)*u[i]**2*u[j]**2)
    return mp.fsum(terms)


def tcdf(t: mp.mpf, nu: mp.mpf) -> mp.mpf:
    """Evaluate the lower tail through the regularized beta integral."""
    if not t:
        return mp.mpf("0.5")
    tail = mp.betainc(nu/2, mp.mpf("0.5"), 0, nu/(nu+t*t), regularized=True)/2
    return tail if t < 0 else 1-tail


def tquantile(p: mp.mpf, nu: mp.mpf) -> mp.mpf:
    """Invert the beta-integral CDF by a bracketed root."""
    if p > mp.mpf("0.5"):
        return -tquantile(1-p, nu)
    lo, hi = mp.mpf(-1), mp.mpf(0)
    while tcdf(lo, nu) > p:
        lo *= 2
    return mp.findroot(lambda t: tcdf(t, nu)-p, (lo, hi), solver="anderson")


def coverage_k(p: mp.mpf, nu: mp.mpf) -> mp.mpf:
    """Evaluate a central normal or t coverage factor."""
    q = (1+p)/2
    return mp.sqrt(2)*mp.erfinv(2*q-1) if mp.isinf(nu) else tquantile(q, nu)


def coverage_p(k: mp.mpf, nu: mp.mpf) -> mp.mpf:
    """Evaluate the central coverage probability."""
    return 1-2*(mp.ncdf(-k) if mp.isinf(nu) else tcdf(-k, nu))

>>>>>>> origin/dev-001

INF = float("inf")


def f32(x: float) -> float:
    """Round x to the nearest float32."""
    try:
        return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return -INF if x < 0 else INF


# function: list of inputs. Inputs are given as decimals; they are rounded to float32.
POINTS = {
    "normal_cdf": [(0.3171,), (-2.7183,), (5.4321,), (-8.1234,), (1.0e-6,)],
    "normal_quantile": [
        (0.3217,),
        (0.0123,),
        (1.0e-7,),
        (0.9871,),
        (0.5000001,),
        (0.4999999,),
    ],
    "student_t_cdf": [
        (0.731, 4.5),
        (-2.37, 11.3),
        (1.9, 0.7),
        (3.3, 100000.5),
        (-0.05, 2.5),
        (40.5, 1.5),
    ],
    "student_t_quantile": [
        (0.8123, 3.7),
        (0.0217, 29.5),
        (0.9, 0.6),
        (0.3, 1000000.5),
        (0.5000001, 7.3),
    ],
    "coverage_factor": [
        (0.9545, 5.5),
        (0.99, 17.3),
        (0.6827, 2.2),
        (0.9123, INF),
        (0.9973, 1000.5),
    ],
    "coverage_probability": [
        (1.37, 6.5),
        (2.31, 24.7),
        (0.0123, 3.3),
        (5.7, 2.4),
        (2.4137, INF),
    ],
    "expanded_uncertainty": [
        (0.0371, 0.9731, 8.5),
        (12.5, 0.9, 3.3),
        (0.001, 0.99, 60.5),
        (470.0, 0.95, INF),
    ],
    "type_b_degrees_of_freedom": [(0.13,), (0.31,), (0.0713,), (0.4321,), (0.9,)],
}


def _vals(n: int, seed: float) -> tuple[float, ...]:
    """Deterministic distinct sample values (not a fixture value)."""
    return tuple(
        f32(round(7.0 * mp.sin(seed + 1.7 * i) + 0.37 * i, 3)) for i in range(n)
    )


C3 = (0.7131, -2.4137, 5.3171)
U3 = (0.0371, 0.1213, 0.0057)
NU3 = (4.5, 11.3, 29.5)
R3 = (1.0, 0.31, -0.2, 0.31, 1.0, 0.45, -0.2, 0.45, 1.0)
V3 = (0.0014, 0.0003, -0.0001, 0.0003, 0.0147, 0.0002, -0.0001, 0.0002, 0.00004)
X3 = (3.3171, 1.4131, 2.8186)
MODEL_POINTS = {
    "linear": [(1.7131, -0.3171, 2.2183), (-12.5, 0.071, 41.5)],
    "product": [(1.7131, 0.3171, 2.2183), (12.5, 0.071, 41.5)],
    "power": [(1.7131, 0.3171, 2.2183), (12.5, 7.1, 1.5)],
    "decay": [(1.7131, 0.3171, 2.2183), (12.5, 0.071, 1.5)],
    "trig": [(1.7131, 0.3171), (0.5, 2.5)],
    "log_ratio": [(1.7131, 0.3171, 2.2183), (12.5, 7.1, 1.5)],
    "gauge": [
        (100.31, 1.1e-5, 3.7, 0.0013, 1.7e-5),
        (25.13, 2.3e-5, -4.3, 0.0021, 0.9e-5),
    ],
    "product2": [(1.7131, 0.3171), (-3.5, 2.5)],
    "first": [(1.7131,), (-3.5,)],
    "square": [(1.7131,), (-3.5,)],
}
NIN = {k: len(v[0]) for k, v in MODEL_POINTS.items()}
DERIV_FIELDS = {
    "value": (0, 0),
    "d_i": (1, 0),
    "d_j": (0, 1),
    "d_ii": (2, 0),
    "d_ij": (1, 1),
    "d_jj": (0, 2),
    "d_iii": (3, 0),
    "d_iij": (2, 1),
    "d_ijj": (1, 2),
    "d_jjj": (0, 3),
}
TYPE_A = [
    (0.31, 0.37, 0.29, 0.34, 0.33),
    (100.0013, 100.0021, 99.9987, 100.0004),
    (-2.5, 7.25, 1.125, 0.5, 3.75, -0.3125),
]
TYPE_A_Y = [
    (1.1, 1.4, 0.9, 1.3, 1.2),
    (3.0013, 3.0001, 2.9987, 3.0044),
    (4.5, -1.25, 2.0, 0.75, 1.5, 0.25),
]
MCV = [(_vals(20, 0.3), 0.9), (_vals(25, 1.1), 0.5), (_vals(31, 2.2), 0.95)]
MC_FIELDS = {
    "mean": "mean",
    "standard_uncertainty": "u",
    "symmetric_low": "sym_low",
    "symmetric_high": "sym_high",
    "shortest_low": "short_low",
    "shortest_high": "short_high",
}
EXACT_FIELDS = {
    "symmetric_low",
    "symmetric_high",
    "shortest_low",
    "shortest_high",
    "passed",
}
GV = [
    (10.0, 0.4, 9.58, 10.43, 0.0123, 2),
    (1.0, 0.0731, 0.9, 1.1, 0.00417, 3),
    (250.0, 3.3, 246.5, 253.9, 1.7, 1),
    (1.25, 0.125, 1.125, 1.375, 0.03125, 2),
    (2.5, 0.25, 1.75, 3.25, 3.31, 1),
]

POINTS.update(
    {
        "combined_standard_uncertainty": [
            (C3, U3),
            (tuple(v * 1.0e20 for v in C3), tuple(v / 3 for v in U3)),
            ((0.3171,), (2.5,)),
        ],
        "combined_standard_uncertainty_correlated": [
            (C3, U3, R3),
            ((1.5, -1.5), (0.5, 0.5), (1.0, 0.9, 0.9, 1.0)),
            ((0.3171, 2.3), (0.7, 0.031), (1.0, -0.5, -0.5, 1.0)),
        ],
        "combined_standard_uncertainty_covariance": [
            (C3, V3),
            ((1.5, 2.5), (0.25, 0.1, 0.1, 0.0625)),
            ((0.3171,), (0.0371,)),
        ],
        "effective_degrees_of_freedom": [
            (C3, U3, NU3),
            (C3, U3, (INF, 11.3, INF)),
            ((1.5, 2.5), (0.5, 0.25), (7.5, 3.5)),
            (C3, U3, (INF, INF, INF)),
        ],
        "type_b_rectangular": [(0.37,), (1200.5,), (1.0e-5,)],
        "type_b_triangular": [(0.37,), (1200.5,), (1.0e-5,)],
        "type_b_arcsine": [(0.37,), (1200.5,), (1.0e-5,)],
        "type_b_trapezoidal": [(0.37, 0.31), (1200.5, 0.9), (1.0e-5, 0.05)],
        "type_b_curvilinear_trapezoidal": [
            (0.37, 0.31),
            (1200.5, 1200.0),
            (1.0e-5, 0.0),
        ],
        "uncertainty_contributions": [
            (C3, U3),
            ((0.3171, -2.5), (1.5, 0.0031)),
            ((1.0e-3, 4.0e3, 7.0), (3.0e3, 2.0e-4, 0.011)),
        ],
        "contribution_shares": [
            (C3, U3),
            ((0.3171, -2.5), (1.5, 0.0031)),
            ((1.0e-3, 4.0e3, 7.0), (3.0e3, 2.0e-4, 0.011)),
        ],
        "relative_uncertainty_power_model": [
            ((2.0, -1.5, 0.5), X3, (0.0371, 0.0213, 0.0157)),
            ((1.0,), (4.4,), (0.13,)),
            ((3.0, 0.5), (0.31, 91.5), (0.0041, 2.5)),
        ],
        "coverage_factor_trapezoidal": [
<<<<<<< HEAD
            (0.9545, 0.31),
            (0.6827, 0.9),
            (0.99, 0.0),
            (0.3, 0.5),
        ],
        "coverage_probability_trapezoidal": [
            (1.1, 0.31),
            (0.6, 0.9),
            (1.5, 0.0),
            (0.05, 0.5),
        ],
        "coverage_factor_arcsine": [(0.9545,), (0.6827,), (0.99,), (0.01,)],
        "coverage_region_probability": [
            (1.37, 2),
            (2.31, 5),
            (3.1, 12),
            (0.5, 1),
            (4.7, 30),
        ],
        "coverage_region_factor": [
            (0.9545, 2),
            (0.6827, 5),
            (0.99, 12),
            (0.5, 1),
            (0.9, 30),
        ],
=======
            (0.95317, 0.31), (0.68137, 0.9), (0.99137, 0.0), (0.30137, 0.5)],
        "coverage_probability_trapezoidal": [(1.1, 0.31), (0.6, 0.9), (1.5, 0.0), (0.05, 0.5)],
        "coverage_factor_arcsine": [(0.95317,), (0.68137,), (0.99137,), (0.01317,)],
        "coverage_region_probability": [(1.37, 2), (2.31, 5), (3.1, 12), (0.5, 1), (4.7, 30)],
        "coverage_region_factor": [
            (0.95317, 2), (0.68137, 5), (0.99137, 12), (0.51317, 1), (0.91317, 30)],
>>>>>>> origin/dev-001
        "gum_validation:d_low": [],
        "gum_validation:d_high": [],
        "gum_validation:delta": [],
        "gum_validation:passed": [],
    }
)
for f in ("mean", "standard_deviation", "standard_uncertainty", "degrees_of_freedom"):
    POINTS[f"type_a_evaluation:{f}"] = [(v,) for v in TYPE_A]
POINTS["type_a_covariance_of_means"] = list(zip(TYPE_A, TYPE_A_Y, strict=True))
POINTS["type_a_correlation"] = list(zip(TYPE_A, TYPE_A_Y, strict=True))
for f in MC_FIELDS:
    POINTS[f"mc_summary:{f}"] = [(v, (p,)) for v, p in MCV]
for g in GV:
    for f in ("d_low", "d_high", "delta", "passed"):
        POINTS[f"gum_validation:{f}"].append(
            ((g[0], g[1], g[2], g[3], g[4]), (float(g[5]),))
        )
for m, pts in MODEL_POINTS.items():
    n = NIN[m]
    for i in range(n):
        POINTS[f"sensitivity_coefficients:{m}:c{i}"] = [(x,) for x in pts]
    POINTS[f"sensitivity_coefficients:{m}:y"] = [(x,) for x in pts]
    uu = tuple(0.0171 + 0.0031 * i for i in range(n))
    POINTS[f"second_order_standard_uncertainty:{m}"] = [(x, uu) for x in pts]
    nus = tuple(5.5 + 3.0 * i for i in range(n))
    for f in (
        "y",
        "combined_standard_uncertainty",
        "effective_degrees_of_freedom",
        "coverage_factor",
        "expanded_uncertainty",
    ):
        POINTS[f"uncertainty_budget:{m}:{f}"] = [
            (x, uu, nus, (0.9545,)) for x in pts[:1]
        ]
    if n >= 2:
        for f in DERIV_FIELDS:
            POINTS[f"mixed_derivatives:{m}:0:{n - 1}:{f}"] = [(x,) for x in pts]

# Each output entry has its own independently evaluated reference and scale.
for fn in ("uncertainty_contributions", "contribution_shares"):
    rows = POINTS.pop(fn)
    POINTS[f"{fn}:return"] = rows
    for i in range(max(len(g[0]) for g in rows)):
        POINTS[f"{fn}:{i}"] = [g for g in rows if len(g[0]) > i]
for model, pts in MODEL_POINTS.items():
    n = NIN[model]
    u = tuple(0.0171 + 0.0031*i for i in range(n))
    nu = tuple(5.5 + 3.0*i for i in range(n))
    for i in range(n):
        POINTS[f"uncertainty_budget:{model}:c{i}"] = [(pts[0], u, nu, (0.9545,))]
for m, c, v in (
    (1, (0.7131, -2.4137, 5.3171), V3),
    (2, (0.7131, -2.4137, 1.3171, 0.371), (0.71, 0.13, 0.13, 1.31)),
    (3, (0.7131, -2.4137, 1.3171, 0.371, -0.57, 2.31), (0.71, 0.13, 0.13, 1.31)),
):
    for i in range(m*m):
        POINTS.setdefault(f"output_covariance:{i}", []).append((c, v, (float(m),)))
    # Independent positive-definite output covariance input.
    cov = tuple(0.7131 + 0.31*i if i == j else 0.0713
                for i in range(m) for j in range(m))
    for i in range(m*m):
        POINTS.setdefault(f"output_correlation:{i}", []).append((cov, (), (float(m),)))

ORACLES = {
    "normal_cdf": lambda a: mp.ncdf(a[0]),
    "normal_quantile": lambda a: mp.sqrt(2)*mp.erfinv(2*a[0]-1),
    "student_t_cdf": lambda a: tcdf(a[0], a[1]),
    "student_t_quantile": lambda a: tquantile(a[0], a[1]),
    "coverage_factor": lambda a: coverage_k(a[0], a[1]),
    "coverage_probability": lambda a: coverage_p(a[0], a[1]),
    "expanded_uncertainty": lambda a: a[0] * coverage_k(a[1], a[2]),
    "type_b_degrees_of_freedom": lambda a: 1 / (2 * a[0] ** 2),
    "combined_standard_uncertainty": lambda g: combined(g[0], g[1]),
    "combined_standard_uncertainty_correlated": lambda g: mp.sqrt(
        combined_cov(g[0], corr_to_cov(g[1], g[2]))
    ),
<<<<<<< HEAD
    "combined_standard_uncertainty_covariance": lambda g: mp.sqrt(
        fm.combined_cov(g[0], g[1])
    ),
    "effective_degrees_of_freedom": lambda g: fm.effective_dof(g[0], g[1], g[2]),
=======
    "combined_standard_uncertainty_covariance": lambda g: mp.sqrt(combined_cov(g[0], g[1])),
    "effective_degrees_of_freedom": lambda g: effective_dof(g[0], g[1], g[2]),
>>>>>>> origin/dev-001
    "type_b_rectangular": lambda a: a[0] / mp.sqrt(3),
    "type_b_triangular": lambda a: a[0] / mp.sqrt(6),
    "type_b_arcsine": lambda a: a[0] / mp.sqrt(2),
    "type_b_trapezoidal": lambda a: a[0] * mp.sqrt((1 + a[1] ** 2) / 6),
    "type_b_curvilinear_trapezoidal": lambda a: mp.sqrt(a[0] ** 2 / 3 + a[1] ** 2 / 9),
    "uncertainty_contributions": lambda g: combined(g[0], g[1]),
    "contribution_shares": lambda g: combined(g[0], g[1]),
    "relative_uncertainty_power_model": lambda g: mp.sqrt(
        mp.fsum((p * u / x) ** 2 for p, x, u in zip(g[0], g[1], g[2], strict=True))
    ),
    "coverage_factor_trapezoidal": lambda a: _trap_k(a[0], a[1]),
    "coverage_probability_trapezoidal": lambda a: _trap_p(a[0], a[1]),
    "coverage_factor_arcsine": lambda a: mp.sin(a[0] * mp.pi / 2) * mp.sqrt(2),
    "coverage_region_probability": lambda a: _chi2_cdf(a[0], a[1]),
    "coverage_region_factor": lambda a: _region_k(a[0], a[1]),
    "type_a_covariance_of_means": lambda g: (
        _sxy(g[0], g[1])[0] / (len(g[0]) * (len(g[0]) - 1))
    ),
    "type_a_correlation": lambda g: (
        _sxy(g[0], g[1])[0] / mp.sqrt(_sxy(g[0], g[1])[1] * _sxy(g[0], g[1])[2])
    ),
}
# Arguments that are integers or settings and are not perturbed for the scale.
NO_SCALE = {"coverage_region_probability": {1}, "coverage_region_factor": {1}}


def _mean_sd(v: list[mp.mpf]) -> tuple[mp.mpf, mp.mpf]:
    n = len(v)
    m = mp.fsum(v) / n
    return m, mp.sqrt(mp.fsum((x - m) ** 2 for x in v) / (n - 1))


def _sxy(x: list[mp.mpf], y: list[mp.mpf]) -> tuple[mp.mpf, mp.mpf, mp.mpf]:
    mx, my = mp.fsum(x) / len(x), mp.fsum(y) / len(y)
    return (
        mp.fsum((a - mx) * (b - my) for a, b in zip(x, y, strict=True)),
        mp.fsum((a - mx) ** 2 for a in x),
        mp.fsum((b - my) ** 2 for b in y),
    )


def _trap_k(p: mp.mpf, b: mp.mpf) -> mp.mpf:
    u = mp.sqrt((1 + b * b) / 6)
    x = p * (1 + b) / 2 if p <= 2 * b / (1 + b) else 1 - mp.sqrt((1 - p) * (1 - b * b))
    return x / u


def _trap_p(k: mp.mpf, b: mp.mpf) -> mp.mpf:
    x = k * mp.sqrt((1 + b * b) / 6)
    if x >= 1:
        return mp.mpf(1)
    return 2 * x / (1 + b) if x <= b else 1 - (1 - x) ** 2 / (1 - b * b)


def _chi2_cdf(k: mp.mpf, m: mp.mpf) -> mp.mpf:
    return mp.gammainc(m / 2, 0, k * k / 2, regularized=True)


def _region_k(p: mp.mpf, m: mp.mpf) -> mp.mpf:
    lo, hi = mp.mpf(0), mp.mpf(64)
    for _ in range(220):
        mid = (lo + hi) / 2
        if _chi2_cdf(mid, m) < p:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def _delta(u: mp.mpf, n: int) -> mp.mpf:
    return mp.mpf(10) ** (mp.floor(mp.log10(u)) - (n - 1)) / 2


def _gv(key: str, g: list[list[mp.mpf]]) -> mp.mpf:
    y, ue, lo, hi, um = g[0]
    n = int(g[1][0])
    dl, dh, de = abs(y - ue - lo), abs(y + ue - hi), _delta(um, n)
    return {
        "d_low": dl,
        "d_high": dh,
        "delta": de,
        "passed": mp.mpf(int(dl <= de and dh <= de)),
    }[key]


def _budget(m: str, f: str, g: list[list[mp.mpf]]) -> mp.mpf:
    x, u, nu, p = g
    c = [derivative(m, x, unit_orders(len(x), i)) for i in range(len(x))]
    if f.startswith("c") and f[1:].isdigit():
        return c[int(f[1:])]
    if f == "y":
        return model_value(m, x)
    uc = combined(c, u)
    if f == "combined_standard_uncertainty":
        return uc
    neff = effective_dof(c, u, nu)
    if f == "effective_degrees_of_freedom":
        return neff
    k = coverage_k(p[0], neff)
    return k if f == "coverage_factor" else k * uc


def _summary_ctx(parts: list[str], g: list[list[mp.mpf]]) -> mp.mpf:
    """Evaluate summary and validation fields."""
    fn = parts[0]
    if fn == "type_a_evaluation":
        n = len(g[0])
        mean, sd = _mean_sd(g[0])
        return {
            "mean": mean,
            "standard_deviation": sd,
            "standard_uncertainty": sd / mp.sqrt(n),
            "degrees_of_freedom": mp.mpf(n - 1),
        }[parts[1]]
    if fn == "mc_summary":
        v, p = sorted(g[0]), g[1][0]
        mean, sd = _mean_sd(v)
        # Rounded probability rank q; symmetric r and shortest span of q gaps.
        n = len(v)
        q = int(mp.floor(p*n + mp.mpf("0.5")))
        r = (n-q+1)//2
        start = min(range(n-q), key=lambda i: v[i+q]-v[i])
        return {"mean": mean, "standard_uncertainty": sd,
                "symmetric_low": v[r-1], "symmetric_high": v[r+q-1],
                "shortest_low": v[start], "shortest_high": v[start+q]}[parts[1]]
    if fn == "gum_validation":
        return _gv(parts[1], g)
    raise KeyError(parts[0])


def _buffer_ctx(parts: list[str], g: list[list[mp.mpf]]) -> mp.mpf:
    """Independent formula for one writable output entry."""
    fn = parts[0]
    if fn in {"uncertainty_contributions", "contribution_shares"}:
        if parts[1] == "return":
            return combined(g[0], g[1])
        i = int(parts[1])
        a = [abs(c) * u for c, u in zip(g[0], g[1], strict=True)]
        return a[i] if fn == "uncertainty_contributions" else a[i] ** 2 / mp.fsum(v*v for v in a)
    if fn in {"output_covariance", "output_correlation"}:
        m, index = int(g[2][0]), int(parts[1])
        i, j = divmod(index, m)
        if fn == "output_correlation":
            return g[0][index] / mp.sqrt(g[0][i*m+i] * g[0][j*m+j])
        n = len(g[0]) // m
        return mp.fsum(g[0][i*n+a] * g[1][a*n+b] * g[0][j*n+b]
                       for a in range(n) for b in range(n))
    raise KeyError(fn)


def _ctx(name: str, g: list[list[mp.mpf]]) -> mp.mpf:
    """Oracle of the keyed (function:model:field) rows."""
    parts = name.split(":")
    fn = parts[0]
    if fn in {"type_a_evaluation", "mc_summary", "gum_validation"}:
        return _summary_ctx(parts, g)
    if fn == "sensitivity_coefficients":
        x = g[0]
        return (model_value(parts[1], x) if parts[2] == "y" else
                derivative(parts[1], x, unit_orders(len(x), int(parts[2][1:]))))
    if fn == "second_order_standard_uncertainty":
<<<<<<< HEAD
        return mp.sqrt(
            fm.second_order_variance(parts[1], g[0], g[1], fm.sym_derivative)
        )
=======
        return mp.sqrt(second_variance(parts[1], g[0], g[1]))
>>>>>>> origin/dev-001
    if fn == "uncertainty_budget":
        return _budget(parts[1], parts[2], g)
    if fn == "mixed_derivatives":
        x, i, j = g[0], int(parts[2]), int(parts[3])
        a, b = DERIV_FIELDS[parts[4]]
        o = [0] * len(x)
        o[i] += a
        o[j] += b
        return (
            model_value(parts[1], x)
            if parts[4] == "value"
            else derivative(parts[1], x, o)
        )
    return _buffer_ctx(parts, g)


def groups_of(point: tuple) -> list[list[float]]:
    """Return argument groups; treat a flat point of scalars as one group."""
    if point and isinstance(point[0], tuple):
        return [[f32(v) for v in grp] for grp in point]
    return [[f32(v) for v in point]]


def oracle(name: str, g: list[list[float | mp.mpf]]) -> mp.mpf:
    """Oracle value of one function at the argument groups g."""
    m = [[mp.mpf(v) for v in grp] for grp in g]
    if name in ORACLES:
        # The old scalar functions take one flat list; the new ones take the groups.
        return ORACLES[name](m[0] if len(m) == 1 and name in FLAT else m)
    return _ctx(name, m)


FLAT = {n for n in ORACLES if n in POINTS and isinstance(POINTS[n][0][0], float)}


def _skip_scale(name: str, g: list[list[float]], gi: int, ei: int, v: float) -> bool:
    """Keep settings, integer dimensions and infinite degrees of freedom fixed."""
    if v in {INF, 0} or (len(g) == 1 and ei in NO_SCALE.get(name, set())):
        return True
    if name.startswith("mc_summary"):
        return gi == 1
    if name.startswith(("output_covariance", "output_correlation")):
        return gi == 2
    if name.startswith("uncertainty_budget"):
        return gi == 3
    return name.startswith("gum_validation") and (gi == 1 or (ei == 4 and name.endswith("delta")))


def scale(name: str, g: list[list[float]], o: mp.mpf) -> mp.mpf:
    """|o| + sum |a_i do/da_i| (the rounding of each argument), as in the fixture header."""
    if name.rsplit(":", maxsplit=1)[-1] in EXACT_FIELDS or mp.isinf(o):
        return mp.mpf(0)
    s = abs(o)
    for gi, grp in enumerate(g):
        for ei, v in enumerate(grp):
            if _skip_scale(name, g, gi, ei, v):
                continue

            def h(x: mp.mpf, gi: int = gi, ei: int = ei) -> mp.mpf:
                b = [[mp.mpf(w) for w in grp2] for grp2 in g]
                b[gi][ei] = x
                return oracle(name, b)

            s += abs(mp.mpf(v) * mp.diff(h, mp.mpf(v)))
    return s


def fixture_cells(stem: str, name: str, f: list[str]) -> list[str]:
    """Project a table row to the numerical call arguments."""
    if stem == "values":
        cells = [f[3]]
    elif stem == "type_a":
        cells = [f[2]] if name == "type_a_evaluation" else f[2:4]
    elif stem == "contributions":
        cells = f[2:5] if name == "relative_uncertainty_power_model" else [f[2], f[4]]
    elif stem in {"type_b", "coverage_shapes", "coverage_region"}:
        cells = [f[1]] if name in {
            "type_b_rectangular", "type_b_triangular", "type_b_arcsine",
            "coverage_factor_arcsine"} else f[1:3]
    elif stem == "gum_validation":
        cells = [f[2]]
    elif stem == "multivariate":
        a = f[2].split(",")
        cells = [",".join(a[2:]), a[1]]
    else:
        msg = f"no argument decoder for spec data {stem}"
        raise ValueError(msg)
    return cells


def fixture_keys() -> set[tuple[str, tuple[float, ...]]]:
    """Read main and every spec-named data table, including each target-type twin.

    Project table storage to the arguments actually passed to each function; output
    entry selectors and unused columns are not numerical inputs. Compare after both
    binary64 and binary32 rounding, not by decimal spelling.
    """
    paths = {ROOT / "tests/fixtures/values.tsv", ROOT / "tests/fixtures/values_f32.tsv"}
    for spec in (ROOT / "spec").glob("*.yaml"):
        for line in spec.read_text().splitlines():
            if line.startswith("fixture:"):
                path = (ROOT / "tests/fixtures" / line.split()[1]).resolve()
                paths.add(path)
                twin = path.with_name(path.stem + "_f32.tsv")
                if twin.exists():
                    paths.add(twin)
    keys = set()
    for path in sorted(paths):
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            name = f[0]
            # Packed stochastic tables have no corresponding fresh group here.
            if name not in {n.split(":")[0] for n in POINTS}:
                continue
            stem = path.stem.removesuffix("_f32")
            cells = fixture_cells(stem, name, f)
            args = tuple(float(v) for cell in cells if cell != "-" for v in cell.split(","))
            keys.add((name, args))
            keys.add((name, tuple(f32(v) for v in args)))
    return keys


def upstream(src: str | None, name: str, a: list[float]) -> str:
    """Upstream value as text, or `-` when there is none."""
    if src is None:
        return "-"
    sys.path.insert(0, src)
    try:
        stats = importlib.import_module("scipy.stats")
    except ImportError:
        return "-"
    funcs = {"normal_cdf": stats.norm.cdf, "normal_quantile": stats.norm.ppf}
    if name not in funcs:
        return "-"
    return repr(float(funcs[name](a[0])))


# Fresh stochastic/matrix cases are independent definitions, never crate calls.
# Decimal arguments are exact dyadics; raw words are decimal integers, not floats.
def _words(seed: int, count: int) -> list[int]:
    mask = (1 << 64) - 1
    out = []
    for _ in range(count):
        seed = (seed + 0x9E3779B97F4A7C15) & mask
        z = ((seed ^ (seed >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        out.append(z ^ (z >> 31))
    return out


def _uniform(word: int, precision: int) -> mp.mpf:
    used = 52 if precision == 64 else 23
    return mp.mpf(2 * (word >> (64 - used)) + 1) / (1 << (used + 1))


def _fresh_summary(values: list[mp.mpf], p: mp.mpf) -> list[mp.mpf]:
    v = sorted(values)
    n = len(v)
    q = int(mp.floor(p * n + mp.mpf("0.5")))
    r = (n - q + 1) // 2
    start = min(range(n - q), key=lambda i: v[i + q] - v[i])
    mean, sd = _mean_sd(v)
    return [mean, sd, v[r - 1], v[r + q - 1], v[start], v[start + q]]


def fresh_replay_rows() -> list[str]:
    """Exact uniforms, high precision transforms/moments, and inverse-matrix ranks."""
    out = [
        f"# fresh stochastic/multivariate: mpmath {mp.__version__} 60 digits; no crate oracle"
    ]

    def emit(
        name: str, groups: list[list], values: list, *, exact: bool = False
    ) -> None:
        args = "|".join(
            ",".join(mp.nstr(v, 65) if isinstance(v, mp.mpf) else str(v) for v in g)
            for g in groups
        )
        scales = [
            0
            if exact or (i >= 6 and name.startswith("monte_carlo_adaptive"))
            else 1 + abs(v)
            for i, v in enumerate(values)
        ]
        out.append(
            "\t".join(
                [
                    f"{name}:0",
                    args,
                    ",".join(mp.nstr(v, 25) for v in values),
                    ",".join(mp.nstr(v, 25) for v in scales),
                    "-",
                ]
            )
        )

    seeds = [7319, 19087, 51031]
    for precision in (32, 64):
        words = [0, (1 << 64) - 1, 1 << 63, (1 << 41) - 1, 1 << 41]
        words += _words(seeds[0], 11)
        for word in words:
            emit(
                f"uniform_open:{precision}",
                [[word]],
                [_uniform(word, precision)],
                exact=True,
            )
        for seed in seeds:
            words = _words(seed, 520)
            u = [_uniform(w, precision) for w in words]
            normal = [
                mp.sqrt(-2 * mp.log(u[i])) * mp.cos(2 * mp.pi * u[i + 1])
                for i in range(0, 514, 2)
            ]
            for kind in range(4):
                t = u[0]
                # N(1.25, 0.75^2), U(-1.5,2.5), triangular(-1.5,-0.5,2.5), arcsine.
                value = [
                    mp.mpf("1.25") + mp.mpf(".75") * normal[0],
                    -mp.mpf("1.5") + 4 * t,
                    -mp.mpf("1.5") + mp.sqrt(4 * t)
                    if t < mp.mpf(".25")
                    else mp.mpf("2.5") - mp.sqrt(12 * (1 - t)),
                    mp.mpf(".5") + 2 * mp.sin(mp.pi * (t - mp.mpf(".5"))),
                ][kind]
                emit(f"sample:{precision}", [[seed, kind]], [value])
            # Identity and nontrivial affine model: y = 2*x0 - x1, independent uniforms.
            values = [
                2 * (-mp.mpf("1.5") + 4 * u[2 * i]) - (mp.mpf(".25") + 2 * u[2 * i + 1])
                for i in range(257)
            ]
            emit(
                f"monte_carlo_fixed:{precision}",
                [[seed]],
                _fresh_summary(values, mp.mpf(".75")),
            )
            # Cholesky factors known by construction, including rank-one and zero variance.
            for case, (a, b) in enumerate(
                [
                    (mp.mpf(".5"), mp.mpf(".75")),
                    (-mp.mpf(".5"), mp.mpf(".75")),
                    (mp.mpf(".5"), mp.mpf(0)),
                    (mp.mpf(0), mp.mpf(0)),
                ]
            ):
                # Each trial consumes two independent Box-Muller pairs.
                us = [_uniform(w, precision) for w in _words(seed, 4 * 257)]
                z = [
                    mp.sqrt(-2 * mp.log(us[i])) * mp.cos(2 * mp.pi * us[i + 1])
                    for i in range(0, len(us), 2)
                ]
                values = [
                    2 * (mp.mpf("1.25") + b * z[2 * i])
                    - (
                        -mp.mpf(".5")
                        + (
                            a * z[2 * i + 1]
                            if b == 0
                            else a * z[2 * i] + b * z[2 * i + 1]
                        )
                    )
                    for i in range(257)
                ]
                emit(
                    f"monte_carlo_fixed_correlated:{precision}",
                    [[seed, case]],
                    _fresh_summary(values, mp.mpf(".75")),
                )
        # A 10,000-word cycle gives identical batches, so the first possible stop is exact.
        # Dyadic uniforms and nonuniform widths keep shortest ranks stable in both types.
        cycle = [_uniform(w, precision) for w in _words(27183, 10000)]
        values = [4 * u - mp.mpf("1.5") for u in cycle] * 2
        summary = _fresh_summary(values, mp.mpf(".75"))
        delta = mp.mpf(".5") * 10 ** int(mp.floor(mp.log10(summary[1])))
        emit(
            f"monte_carlo_adaptive:{precision}", [[27183]], [*summary, 20000, 2, delta]
        )

    for nu in (mp.mpf(".75"), mp.mpf("1.5"), mp.mpf("7.5")):
        for t in (mp.mpf(-2), mp.mpf("-.25"), mp.mpf(".75"), mp.mpf(3)):
            tail = (
                mp.betainc(nu / 2, mp.mpf(".5"), 0, nu / (nu + t * t), regularized=True)
                / 2
            )
            emit("sample:student_rank", [[nu, t]], [tail if t < 0 else 1 - tail])

    _fresh_matrix_rows(emit)
    return out


def _fresh_matrix_rows(emit: Callable[..., None]) -> None:
    """Generate covariance and inverse-quadratic expectations in dimensions 1 to 3."""
    for m in (1, 2, 3):
        c = mp.matrix(
            [
                [mp.mpf((i + 1) * (j + 2) % 7 - 3) / 4 for j in range(3)]
                for i in range(m)
            ]
        )
        v = mp.matrix(
            [
                [2, mp.mpf(".25"), -mp.mpf(".5")],
                [mp.mpf(".25"), 1, mp.mpf(".125")],
                [-mp.mpf(".5"), mp.mpf(".125"), 3],
            ]
        )
        cov = c * v * c.T

        def flat(a: mp.matrix) -> list:
            return [a[i, j] for i in range(a.rows) for j in range(a.cols)]

        emit("output_covariance:fresh", [flat(c), flat(v), [m]], flat(cov))
        corr = [
            cov[i, j] / mp.sqrt(cov[i, i] * cov[j, j])
            for i in range(m)
            for j in range(m)
        ]
        emit("output_correlation:fresh", [flat(cov), [m]], corr)
        rows = [
            [
                mp.mpf(((i + 3) * (j + 5) * 17 + i * i * 3) % 101 - 50) / 8
                for j in range(m)
            ]
            for i in range(37)
        ]
        means = [mp.fsum(row[j] for row in rows) / len(rows) for j in range(m)]
        empirical = mp.matrix(
            [
                [
                    mp.fsum((r[i] - means[i]) * (r[j] - means[j]) for r in rows)
                    / (len(rows) - 1)
                    for j in range(m)
                ]
                for i in range(m)
            ]
        )
        trials = list(chain.from_iterable(rows))
        emit("mc_multivariate_summary:fresh", [trials, [m]], means + flat(empirical))
        # Use an inverse quadratic form, independent of the implementation's Cholesky solve.
        inverse = empirical**-1
        distances = sorted(
            [
                (mp.matrix(r) - mp.matrix(means)).T
                * inverse
                * (mp.matrix(r) - mp.matrix(means))
                for r in rows
            ],
            key=lambda a: a[0],
        )
        for p in (mp.mpf(".015625"), mp.mpf(".5"), mp.mpf(".75"), mp.mpf(".984375")):
            q = int(mp.floor(p * len(rows) + mp.mpf(".5")))
            emit(
                "mc_coverage_region_factor:fresh",
                [trials, means, flat(empirical), [m, p, q]],
                [mp.sqrt(distances[q - 1][0])],
            )


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
<<<<<<< HEAD
    ap.add_argument("--replay-only", action="store_true")
=======
    ap.add_argument("--check-duplicates", action="store_true")
>>>>>>> origin/dev-001
    ns = ap.parse_args()
    mp.mp.dps = 60
    if ns.replay_only:
        target = ROOT / "tests/sverif/generated/fresh_points.tsv"
        original = target.read_text().split("# fresh stochastic/multivariate:")[0]
        target.write_text(original + "\n".join(fresh_replay_rows()) + "\n")
        return
    keys = fixture_keys()
    for name, rows in POINTS.items():
        for raw in rows:
            flat = tuple(chain.from_iterable(groups_of(raw)))
            if any((name.split(":")[0], tuple(cast(v) for v in flat)) in keys
                   for cast in (float, f32)):
                msg = f"input of {name} is in the fixtures: {flat}"
                raise SystemExit(msg)
    if ns.check_duplicates:
        print("fresh arguments differ from all spec data in both target types")
        return
    out = []
    version = "none"
    if ns.upstream_src:
        try:
            sys.path.insert(0, ns.upstream_src)
            scipy = importlib.import_module("scipy")

            version = scipy.__version__
        except ImportError:
            version = "none"
    today = datetime.now(tz=UTC).date().isoformat()
    out.append(
        f"# generator: tools/sverif/fresh_points.py {today} "
        f"mpmath {mp.__version__} precision 60 digits upstream {version}"
    )
    out.append(
        "# columns: function; args (float32-exact decimals); oracle (17 digits); "
        "scale (unit eps); upstream or '-'"
    )
    for name, rows in POINTS.items():
        for raw in rows:
            g = groups_of(raw)
            flat = tuple(chain.from_iterable(g))
            o = oracle(name, g)
            sc = scale(name, g, o)
            a = flat
            args = "|".join(",".join(repr(v) for v in grp) or "-" for grp in g)
            row = [name, args, mp.nstr(o, 17), mp.nstr(sc, 17)]
            row.append(upstream(ns.upstream_src, name, list(a)))
            out.append("\t".join(row))
    out.extend(fresh_replay_rows())
    target = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
