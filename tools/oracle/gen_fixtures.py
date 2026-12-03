"""Writes the fixtures of ricemath-gum and their MANIFEST.

Run from the repository root (about 1 to 3 minutes):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when a float decision of the sampling mirror
differs from the exact one in a written row, or when a row cannot be computed.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import platform
import sys
from typing import TYPE_CHECKING, Any

import mpmath
import numpy as np
import scipy
import scipy.stats
import sympy

if TYPE_CHECKING:
    from collections.abc import Callable

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
# The oracle modules of this folder (python3 -I does not put the folder of the script on the
# path, so the path is set first).
fm = importlib.import_module("formulas")
mirror = importlib.import_module("mirror")
sampling = importlib.import_module("sampling")

# A value of the oracle: an mpmath number, a numpy float or a Python float.
Num = mpmath.mpf | np.floating | float

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
DPS = 60
S_TOL = mpmath.mpf(10) ** -40
INF = float("inf")
NAN = float("nan")
K_MIN = 16
K_SPECIAL = 64  # normal_cdf, model_value, sensitivity_coefficients, sample (not measured)
K_ITER = 256  # quantiles, t distribution, coverage, budget (not measured)
K_DERIV = 128  # mixed_derivatives, second_order_standard_uncertainty (not measured)
K_STAT = 6  # Monte Carlo rows with a fixed number of trials: standard errors
K_ADAPT = 4  # adaptive Monte Carlo rows: numerical tolerances
COLUMNS = ["function", "variant", "n", "args", "error", "unit", "o", "o_dec", "scale", "k", "x"]
SOURCES = [
    "tools/oracle/formulas.py",
    "tools/oracle/models.py",
    "tools/oracle/mirror.py",
    "tools/oracle/sampling.py",
    "tools/oracle/gen_fixtures.py",
]
GOLDEN = 0.6180339887498949
QUAD_NU = (1.0, 3.0, 10.0, 100.0)  # route S of student_t_cdf (quadrature: slow)


class Typ:
    """One float type: numpy type, significand bits, epsilon, limits, file name."""

    def __init__(self, t: type[np.floating]) -> None:
        """Bind the numpy type."""
        self.t = t
        self.f32 = t is np.float32
        info = np.finfo(t)
        self.eps = float(info.eps)
        self.max = float(info.max)
        self.tiny = float(info.tiny)
        self.mantissa = 24 if self.f32 else 53
        self.name = "values_f32.tsv" if self.f32 else "values.tsv"

    def r(self, v: float) -> float:
        """Round a value to the type (exact as a Python float)."""
        return float(self.t(v))

    def rs(self, vs: list[float]) -> list[float]:
        """Round a list of values to the type."""
        return [self.r(v) for v in vs]


def mpf(v: float) -> Num:
    """Return the exact value of a float as an mpmath number (inf stays inf)."""
    return mpmath.mpf(v)


def text(v: float) -> str:
    """Return the shortest round-trip text of a float."""
    return repr(float(v))


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two that is at least v (at least K_MIN)."""
    k = K_MIN
    while k < v:
        k *= 2
    return k


class Gen:
    """The rows of one fixture file."""

    def __init__(self, typ: Typ) -> None:
        """Start an empty file for a type."""
        self.typ = typ
        self.rows: list[dict[str, Any]] = []
        self.s_diff = mpmath.mpf(0)
        self.s_rows = 0
        self.dropped = 0
        self.x_dropped = 0
        self.flips = 0
        self.mirror_err: dict[str, float] = {}

    # ------------------------------------------------------------ row helpers

    def add(self, function: str, variant: str, n: int | None, args: list[float], **kw: Num) -> None:
        """Add one row; kw: error, o (mpf), scale, k, x, unit, s (route S value), m (mirror)."""
        o = kw.get("o")
        error = kw.get("error", "-")
        row = {
            "function": function,
            "variant": variant,
            "n": "-" if n is None else str(n),
            "args": "-" if not args else ",".join(text(a) for a in args),
            "error": error,
            "unit": kw.get("unit", "eps"),
            "o": o,
            "scale": kw.get("scale", 0.0),
            "k": kw.get("k", K_MIN),
            "x": None,
        }
        if error == "-":
            if o is None:
                raise ValueError(function + " " + variant)
            if mpmath.isinf(o):
                row["scale"] = 0.0
            elif o != 0 and abs(o) < self.typ.tiny:
                self.dropped += 1
                return
            s = kw.get("s")
            if s is not None and not mpmath.isinf(o):
                self.s_rows += 1
                d = abs(s - o) / max(abs(o), mpf(row["scale"]), mpmath.mpf(1) if o == 0 else 0)
                self.s_diff = max(self.s_diff, d)
                if d > S_TOL:
                    msg = f"routes O and S differ: {function} {variant} {args}: {o} {s}"
                    raise SystemExit(msg)
            x = kw.get("x")
            if x is not None and not mpmath.isinf(o):
                xf = float(x)
                if math.isfinite(xf) and abs(xf - float(o)) <= 1e-6 * max(row["scale"], 1e-300):
                    row["x"] = xf
                else:
                    self.x_dropped += 1
            m = kw.get("m")
            if m is not None and not mpmath.isinf(o):
                unit = self.typ.eps * row["scale"]
                err = 0.0 if unit == 0 else float(abs(mpf(float(m)) - o)) / unit
                self.mirror_err[function] = max(self.mirror_err.get(function, 0.0), err)
        self.rows.append(row)

    def cond(
        self, f: Callable[..., Num], args: list[Any], o: Num, skip: tuple[int, ...] = ()
    ) -> float:
        """Return |o| + sum_k |a_k d o / d a_k| (the rounding of each argument)."""
        s = abs(o)
        for k, a in enumerate(args):
            if k in skip or a == 0 or mpmath.isinf(a):
                continue

            def g(v: Num, k: int = k) -> Num:
                b = list(args)
                b[k] = v
                return f(*b)

            s += abs(a * mpmath.diff(g, a))
        return float(s)

    # ------------------------------------------------------------ the functions

    def combine(self, rng: np.random.Generator) -> None:
        """Rows of the three combine functions."""
        typ, t = self.typ, self.typ.t
        big, small = (1e200, 1e-200) if not typ.f32 else (1e30, 1e-30)
        sets: list[tuple[str, list[float], list[float]]] = []
        for n in (1, 2, 3, 5, 8, 13, 20):
            for rep in range(3):
                c = list(rng.choice([-1, 1], n) * 10 ** rng.uniform(-3, 3, n))
                u = list(10 ** rng.uniform(-4, 1, n))
                sets.append((f"random{rep}", c, u))
        sets += [
            ("huge", [big, -2 * big, 0.5], [3.0, 1.0, 2 * big]),
            ("tiny", [small, small, -small], [1.0, 2.0, 3.0]),
            ("zeros", [0.0, 2.0, 0.0], [5.0, 0.0, 1.0]),
            ("dominant", [1e10, 1.0, -1.0], [1.0, 1.0, 1.0]),
            ("equal", [1.0] * 20, [0.1] * 20),
            ("all_zero", [0.0, 0.0], [1.0, 2.0]),
        ]
        for name, c0, u0 in sets:
            c, u = typ.rs(c0), typ.rs(u0)
            o = fm.combined([mpf(v) for v in c], [mpf(v) for v in u])
            s = fm.frac_sqrt(
                sum((fm.Fraction(a) * fm.Fraction(b)) ** 2 for a, b in zip(c, u, strict=True))
            )
            scale = 3 * float(o)
            xv = np.sqrt(np.sum((np.array(c) * np.array(u)) ** 2))
            self.add(
                "combined_standard_uncertainty",
                name,
                len(c),
                c + u,
                o=o,
                s=s,
                scale=scale,
                x=xv,
                m=mirror.combined(c, u, t),
            )
        e = "combined_standard_uncertainty"
        self.add(e, "empty", 0, [], error="InvalidInput:c")
        self.add(e, "nan_c", 2, [1.0, NAN, 1.0, 1.0], error="InvalidInput:c")
        self.add(e, "inf_c", 1, [INF, 1.0], error="InvalidInput:c")
        self.add(e, "short_u", 2, [1.0, 1.0, 1.0], error="InvalidInput:u")
        self.add(e, "negative_u", 2, [1.0, 1.0, 1.0, -1.0], error="InvalidInput:u")
        self.add(e, "nan_u", 1, [1.0, NAN], error="InvalidInput:u")
        over = 1e300 if not typ.f32 else 1e30
        self.add(e, "overflow", 1, [over, over], error="NoValue")
        self.correlated(rng)
        self.covariance(rng)

    def _random_corr(self, rng: np.random.Generator, n: int) -> list[float]:
        """Return a random correlation matrix (row-major, symmetric bit for bit)."""
        a = rng.normal(size=(n, n + 2))
        g = a @ a.T
        d = np.sqrt(np.diag(g))
        r = g / np.outer(d, d)
        r = np.round(r, 6)
        out = [[0.0] * n for _ in range(n)]
        for i in range(n):
            out[i][i] = 1.0
            for j in range(i + 1, n):
                out[i][j] = out[j][i] = self.typ.r(float(r[i, j]))
        return [v for row in out for v in row]

    def _corr_row(self, name: str, c: list[float], u: list[float], r: list[float]) -> None:
        typ, t = self.typ, self.typ.t
        n = len(c)
        cm, um, rm = [mpf(v) for v in c], [mpf(v) for v in u], [mpf(v) for v in r]
        var = fm.combined_cov(cm, fm.corr_to_cov(um, rm))
        fn = "combined_standard_uncertainty_correlated"
        if var < 0:
            self.add(fn, name, n, c + u + r, error="NoValue")
            return
        o = mpmath.sqrt(var)
        exact = sum(
            (
                fm.Fraction(c[i])
                * fm.Fraction(c[j])
                * fm.Fraction(u[i])
                * fm.Fraction(u[j])
                * fm.Fraction(r[i * n + j])
                for i in range(n)
                for j in range(n)
            ),
            fm.Fraction(0),
        )
        s = fm.frac_sqrt(exact)
        scale = self._quad_scale(cm, um, rm, o)
        cu = np.array(c) * np.array(u)
        xv = np.sqrt(cu @ np.array(r).reshape(n, n) @ cu) if n else 0.0
        self.add(
            fn, name, n, c + u + r, o=o, s=s, scale=scale, x=xv, m=mirror.correlated(c, u, r, t)
        )
        _ = typ

    def _quad_scale(self, c: list[Any], u: list[Any], r: list[Any], o: Num) -> float:
        """Return |o| + sum |a d o/d a| for u_c = sqrt(sum c_i c_j u_i u_j r_ij)."""
        n = len(c)
        tt = [c[i] * u[i] for i in range(n)]
        if o == 0:
            return 0.0
        acc = mpmath.mpf(0)
        for k in range(n):
            row = mpmath.fsum(tt[j] * r[k * n + j] for j in range(n))
            acc += 4 * abs(tt[k] * row)  # c_k and u_k
        acc += mpmath.fsum(abs(tt[i] * tt[j] * r[i * n + j]) for i in range(n) for j in range(n))
        return float(abs(o) + acc / (2 * o))

    def correlated(self, rng: np.random.Generator) -> None:
        """Rows of combined_standard_uncertainty_correlated."""
        typ = self.typ
        for n in (1, 2, 3, 5, 8):
            for rep in range(3):
                c = typ.rs(list(rng.choice([-1, 1], n) * 10 ** rng.uniform(-2, 2, n)))
                u = typ.rs(list(10 ** rng.uniform(-3, 1, n)))
                self._corr_row(f"random{rep}", c, u, self._random_corr(rng, n))
        big = 1e200 if not typ.f32 else 1e30
        self._corr_row("identity", [3.0, 4.0], [1.0, 1.0], [1.0, 0.0, 0.0, 1.0])
        self._corr_row("full_cancel", [1.0, -1.0], [0.5, 0.5], [1.0, 1.0, 1.0, 1.0])
        self._corr_row("near_cancel", [1.0, -1.0], [0.5, 0.5], typ.rs([1.0, 0.999, 0.999, 1.0]))
        self._corr_row("negative_corr", [2.0, 3.0], [1.5, 0.25], typ.rs([1.0, -0.75, -0.75, 1.0]))
        self._corr_row("huge", [big, big], [2.0, 1.0], typ.rs([1.0, 0.5, 0.5, 1.0]))
        self._corr_row(
            "not_psd",
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            typ.rs([1.0, -0.9, -0.9, -0.9, 1.0, -0.9, -0.9, -0.9, 1.0]),
        )
        f = "combined_standard_uncertainty_correlated"
        eye = [1.0, 0.0, 0.0, 1.0]
        self.add(f, "short_r", 2, [1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0], error="InvalidInput:r")
        self.add(f, "diag_r", 2, [1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.5], error="InvalidInput:r")
        self.add(f, "big_r", 2, [1.0, 1.0, 1.0, 1.0, 1.0, 1.5, 1.5, 1.0], error="InvalidInput:r")
        self.add(f, "asym_r", 2, [1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 0.25, 1.0], error="InvalidInput:r")
        self.add(f, "nan_r", 2, [1.0, 1.0, 1.0, 1.0, 1.0, NAN, NAN, 1.0], error="InvalidInput:r")
        self.add(f, "nan_c", 2, [NAN, 1.0, 1.0, 1.0, *eye], error="InvalidInput:c")
        self.add(f, "negative_u", 2, [1.0, 1.0, -1.0, 1.0, *eye], error="InvalidInput:u")

    def covariance(self, rng: np.random.Generator) -> None:
        """Rows of combined_standard_uncertainty_covariance."""
        typ, t = self.typ, self.typ.t
        fn = "combined_standard_uncertainty_covariance"
        cases: list[tuple[str, list[float], list[float]]] = []
        for n in (1, 2, 3, 5, 8):
            for rep in range(3):
                c = typ.rs(list(rng.choice([-1, 1], n) * 10 ** rng.uniform(-2, 2, n)))
                u = 10 ** rng.uniform(-3, 1, n)
                r = np.array(self._random_corr(rng, n)).reshape(n, n)
                v = np.outer(u, u) * r
                vv = [[0.0] * n for _ in range(n)]
                for i in range(n):
                    vv[i][i] = typ.r(float(v[i, i]))
                    for j in range(i + 1, n):
                        vv[i][j] = vv[j][i] = typ.r(float(v[i, j]))
                cases.append((f"random{rep}", c, [x for row in vv for x in row]))
        big = 1e150 if not typ.f32 else 1e18
        cases += [
            ("diagonal", [1.0, 1.0], [9.0, 0.0, 0.0, 16.0]),
            ("huge", [big, -big], typ.rs([4.0, 1.0, 1.0, 9.0])),
            ("zero_c", [0.0, 0.0], [1.0, 0.5, 0.5, 1.0]),
            ("zero_v", [1.0, 2.0], [0.0, 0.0, 0.0, 0.0]),
            ("not_psd", [1.0, -1.0], [1.0, 2.0, 2.0, 1.0]),
        ]
        for name, c, v in cases:
            n = len(c)
            cm, vm = [mpf(x) for x in c], [mpf(x) for x in v]
            var = fm.combined_cov(cm, vm)
            if var < 0:
                self.add(fn, name, n, c + v, error="NoValue")
                continue
            o = mpmath.sqrt(var)
            s = fm.frac_sqrt(fm.exact_variance(c, v))
            ones = [mpmath.mpf(1)] * n
            if o == 0:
                scale = 0.0
            else:
                acc = mpmath.mpf(0)
                for k in range(n):
                    acc += 2 * abs(cm[k] * mpmath.fsum(cm[j] * vm[k * n + j] for j in range(n)))
                acc += mpmath.fsum(
                    abs(cm[i] * cm[j] * vm[i * n + j]) for i in range(n) for j in range(n)
                )
                scale = float(o + acc / (2 * o))
            _ = ones
            ca = np.array(c)
            xv = np.sqrt(ca @ np.array(v).reshape(n, n) @ ca)
            self.add(fn, name, n, c + v, o=o, s=s, scale=scale, x=xv, m=mirror.covariance(c, v, t))
        self.add(fn, "short_v", 2, [1.0, 1.0, 1.0, 0.0, 0.0], error="InvalidInput:v")
        self.add(fn, "negative_diag", 2, [1.0, 1.0, -1.0, 0.0, 0.0, 1.0], error="InvalidInput:v")
        self.add(fn, "asym_v", 2, [1.0, 1.0, 1.0, 0.5, 0.25, 1.0], error="InvalidInput:v")
        self.add(fn, "inf_v", 1, [1.0, INF], error="InvalidInput:v")
        self.add(fn, "empty", 0, [], error="InvalidInput:c")

    def models(self) -> None:
        """Rows model_value (the test models) and splitmix64 (the test random source)."""
        for name, points in MODEL_POINTS.items():
            for pi, x0 in enumerate(points):
                x = self.typ.rs(list(x0))
                xm = [mpf(v) for v in x]
                o = fm.model_value(name, xm)
                if not mpmath.isfinite(o):
                    continue
                scale = self.cond(lambda *v, name=name: fm.model_value(name, v), xm, o)
                self.add("model_value", f"{name}/p{pi}", len(x), x, o=o, scale=scale, k=K_SPECIAL)
        for seed in (0, 1, 42, 2026):
            g = sampling.SplitMix64(seed)
            for i in range(3):
                v = g.next()
                for q in range(4):
                    part = (v >> (16 * q)) & 0xFFFF
                    self.add(
                        "splitmix64", f"s{seed}/i{i}/q{q}", None, [], o=mpf(part), scale=0.0, k=0
                    )

    def welch(self, rng: np.random.Generator) -> None:
        """Rows of the two Welch-Satterthwaite functions."""
        typ, t = self.typ, self.typ.t
        fn = "effective_degrees_of_freedom"
        cases: list[tuple[str, list[float], list[float], list[float]]] = []
        for n in (1, 2, 3, 5, 8):
            for rep in range(3):
                c = list(rng.choice([-1, 1], n) * 10 ** rng.uniform(-2, 2, n))
                u = list(10 ** rng.uniform(-3, 1, n))
                nu = [float(v) for v in rng.choice([1, 2, 4, 9, 19, 50, INF], n)]
                if rep == 2:
                    nu = [float(v) for v in rng.uniform(0.5, 30, n)]
                cases.append((f"random{rep}", c, u, nu))
        big = 1e100 if not typ.f32 else 1e10
        cases += [
            ("all_infinite", [1.0, 2.0], [0.5, 0.5], [INF, INF]),
            ("huge", [big, big], [1.0, 2.0], [3.0, 7.0]),
            (
                "tiny",
                [1e-100 if not typ.f32 else 1e-10, 1.0],
                [1.0, 1e-100 if not typ.f32 else 1e-10],
                [4.0, 5.0],
            ),
            ("one_term", [2.0, 0.0], [1.0, 1.0], [6.0, 1.0]),
            ("gum_like", [1.0, -1.0, 1.0], [0.25, 0.1, 0.05], [24.0, 5.0, 8.0]),
        ]
        for name, c0, u0, nu0 in cases:
            c, u, nu = typ.rs(c0), typ.rs(u0), typ.rs(nu0)
            n = len(c)
            o = fm.effective_dof([mpf(v) for v in c], [mpf(v) for v in u], [mpf(v) for v in nu])
            s = fm.effective_dof_exact(c, u, nu)
            if mpmath.isinf(o):
                self.add(fn, name, n, c + u + nu, o=o)
                continue
            if o > typ.max:
                self.add(fn, name, n, c + u + nu, error="NoValue")
                continue
            args = [mpf(v) for v in c + u + nu]

            def f(*a: Num, n: int = n) -> Num:
                return fm.effective_dof(a[:n], a[n : 2 * n], a[2 * n :])

            scale = self.cond(f, args, o)
            tt = (np.array(c) * np.array(u)) ** 2
            nn = np.array(nu)
            fin = np.isfinite(nn)
            xv = np.sum(tt) ** 2 / np.sum(tt[fin] ** 2 / nn[fin])
            self.add(
                fn,
                name,
                n,
                c + u + nu,
                o=o,
                s=s,
                scale=scale,
                x=xv,
                m=mirror.effective_dof(c, u, nu, t),
            )
        self.add(fn, "zero_terms", 2, [0.0, 1.0, 1.0, 0.0, 3.0, 3.0], error="NoValue")
        self.add(fn, "zero_nu", 1, [1.0, 1.0, 0.0], error="InvalidInput:nu")
        self.add(fn, "negative_nu", 2, [1.0, 1.0, 1.0, 1.0, 3.0, -2.0], error="InvalidInput:nu")
        self.add(fn, "nan_nu", 1, [1.0, 1.0, NAN], error="InvalidInput:nu")
        self.add(fn, "short_nu", 2, [1.0, 1.0, 1.0, 1.0, 3.0], error="InvalidInput:nu")
        self.add(fn, "negative_u", 1, [1.0, -1.0, 3.0], error="InvalidInput:u")
        self.add(fn, "empty", 0, [], error="InvalidInput:c")
        fb = "type_b_degrees_of_freedom"
        for r0 in (0.5, 0.25, 0.1, 0.05, 1 / 3, 0.01, 1e-6, 1e-150 if not typ.f32 else 1e-18, 2.0):
            r = typ.r(r0)
            o = 1 / (2 * mpf(r) ** 2)
            self.add(
                fb,
                "-",
                None,
                [r],
                o=o,
                s=mpmath.mpf(1) / (2 * mpf(r) * mpf(r)),
                scale=3 * float(o),
                x=1 / (2 * r * r),
                m=mirror.type_b_dof(r, t),
            )
        self.add(fb, "zero", None, [0.0], o=mpmath.inf)
        self.add(fb, "overflow", None, [1e-160 if not typ.f32 else 1e-20], error="NoValue")
        self.add(fb, "negative", None, [-0.1], error="InvalidInput:relative_uncertainty")
        self.add(fb, "nan", None, [NAN], error="InvalidInput:relative_uncertainty")
        self.add(fb, "inf", None, [INF], error="InvalidInput:relative_uncertainty")

    def normal(self) -> None:
        """Rows of normal_cdf and normal_quantile."""
        typ = self.typ
        zs = [
            -37.5,
            -30.0,
            -20.0,
            -10.0,
            -8.0,
            -5.0,
            -3.0,
            -2.0,
            -1.0,
            -0.5,
            -1e-8,
            0.0,
            1e-8,
            0.3,
            1.0,
            1.96,
            2.5,
            4.0,
            6.0,
            8.0,
            8.5,
        ]
        if typ.f32:
            zs = [z for z in zs if z > -13.5] + [-13.0, -12.0]
        for z0 in zs:
            z = typ.r(z0)
            zm = mpf(z)
            o = fm.ncdf(zm)
            scale = float(abs(o) + abs(zm * fm.npdf(zm)))
            s = fm.ncdf_quad(zm) if z0 >= -10 else None
            self.add(
                "normal_cdf",
                "-",
                None,
                [z],
                o=o,
                s=s,
                scale=scale,
                k=K_SPECIAL,
                x=scipy.stats.norm.cdf(z),
            )
        self.add("normal_cdf", "minus_inf", None, [-INF], o=mpmath.mpf(0))
        self.add("normal_cdf", "plus_inf", None, [INF], o=mpmath.mpf(1))
        self.add("normal_cdf", "nan", None, [NAN], error="InvalidInput:z")
        ps = [
            1e-300,
            1e-100,
            1e-30,
            1e-15,
            1e-8,
            1e-4,
            0.001,
            0.01,
            0.025,
            0.05,
            0.1,
            0.2,
            0.3,
            0.4,
            0.5,
            0.6,
            0.75,
            0.9,
            0.95,
            0.975,
            0.99,
            0.999,
            0.9999,
            1 - 2.0**-20,
            1 - 2.0**-40,
            1 - 2.0**-53,
        ]
        if typ.f32:
            ps = [p for p in ps if 1e-37 < p <= 1 - 2.0**-24] + [1e-37]
        for p0 in ps:
            p = typ.r(p0)
            pm = mpf(p)
            o = fm.nquantile(pm)
            scale = float(abs(o) + pm / fm.npdf(o))
            self.add(
                "normal_quantile",
                "-",
                None,
                [p],
                o=o,
                s=fm.nquantile_erfinv(pm),
                scale=scale,
                k=K_ITER,
                x=scipy.stats.norm.ppf(p),
            )
        for bad in (0.0, 1.0, -0.1, 1.5, NAN):
            self.add("normal_quantile", "bad", None, [bad], error="InvalidInput:p")

    def student_t(self) -> None:
        """Rows of student_t_cdf and student_t_quantile."""
        typ = self.typ
        nus = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 7.5, 10.0, 20.0, 50.0, 100.0, 1e3, 1e5, 1e7]
        ts = [
            -1e8,
            -1e4,
            -100.0,
            -20.0,
            -6.0,
            -3.0,
            -2.0,
            -1.0,
            -0.5,
            -1e-3,
            0.0,
            1e-6,
            0.3,
            1.0,
            2.5,
            5.0,
            30.0,
            1e3,
        ]
        for nu0 in nus:
            nu = typ.r(nu0)
            num = mpf(nu)
            for t0 in ts:
                tv = typ.r(t0)
                tm = mpf(tv)
                try:
                    o = fm.tcdf(tm, num)
                except (ValueError, mpmath.libmp.NoConvergence):
                    self.dropped += 1
                    continue
                nu_scale = 0 if nu0 == INF else abs(num * fm.dtcdf_dnu(tm, num))
                scale = float(abs(o) + abs(tm * fm.tpdf(tm, num)) + nu_scale)
                s = fm.tcdf_quad(tm, num) if nu0 in QUAD_NU and abs(t0) <= 6 else None
                self.add(
                    "student_t_cdf",
                    "-",
                    None,
                    [tv, nu],
                    o=o,
                    s=s,
                    scale=scale,
                    k=K_ITER,
                    x=scipy.stats.t.cdf(tv, nu),
                )
        f = "student_t_cdf"
        self.add(f, "minus_inf", None, [-INF, 3.0], o=mpmath.mpf(0))
        self.add(f, "plus_inf", None, [INF, 3.0], o=mpmath.mpf(1))
        self.add(f, "nan_t", None, [NAN, 3.0], error="InvalidInput:t")
        for bad in (0.0, -1.0, INF, NAN):
            self.add(f, "bad_nu", None, [1.0, bad], error="InvalidInput:nu")
        ps = [
            1e-10,
            1e-5,
            0.001,
            0.025,
            0.05,
            0.1,
            0.25,
            0.5,
            0.75,
            0.9,
            0.95,
            0.975,
            0.995,
            0.9999,
        ]
        for nu0 in nus:
            nu = typ.r(nu0)
            num = mpf(nu)
            for p0 in ps:
                p = typ.r(p0)
                pm = mpf(p)
                o = fm.tquantile(pm, num)
                if abs(o) > typ.max:
                    self.add("student_t_quantile", "overflow", None, [p, nu], error="NoValue")
                    continue
                dens = fm.tpdf(o, num)
                scale = float(abs(o) + pm / dens + abs(num * fm.dtcdf_dnu(o, num)) / dens)
                s = fm.tquantile_closed(pm, num)
                self.add(
                    "student_t_quantile",
                    "-",
                    None,
                    [p, nu],
                    o=o,
                    s=s,
                    scale=scale,
                    k=K_ITER,
                    x=scipy.stats.t.ppf(p, nu),
                )
        g = "student_t_quantile"
        for bad in (0.0, 1.0, NAN):
            self.add(g, "bad_p", None, [bad, 3.0], error="InvalidInput:p")
        for bad in (0.0, INF, NAN):
            self.add(g, "bad_nu", None, [0.5, bad], error="InvalidInput:nu")

    def coverage(self) -> None:
        """Rows of coverage_factor, expanded_uncertainty and coverage_probability."""
        typ = self.typ
        ps = [
            0.5,
            0.6826894921370859,
            0.9,
            0.95,
            0.9544997361036416,
            0.99,
            0.9973002039367398,
            0.999,
        ]
        nus = [1.0, 2.0, 3.0, 4.5, 5.0, 8.0, 10.0, 15.0, 20.0, 30.0, 50.0, 100.0, 1e3, 1e6, INF]
        for p0 in ps:
            p = typ.r(p0)
            pm = mpf(p)
            for nu0 in nus:
                nu = typ.r(nu0)
                num = mpf(nu)
                o = fm.coverage_factor(pm, num)
                q = (1 - pm) / 2
                dens = fm.npdf(o) if nu0 == INF else fm.tpdf(o, num)
                # The derivative contribution has a zero limit as nu tends to infinity.
                # Avoid forming infinity * zero in the oracle expression.
                nu_scale = (
                    0 if nu0 == INF else abs(num * fm.dtcdf_dnu(-o, num)) / dens
                )
                scale = float(abs(o) + q / dens + nu_scale)
                x = (
                    scipy.stats.norm.ppf((1 + p) / 2)
                    if nu0 == INF
                    else scipy.stats.t.ppf((1 + p) / 2, nu)
                )
                self.add("coverage_factor", "-", None, [p, nu], o=o, scale=scale, k=K_ITER, x=x)
                if p0 in (0.95, 0.99) and nu0 in (2.0, 10.0, INF):
                    for uc0 in (0.0, 1e-6, 0.37, 2.5e3):
                        uc = typ.r(uc0)
                        oo = o * mpf(uc)
                        self.add(
                            "expanded_uncertainty",
                            "-",
                            None,
                            [uc, p, nu],
                            o=oo,
                            scale=scale * uc,
                            k=K_ITER,
                            x=x * uc,
                        )
        f = "coverage_factor"
        for bad in (0.0, 1.0, -0.5, NAN):
            self.add(f, "bad_p", None, [bad, 5.0], error="InvalidInput:p")
        for bad in (0.0, -2.0, NAN):
            self.add(f, "bad_nu", None, [0.95, bad], error="InvalidInput:nu")
        g = "expanded_uncertainty"
        for bad in (-1.0, NAN, INF):
            self.add(g, "bad_uc", None, [bad, 0.95, 5.0], error="InvalidInput:u_c")
        self.add(g, "bad_p", None, [1.0, 1.0, 5.0], error="InvalidInput:p")
        self.add(g, "bad_nu", None, [1.0, 0.95, 0.0], error="InvalidInput:nu")
        self.coverage_probability_rows()

    def coverage_probability_rows(self) -> None:
        """Rows of coverage_probability."""
        typ = self.typ
        for k0 in (0.0, 0.5, 1.0, 1.96, 2.0, 2.576, 3.0, 4.0, 6.0, 10.0):
            k = typ.r(k0)
            km = mpf(k)
            for nu0 in (1.0, 2.0, 5.0, 10.0, 30.0, 1e4, INF):
                nu = typ.r(nu0)
                num = mpf(nu)
                o = fm.coverage_probability(km, num)
                dens = fm.npdf(km) if nu0 == INF else fm.tpdf(km, num)
                # The derivative contribution has a zero limit as nu tends to infinity.
                # Avoid forming infinity * zero in the oracle expression.
                nu_scale = 0 if nu0 == INF else abs(num * fm.dtcdf_dnu(-km, num))
                scale = float(abs(o) + 2 * abs(km * dens) + 2 * nu_scale)
                x = 1 - 2 * (scipy.stats.norm.cdf(-k) if nu0 == INF else scipy.stats.t.cdf(-k, nu))
                self.add(
                    "coverage_probability", "-", None, [k, nu], o=o, scale=scale, k=K_ITER, x=x
                )
        h = "coverage_probability"
        for bad in (-1.0, NAN):
            self.add(h, "bad_k", None, [bad, 5.0], error="InvalidInput:k")
        self.add(h, "inf_k", None, [INF, 5.0], o=mpmath.mpf(1))
        for bad in (0.0, NAN):
            self.add(h, "bad_nu", None, [2.0, bad], error="InvalidInput:nu")

    def _model_scale(self, name: str, x: list[Any], orders: list[int], o: Num) -> float:
        """Return |o| + sum_k |x_k d o / d x_k| of a model derivative (sympy)."""
        s = abs(o)
        for k, xk in enumerate(x):
            if xk == 0:
                continue
            od = list(orders)
            od[k] += 1
            s += abs(xk * fm.sym_derivative(name, x, od))
        return float(s)

    def dual(self) -> None:
        """Rows of sensitivity_coefficients (the value y and each coefficient c<i>)."""
        fn = "sensitivity_coefficients"
        for name, points in MODEL_POINTS.items():
            for pi, x0 in enumerate(points):
                x = self.typ.rs(list(x0))
                xm = [mpf(v) for v in x]
                n = len(x)
                y = fm.model_value(name, xm)
                if not mpmath.isfinite(y):
                    continue
                self.add(
                    fn,
                    f"{name}/p{pi}/y",
                    n,
                    x,
                    o=y,
                    k=K_SPECIAL,
                    scale=self._model_scale(name, xm, [0] * n, y),
                )
                for i in range(n):
                    od = fm.unit_orders(n, i)
                    o = fm.sym_derivative(name, xm, od)
                    s = fm.num_derivative(name, xm, od)
                    xc = complex_step(name, x, i)
                    self.add(
                        fn,
                        f"{name}/p{pi}/c{i}",
                        n,
                        x,
                        o=o,
                        s=s,
                        k=K_SPECIAL,
                        x=xc,
                        scale=self._model_scale(name, xm, od, o),
                    )
        self.add(fn, "linear/nan/y", 3, [1.0, NAN, 1.0], error="InvalidInput:x")
        self.add(fn, "log_ratio/negative/y", 3, [-1.0, 2.0, 1.0], error="NoValue")
        self.add(fn, "product/zero/c0", 3, [1.0, 1.0, 0.0], error="NoValue")

    def jet(self) -> None:
        """Rows of mixed_derivatives (10 fields for each pair i, j)."""
        fn = "mixed_derivatives"
        fields = {
            "value": (),
            "d_i": ("i",),
            "d_j": ("j",),
            "d_ii": ("i", "i"),
            "d_ij": ("i", "j"),
            "d_jj": ("j", "j"),
            "d_iii": ("i", "i", "i"),
            "d_iij": ("i", "i", "j"),
            "d_ijj": ("i", "j", "j"),
            "d_jjj": ("j", "j", "j"),
        }
        for name, points in MODEL_POINTS.items():
            x = self.typ.rs(list(points[0]))
            xm = [mpf(v) for v in x]
            n = len(x)
            pairs = sorted({(0, 0), (0, n - 1), (n - 1, n - 1), (min(1, n - 1), 0)})
            for i, j in pairs:
                for field, idx in fields.items():
                    od = fm.unit_orders(n, *[i if c == "i" else j for c in idx])
                    o = fm.sym_derivative(name, xm, od)
                    s = fm.num_derivative(name, xm, od) if sum(od) <= 2 else None
                    self.add(
                        fn,
                        f"{name}/i{i}/j{j}/{field}",
                        n,
                        x,
                        o=o,
                        s=s,
                        k=K_DERIV,
                        scale=self._model_scale(name, xm, od, o),
                    )
        self.add(fn, "linear/i3/j0/value", 3, [1.0, 2.0, 3.0], error="InvalidInput:i")
        self.add(fn, "linear/i0/j5/value", 3, [1.0, 2.0, 3.0], error="InvalidInput:j")
        self.add(fn, "linear/i0/j0/value", 3, [1.0, INF, 3.0], error="InvalidInput:x")
        self.add(fn, "log_ratio/i0/j0/value", 3, [-1.0, 2.0, 1.0], error="NoValue")

    def second_order(self) -> None:
        """Rows of second_order_standard_uncertainty."""
        fn = "second_order_standard_uncertainty"
        for case, (x0, u0) in SECOND_ORDER_CASES.items():
            name = case.split("#")[0]
            x, u = self.typ.rs(list(x0)), self.typ.rs(list(u0))
            xm, um = [mpf(v) for v in x], [mpf(v) for v in u]
            n = len(x)
            var = fm.second_order_variance(name, xm, um, fm.sym_derivative)
            if var < 0:
                self.add(fn, name, n, x + u, error="NoValue")
                continue
            o = mpmath.sqrt(var)
            s = mpmath.sqrt(fm.second_order_variance(name, xm, um, fm.num_derivative))

            def f(*a: Num, name: str = name, n: int = n) -> Num:
                return mpmath.sqrt(fm.second_order_variance(name, a[:n], a[n:], fm.sym_derivative))

            scale = self.cond(f, xm + um, o)
            self.add(
                fn, name, n, x + u, o=o, s=s, scale=scale, k=K_DERIV, x=exact_moment_sd(name, x, u)
            )
        self.add(fn, "linear", 3, [1.0, 2.0, 3.0, 0.1, -0.1, 0.1], error="InvalidInput:u")
        self.add(fn, "linear", 3, [1.0, 2.0, 3.0, 0.1, 0.1], error="InvalidInput:u")
        self.add(fn, "linear", 3, [1.0, NAN, 3.0, 0.1, 0.1, 0.1], error="InvalidInput:x")

    def budget(self) -> None:
        """Rows of uncertainty_budget (five fields for each case)."""
        fn = "uncertainty_budget"
        for case, (name, x0, u0, nu0, r0, p0) in BUDGET_CASES.items():
            typ = self.typ
            x, u, nu = typ.rs(list(x0)), typ.rs(list(u0)), typ.rs(list(nu0))
            r = typ.rs(list(r0)) if r0 else []
            p = typ.r(p0)
            n = len(x)
            kind = "corr" if r else "indep"
            args = x + u + nu + r + [p]
            vals = budget_chain(
                name,
                ([mpf(v) for v in x], [mpf(v) for v in u], [mpf(v) for v in nu]),
                [mpf(v) for v in r],
                mpf(p),
            )
            scales = budget_scales(name, args, n, vals, corr=bool(r))
            for field, o in vals.items():
                self.add(fn, f"{name}/{kind}/{field}", n, args, o=o, scale=scales[field], k=K_ITER)
            _ = case
        lin = [1.0, 2.0, 3.0, 0.1, 0.2, 0.3]
        self.add(
            fn,
            "linear/corr/y",
            3,
            [*lin, 5.0, INF, INF, 1.0, 0.5, 0.0, 0.5, 1.0, 0.0, 0.0, 0.0, 1.0, 0.95],
            error="InvalidInput:nu",
        )
        self.add(fn, "linear/indep/y", 3, [*lin, INF, INF, INF, 1.5], error="InvalidInput:p")
        self.add(fn, "linear/indep/y", 3, [*lin, INF, 0.0, INF, 0.95], error="InvalidInput:nu")
        self.add(
            fn,
            "linear/indep/y",
            3,
            [1.0, 2.0, 3.0, 0.1, -0.2, 0.3, INF, INF, INF, 0.95],
            error="InvalidInput:u",
        )

    def sampling_rows(self) -> None:
        """Rows of uniform_open and sample."""
        typ = self.typ
        bits = [0, 1, (1 << 11) - 1, 1 << 11, 1 << 40, 1 << 63, (1 << 64) - 1]
        g = sampling.SplitMix64(99)
        bits += [g.next() for _ in range(13)]
        for b in bits:
            o = mpf(sampling.uniform_open_exact(b, typ.mantissa))
            self.add("uniform_open", f"b{b}", None, [], o=o, scale=0.0, k=0)
        kind = "f32" if typ.f32 else "f64"
        for dist, param_sets in SAMPLE_PARAMS.items():
            for pi, p0 in enumerate(param_sets):
                p = typ.rs(list(p0))
                for seed in (1, 42, 2026):
                    for index in (0, 1, 5, 17):
                        with mpmath.workdps(DPS):
                            o, mag, dec = sampling.draw(
                                dist, p, seed, index, ("mp", typ.mantissa)
                            )
                        xv, _m, fdec = sampling.draw(
                            dist, p, seed, index, (kind, typ.mantissa)
                        )
                        x64, _m2, d64 = sampling.draw(
                            dist, p, seed, index, ("f64", typ.mantissa)
                        )
                        if fdec != dec or d64 != dec:
                            self.flips += 1
                            continue
                        loc = {
                            "normal": p[0],
                            "student_t": p[0],
                            "rectangular": p[0],
                            "arcsine": 0.5 * (p[0] + p[1]),
                        }.get(dist)
                        if dist == "triangular":
                            loc = p[0] if dec and dec[-1] else p[2]
                        if loc is None:
                            raise ValueError("no location for distribution " + dist)
                        scale = float(abs(mpf(loc)) + abs(mag))
                        self.add(
                            "sample",
                            f"{dist}/p{pi}/s{seed}/i{index}",
                            None,
                            p,
                            o=o,
                            scale=scale,
                            k=K_SPECIAL,
                            x=x64,
                        )
                        _ = xv
        f = "sample"
        self.add(f, "normal/bad/s1/i0", None, [0.0, -1.0], error="InvalidInput:standard_deviation")
        self.add(f, "normal/bad/s1/i0", None, [NAN, 1.0], error="InvalidInput:mean")
        self.add(f, "rectangular/bad/s1/i0", None, [2.0, 1.0], error="InvalidInput:upper")
        self.add(f, "rectangular/bad/s1/i0", None, [INF, 1.0], error="InvalidInput:lower")
        self.add(f, "triangular/bad/s1/i0", None, [0.0, 3.0, 2.0], error="InvalidInput:mode")
        self.add(f, "arcsine/bad/s1/i0", None, [1.0, 1.0], error="InvalidInput:upper")
        self.add(
            f, "student_t/bad/s1/i0", None, [0.0, 1.0, 0.0], error="InvalidInput:degrees_of_freedom"
        )
        self.add(f, "student_t/bad/s1/i0", None, [0.0, -1.0, 3.0], error="InvalidInput:scale")

    def summary_rows(self) -> None:
        """Rows of mc_summary (six fields for each set)."""
        typ = self.typ
        fn = "mc_summary"
        rng = np.random.default_rng(7)

        def sub(a: float, b: float) -> float:
            return typ.r(typ.t(a) - typ.t(b))

        sets: list[tuple[str, list[float], list[float], float]] = []
        for m_count, p0 in ((20, 0.95), (21, 0.9), (40, 0.5), (50, 0.95), (64, 0.8)):
            v = list(rng.lognormal(0.0, 1.0, m_count))
            sets.append((f"e{m_count}", typ.rs(v), [], p0))
        sets.append(("ties", [1.0, 2.0, 2.0, 3.0, 3.0, 3.0, 4.0, 5.0, 9.0, 9.5], [], 0.6))
        for m_count, a, b, p0 in (
            (1000, 0.0, 1.0, 0.95),
            (10007, -3.0, 2.0, 0.99),
            (50000, 100.0, 0.001, 0.95),
            (2000, 1.0, 1.0, 0.5),
        ):
            sets.append((f"g{m_count}", golden(m_count, a, b, typ), [float(m_count), a, b], p0))
        for name, vals, gargs, p0 in sets:
            p = typ.r(p0)
            res = fm.summary(vals, p, sub)
            explicit = not gargs
            args = [*vals, p] if explicit else [*gargs, p]
            n = len(vals) if explicit else None
            if res is None:
                self.add(fn, f"{name}/mean", n, args, error="InvalidInput:values")
                continue
            absmean = float(mpmath.fsum(abs(mpf(v)) for v in vals) / len(vals))
            mean = res["mean"]
            for field, o in res.items():
                if field == "mean":
                    scale = absmean
                elif field == "u":
                    acc = mpmath.fsum(abs(mpf(v) * (mpf(v) - mean)) for v in vals)
                    scale = float(o + acc / ((len(vals) - 1) * o)) if o else 0.0
                else:
                    scale = 0.0
                self.add(fn, f"{name}/{field}", n, args, o=o, scale=scale, k=K_MIN)
        self.add(fn, "e3/mean", 3, [1.0, 2.0, 3.0, 0.95], error="InvalidInput:values")
        self.add(fn, "e3/mean", 3, [1.0, NAN, 3.0, 0.5], error="InvalidInput:values")
        self.add(fn, "e4/mean", 4, [1.0, 2.0, 3.0, 4.0, 1.0], error="InvalidInput:p")
        self.add(fn, "e4/mean", 4, [1.0, 2.0, 3.0, 4.0, 0.0], error="InvalidInput:p")

    def monte_carlo_rows(self) -> None:
        """Rows of monte_carlo_fixed and monte_carlo_adaptive (analytic oracle, abs bounds)."""
        typ = self.typ
        for case in MC_CASES:
            model, dists, params, seed, mode, amount, p0 = case
            p = typ.r(p0)
            prm = typ.rs(list(params))
            ana = mc_analytic(model, dists, prm, p)
            fields = ["mean", "u", "sym_low", "sym_high", "short_low", "short_high"]
            if mode == "adaptive" or dists[0] in ("rectangular", "arcsine"):
                fields = fields[:4]
            if mode == "fixed":
                fn = "monte_carlo_fixed"
                variant = f"{model}/{'.'.join(dists)}/s{seed}/m{amount}"
                for field in fields:
                    self.add(
                        fn,
                        f"{variant}/{field}",
                        len(dists),
                        [*prm, p],
                        o=ana[field],
                        unit="abs",
                        scale=float(ana["se_" + field] / math.sqrt(amount)),
                        k=K_STAT,
                    )
            else:
                fn = "monte_carlo_adaptive"
                variant = f"{model}/{'.'.join(dists)}/s{seed}/d{amount}"
                u = ana["u"]
                ell = int(mpmath.floor(mpmath.log10(u))) - amount + 1
                delta = float(mpmath.mpf(10) ** ell / 2)
                for field in fields:
                    self.add(
                        fn,
                        f"{variant}/{field}",
                        len(dists),
                        [*prm, p],
                        o=ana[field],
                        unit="abs",
                        scale=delta,
                        k=K_ADAPT,
                    )
        self.add(
            "monte_carlo_fixed",
            "first/normal/s1/m10/mean",
            1,
            [0.0, 1.0, 0.99],
            error="InvalidInput:values",
        )
        self.add(
            "monte_carlo_fixed",
            "first/normal/s1/m1000/mean",
            1,
            [0.0, -1.0, 0.95],
            error="InvalidInput:standard_deviation",
        )
        self.add(
            "monte_carlo_adaptive",
            "first/normal/s1/d0/mean",
            1,
            [0.0, 1.0, 0.95],
            error="InvalidInput:significant_digits",
        )
        self.add(
            "monte_carlo_adaptive",
            "first/normal/s1/d2/mean",
            1,
            [0.0, 1.0, 1.0],
            error="InvalidInput:p",
        )
        self.add(
            "monte_carlo_adaptive",
            "first/normal/s1/d6/mean",
            1,
            [0.0, 1.0, 0.95],
            error="NoConvergence",
        )

    def run(self) -> None:
        """Make every row of the file."""
        rng = np.random.default_rng(20261201)
        self.combine(rng)
        self.models()
        self.welch(rng)
        self.normal()
        self.student_t()
        self.coverage()
        self.dual()
        self.jet()
        self.second_order()
        self.budget()
        self.sampling_rows()
        self.summary_rows()
        self.monte_carlo_rows()
        for row in self.rows:
            f = row["function"]
            if f in self.mirror_err and row["error"] == "-":
                row["k"] = pow2_at_least(4 * self.mirror_err[f])


MODEL_POINTS: dict[str, list[tuple[float, ...]]] = {
    "linear": [(1.0, 2.0, 3.0), (-1e3, 0.5, 7.0), (1e-8, -1e-8, 2.0)],
    "product": [(2.0, 3.0, 4.0), (1e3, 1e-3, 0.7), (-5.0, 0.25, -3.0)],
    "power": [(1.5, 2.0, 0.8), (3.0, 0.01, 2.0), (-2.0, 9.0, 1.5)],
    "decay": [(100.0, 0.5, 2.0), (1.0, 10.0, 3.0), (3.0, 0.001, 1e3)],
    "trig": [(1.0, 0.5), (2.0, 3.0), (-0.7, 10.0)],
    "log_ratio": [(2.0, 1.0, 3.0), (1.001, 1.0, 10.0), (5.0, 50.0, -2.0)],
    "gauge": [
        (50.000623, 1.15e-5, -0.1, 2.15e-4, 1.15e-5),
        (100.0, 1.2e-5, 0.5, -3e-4, 1.1e-5),
        (10.0, 2e-5, 20.0, 0.0, 1e-5),
    ],
    "product2": [(0.0, 0.0), (2.0, -3.0), (1e-3, 1e5)],
    "first": [(3.5,), (-1e-7,)],
    "square": [(0.0,), (2.0,), (-1e5,)],
}

# name (#tag for a second case): (x, u)
SECOND_ORDER_CASES: dict[str, tuple[tuple[float, ...], tuple[float, ...]]] = {
    "product2": ((0.0, 0.0), (0.5, 2.0)),
    "product2#b": ((2.0, -3.0), (0.1, 0.4)),
    "square": ((0.0,), (0.3,)),
    "square#b": ((2.0,), (0.5,)),
    "linear": ((1.0, 2.0, 3.0), (0.1, 0.2, 0.3)),
    "first": ((3.5,), (0.25,)),
    "decay": ((100.0, 0.5, 2.0), (1.0, 0.05, 0.1)),
    "trig": ((1.0, 0.5), (0.1, 0.2)),
    "power": ((1.5, 2.0, 0.8), (0.01, 0.02, 0.005)),
    "product": ((2.0, 3.0, 4.0), (0.2, 0.3, 0.1)),
    "log_ratio": ((2.0, 1.0, 3.0), (0.1, 0.05, 0.2)),
    "gauge": ((50.000623, 1.15e-5, -0.1, 2.15e-4, 1.15e-5), (2.5e-5, 2e-6, 0.2, 1e-5, 1e-6)),
}

# case: (model, x, u, nu, r (row-major, empty: independent), p)
BUDGET_CASES: dict[
    str,
    tuple[str, tuple[float, ...], tuple[float, ...], tuple[float, ...], tuple[float, ...], float],
] = {
    "linear_indep": ("linear", (1.0, 2.0, 3.0), (0.1, 0.2, 0.3), (5.0, 10.0, INF), (), 0.95),
    "product_indep": ("product", (2.0, 3.0, 4.0), (0.2, 0.3, 0.1), (3.0, INF, 12.0), (), 0.99),
    "power_indep": ("power", (1.5, 2.0, 0.8), (0.01, 0.02, 0.005), (INF, INF, INF), (), 0.95),
    "gauge_indep": (
        "gauge",
        (50.000623, 1.15e-5, -0.1, 2.15e-4, 1.15e-5),
        (2.5e-5, 2e-6, 0.2, 1e-5, 1e-6),
        (18.0, 25.0, 5.0, 50.0, INF),
        (),
        0.99,
    ),
    "decay_corr": (
        "decay",
        (100.0, 0.5, 2.0),
        (1.0, 0.05, 0.1),
        (INF, INF, INF),
        (1.0, 0.5, 0.0, 0.5, 1.0, -0.25, 0.0, -0.25, 1.0),
        0.95,
    ),
    "trig_corr": (
        "trig",
        (1.0, 0.5),
        (0.1, 0.2),
        (INF, INF),
        (1.0, -0.8, -0.8, 1.0),
        0.6826894921370859,
    ),
}

SAMPLE_PARAMS: dict[str, list[tuple[float, ...]]] = {
    "normal": [(0.0, 1.0), (10.0, 0.25), (-1e3, 30.0)],
    "rectangular": [(0.0, 1.0), (-2.0, 3.0), (99.5, 100.5)],
    "triangular": [(0.0, 0.5, 1.0), (-1.0, -1.0, 3.0), (2.0, 7.0, 8.0)],
    "arcsine": [(-1.0, 1.0), (0.0, 10.0), (5.0, 5.001)],
    "student_t": [(0.0, 1.0, 3.0), (1.0, 0.5, 0.7), (-4.0, 2.0, 25.0)],
}

# (model, input distributions, parameters, seed, fixed or adaptive, trials or digits, p)
MC_CASES: list[tuple[str, tuple[str, ...], tuple[float, ...], int, str, int, float]] = [
    ("first", ("normal",), (10.0, 2.0), 11, "fixed", 20000, 0.95),
    ("first", ("rectangular",), (-1.0, 3.0), 12, "fixed", 20000, 0.95),
    ("first", ("triangular",), (0.0, 1.0, 4.0), 13, "fixed", 20000, 0.9),
    ("first", ("arcsine",), (0.0, 2.0), 14, "fixed", 20000, 0.95),
    ("first", ("student_t",), (5.0, 0.5, 10.0), 15, "fixed", 20000, 0.95),
    (
        "linear",
        ("normal", "normal", "normal"),
        (1.0, 0.1, 2.0, 0.2, 3.0, 0.3),
        16,
        "fixed",
        20000,
        0.99,
    ),
    ("first", ("normal",), (10.0, 2.0), 21, "adaptive", 2, 0.95),
    (
        "linear",
        ("normal", "normal", "normal"),
        (1.0, 0.2, 2.0, 0.3, 3.0, 0.4),
        22,
        "adaptive",
        2,
        0.95,
    ),
    ("first", ("rectangular",), (-1.0, 3.0), 23, "adaptive", 2, 0.95),
]


def complex_step(name: str, x: list[float], i: int) -> float:
    """Route X: the complex-step derivative of a model in numpy complex128 (h = 1e-200)."""
    h = 1e-200
    z = [complex(v) for v in x]
    z[i] += 1j * h
    y = fm.evaluate(name, [np.complex128(v) for v in z], np, np.complex128)
    return float(np.imag(y) / h)


def exact_moment_sd(name: str, x: list[float], u: list[float]) -> float | None:
    """Route X: the exact standard deviation for normal inputs (the second-order law is exact)."""
    if name.startswith("product2"):
        return math.sqrt(x[1] ** 2 * u[0] ** 2 + x[0] ** 2 * u[1] ** 2 + u[0] ** 2 * u[1] ** 2)
    if name.startswith("square"):
        return math.sqrt(4 * x[0] ** 2 * u[0] ** 2 + 2 * u[0] ** 4)
    if name in ("linear", "first"):
        c = [1.0, 2.0, -3.0] if name == "linear" else [1.0]
        return math.sqrt(sum((ci * ui) ** 2 for ci, ui in zip(c, u, strict=True)))
    return None


def budget_chain(
    name: str, inputs: tuple[list[Any], list[Any], list[Any]], r: list[Any], p: Num
) -> dict[str, Any]:
    """Return the five budget fields for inputs (x, u, nu) at 60 digits."""
    x, u, nu = inputs
    n = len(x)
    y = fm.model_value(name, x)
    c = [fm.sym_derivative(name, x, fm.unit_orders(n, i)) for i in range(n)]
    uc = mpmath.sqrt(fm.combined_cov(c, fm.corr_to_cov(u, r))) if r else fm.combined(c, u)
    nu_eff = fm.effective_dof(c, u, nu)
    k = fm.coverage_factor(p, nu_eff)
    return {"y": y, "uc": uc, "nu_eff": nu_eff, "k": k, "U": k * uc}


def budget_scales(
    name: str, args: list[float], n: int, vals: dict[str, Any], *, corr: bool
) -> dict[str, float]:
    """Return |o| + sum_k |a_k d o / d a_k| of each field (relative perturbation, 30 digits)."""
    am = [mpf(v) for v in args]
    out = {f: abs(v) for f, v in vals.items()}

    def split(a: list[Any]) -> dict[str, Any]:
        x, u, nu = a[:n], a[n : 2 * n], a[2 * n : 3 * n]
        r = a[3 * n : 3 * n + n * n] if corr else []
        return budget_chain(name, (x, u, nu), r, a[-1])

    h = mpmath.mpf(10) ** -25
    for k, a in enumerate(am):
        if a == 0 or mpmath.isinf(a):
            continue
        up = list(am)
        dn = list(am)
        up[k] = a * (1 + h)
        dn[k] = a * (1 - h)
        vu, vd = split(up), split(dn)
        for f in out:
            if mpmath.isinf(vals[f]):
                continue
            out[f] += abs((vu[f] - vd[f]) / (2 * h))
    return {f: 0.0 if mpmath.isinf(vals[f]) else float(v) for f, v in out.items()}


def golden(m_count: int, a: float, b: float, typ: Typ) -> list[float]:
    """Return the golden set: v_k = a + b w^3, w = frac((k + 1) g), in f64, then the type."""
    out = []
    for k in range(m_count):
        x = float(k + 1) * GOLDEN
        w = x - math.floor(x)
        out.append(typ.r(a + b * ((w * w) * w)))
    return out


def mc_analytic(model: str, dists: tuple[str, ...], p: list[float], cov: float) -> dict[str, Any]:
    """Return the analytic output distribution summary and the standard errors per trial."""
    if model == "linear":
        mu = p[0] + 2 * p[2] - 3 * p[4]
        sd = mpmath.sqrt(mpf(p[1]) ** 2 + 4 * mpf(p[3]) ** 2 + 9 * mpf(p[5]) ** 2)
        dist = ("normal", [mpf(mu), sd])
    else:
        dist = (dists[0], [mpf(v) for v in p])
    kind, q = dist
    cdf, ppf, pdf, mean, sd, kurt = distribution(kind, q)
    lo_p = (1 - mpf(cov)) / 2
    hi_p = 1 - lo_p
    sym_low, sym_high = ppf(lo_p), ppf(hi_p)
    a0 = lo_p
    if kind == "triangular":
        tiny = mpmath.mpf(10) ** -30
        a0 = mpmath.findroot(
            lambda t: pdf(ppf(t)) - pdf(ppf(t + mpf(cov))),
            (tiny, 1 - mpf(cov) - tiny),
            solver="anderson",
        )
    short_low, short_high = ppf(a0), ppf(a0 + mpf(cov))
    _ = cdf

    def se_q(t: Num, xq: Num) -> Num:
        return mpmath.sqrt(t * (1 - t)) / pdf(xq)

    return {
        "mean": mean,
        "u": sd,
        "sym_low": sym_low,
        "sym_high": sym_high,
        "short_low": short_low,
        "short_high": short_high,
        "se_mean": sd,
        "se_u": sd * mpmath.sqrt((kurt - 1) / 4),
        "se_sym_low": se_q(lo_p, sym_low),
        "se_sym_high": se_q(hi_p, sym_high),
        "se_short_low": 8 * se_q(a0, short_low),
        "se_short_high": 8 * se_q(a0 + mpf(cov), short_high),
    }


def distribution(kind: str, q: list[Any]) -> tuple[Any, Any, Any, Any, Any, Any]:
    """Return (cdf, ppf, pdf, mean, sd, kurtosis) of an input distribution."""
    if kind == "normal":
        m, s = q
        return (
            lambda x: fm.ncdf((x - m) / s),
            lambda t: m + s * fm.nquantile(t),
            lambda x: fm.npdf((x - m) / s) / s,
            m,
            s,
            mpmath.mpf(3),
        )
    if kind == "rectangular":
        a, b = q
        return (
            lambda x: (x - a) / (b - a),
            lambda t: a + (b - a) * t,
            lambda _x: 1 / (b - a),
            (a + b) / 2,
            (b - a) / mpmath.sqrt(12),
            mpmath.mpf(9) / 5,
        )
    if kind == "triangular":
        a, c, b = q

        def ppf(t: Num) -> Num:
            fc = (c - a) / (b - a)
            if t < fc:
                return a + mpmath.sqrt(t * (b - a) * (c - a))
            return b - mpmath.sqrt((1 - t) * (b - a) * (b - c))

        def pdf(x: Num) -> Num:
            if x < c:
                return 2 * (x - a) / ((b - a) * (c - a))
            return 2 * (b - x) / ((b - a) * (b - c))

        var = (a * a + b * b + c * c - a * b - a * c - b * c) / 18
        return (None, ppf, pdf, (a + b + c) / 3, mpmath.sqrt(var), mpmath.mpf(12) / 5)
    if kind == "arcsine":
        a, b = q
        return (
            None,
            lambda t: (a + b) / 2 + (b - a) / 2 * mpmath.sin(mpmath.pi * (t - mpmath.mpf(1) / 2)),
            lambda x: 1 / (mpmath.pi * mpmath.sqrt((x - a) * (b - x))),
            (a + b) / 2,
            (b - a) / (2 * mpmath.sqrt(2)),
            mpmath.mpf(3) / 2,
        )
    if kind == "student_t":
        m, s, nu = q
        return (
            None,
            lambda t: m + s * fm.tquantile(t, nu),
            lambda x: fm.tpdf((x - m) / s, nu) / s,
            m,
            s * mpmath.sqrt(nu / (nu - 2)),
            3 + 6 / (nu - 4),
        )
    raise ValueError(kind)


def header(typ: Typ, gen: Gen, count: int, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    worst = ", ".join(f"{f} {e:.1f}" for f, e in sorted(gen.mirror_err.items()))
    eps = "2^-23" if typ.f32 else "2^-52"
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
            f"{platform.python_version()}; "
            f"mpmath {mpmath.__version__}; sympy {sympy.__version__}; numpy {np.__version__}; "
            f"scipy {scipy.__version__}; date {date}"
        ),
        f"# file: {'f32' if typ.f32 else 'f64'} values of every function of the plan; {count} rows",
        (
            f"# eps = {eps}; the inputs are rounded to the type and the oracle is computed at the "
            f"rounded inputs (mpmath at {DPS} digits); an oracle value is the nearest binary64 "
            "value"
        ),
        (
            "# columns: function; variant ('-' or the text that the stub doc of the function "
            "defines); n (the length of the first slice argument, '-': none); args (the numbers "
            "in the order of the signature, comma-separated, '-': none)"
        ),
        (
            "# error: '-' (a value), NoValue, NoConvergence or InvalidInput:<name>; unit: eps "
            "(bound k * eps * scale) or abs (bound k * scale: a statistical bound of a Monte Carlo "
            "row); o: the oracle value; o_dec: 30 digits; an infinite o must be met exactly"
        ),
        (
            "# scale (unit eps): |o| + sum over the arguments a of |a * d o / d a| (the rounding "
            "of "
            "each argument; for a quantile: |o| + p / f(o) + |nu d o / d nu|); 0: the value must "
            "be "
            "exact (a sorted value, a uniform value, a SplitMix64 quarter)"
        ),
        (
            "# scale (unit abs): Monte Carlo with a fixed number of trials M: the standard error "
            "of "
            "the field (sigma, sigma sqrt((kurtosis - 1) / 4), sqrt(t (1 - t)) / f(x_t), shortest "
            "interval: 8 times that) divided by sqrt(M); adaptive: the numerical tolerance delta "
            "of "
            "the requested significant digits, from the analytic u"
        ),
        (
            f"# k: mirrored functions (combine, welch): the smallest power of two >= 4 * (largest "
            f"error of the float mirror of the stated method, tools/oracle/mirror.py), at least "
            f"{K_MIN}; not measured: {K_SPECIAL} (normal_cdf, model_value, "
            f"sensitivity_coefficients, sample), {K_DERIV} (mixed_derivatives, "
            f"second_order_standard_uncertainty), {K_ITER} (normal_quantile, student_t_*, "
            f"coverage_*, expanded_uncertainty, uncertainty_budget), {K_MIN} (mc_summary mean "
            f"and u), {K_STAT} (monte_carlo_fixed), {K_ADAPT} (monte_carlo_adaptive)"
        ),
        (
            "# x (route X): numpy float64 textbook forms (combine, welch), scipy.stats (normal, t, "
            "coverage), the numpy complex-step derivative (sensitivity_coefficients), the exact "
            "moments of normal inputs (second order: product2, square, linear, first), the float64 "
            "mirror of the sampling method (sample); '-': none, or dropped (farther than 1e-6 * "
            "scale from o); check |y - x| <= bound + |x - o|"
        ),
        (
            f"# largest relative difference of routes O and S: {mpmath.nstr(gen.s_diff, 3)} over "
            f"{gen.s_rows} rows with a route S value"
        ),
        f"# largest error of the float mirror per function (units of eps * scale): {worst}",
        (
            "# rows not written: value below the smallest normal value of the type: "
            f"{gen.dropped}; "
            f"sample rows whose float decisions differ from the exact ones: {gen.flips}; x values "
            f"dropped: {gen.x_dropped}"
        ),
    ]


def cell(v: Num) -> str:
    """Return the text of an oracle cell."""
    return repr(float(v))


def write(typ: Typ, date: str) -> tuple[str, int]:
    """Write one fixture file; return its name and row count."""
    gen = Gen(typ)
    gen.run()
    out = []
    for row in gen.rows:
        o = row["o"]
        err = row["error"] != "-"
        out.append(
            "\t".join(
                [
                    row["function"],
                    row["variant"],
                    row["n"],
                    row["args"],
                    row["error"],
                    "-" if err else row["unit"],
                    "-" if err else cell(o),
                    "-" if err else mpmath.nstr(o, 30),
                    "-" if err else repr(float(row["scale"])),
                    "-" if err else str(row["k"]),
                    "-" if row["x"] is None else repr(row["x"]),
                ]
            )
        )
    lines = [*header(typ, gen, len(out), date), "\t".join(COLUMNS), *out]
    (FIX / typ.name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(
        f"{typ.name}: {len(out)} rows; O-S {mpmath.nstr(gen.s_diff, 3)}; dropped {gen.dropped}; "
        f"flips {gen.flips}; x dropped {gen.x_dropped}"
    )
    return typ.name, len(out)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    args = p.parse_args()
    mpmath.mp.dps = DPS
    np.seterr(all="ignore")
    FIX.mkdir(parents=True, exist_ok=True)
    files = [write(Typ(np.float64), args.date), write(Typ(np.float32), args.date)]
    m = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for "
            "a source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py."
        ),
    ]
    m.extend(
        f"{hashlib.sha256((FIX / name).read_bytes()).hexdigest()}  {n}  tests/fixtures/{name}"
        for name, n in files
    )
    m.extend(f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in SOURCES)
    (FIX / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
