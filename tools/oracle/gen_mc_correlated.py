"""Generator of tests/data/mc_correlated.tsv and mc_correlated_f32.tsv.

Run from the repository root:
    nice -n 10 python3 -I tools/oracle/gen_mc_correlated.py --date YYYY-MM-DD

Route O: analytic output of the linear model y = a . x with normal inputs: y is normal with
mean a . m and u^2 = a^T V a, exact fractions at the (rounded) inputs. Route X: a numpy run of
the method (Cholesky factor, standard normal draws) that must meet the bound of each row.
The files are written only when route X agrees with route O on every row.
"""

from __future__ import annotations

import argparse
import importlib.metadata
import pathlib
import statistics
from fractions import Fraction

import numpy as np

VERSION = "1.0"
TRIALS = 200_000
P = 0.95
K = 6
# (mean, standard deviations, correlation, coefficients a, seed)
CASES = [
    ([1.0, 2.0], [1.0, 2.0], 0.5, [1.0, 1.0], 7),
    ([0.5, -1.0], [1.0, 1.0], -0.9, [1.0, 2.0], 8),
    ([1.0, 2.0, 3.0], [1.0, 2.0, 3.0], 1.0, [1.0, -1.0, 1.0], 9),
]
OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data"


def version(name: str) -> str:
    """Return the installed version of a package, or 'absent'."""
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return "absent"


def num(v: float) -> str:
    """Return the text of a float that reads back exactly."""
    return repr(float(v))


def matrix(sd: list[float], r: float, dtype: type) -> list[list[float]]:
    """Return the covariance matrix rounded to the type, symmetric bit for bit."""
    n = len(sd)
    v = [[0.0] * n for _ in range(n)]
    for i in range(n):
        for j in range(i, n):
            c = sd[i] * sd[j] * (1.0 if i == j else r)
            v[i][j] = v[j][i] = float(dtype(c))
    return v


def oracle(mean: list[float], v: list[list[float]], a: list[float]) -> dict[str, float]:
    """Return the analytic mean, u and symmetric interval ends of y = a . x."""
    n = len(mean)
    m = sum(Fraction(a[i]) * Fraction(mean[i]) for i in range(n))
    u2 = sum(
        Fraction(a[i]) * Fraction(v[i][j]) * Fraction(a[j])
        for i in range(n)
        for j in range(n)
    )
    u = float(u2) ** 0.5
    z = statistics.NormalDist().inv_cdf((1 + P) / 2)
    return {"mean": float(m), "u": u, "low": float(m) - z * u, "high": float(m) + z * u}


def scales(o: dict[str, float]) -> dict[str, float]:
    """Return the standard error of each field for TRIALS trials."""
    nd = statistics.NormalDist()
    root = TRIALS**0.5
    t = (1 - P) / 2
    q = (t * (1 - t)) ** 0.5 / nd.pdf(nd.inv_cdf(t)) * o["u"] / root
    return {"mean": o["u"] / root, "u": o["u"] * 0.5**0.5 / root, "low": q, "high": q}


def numpy_run(
    mean: list[float], v: list[list[float]], a: list[float], seed: int
) -> dict[str, float]:
    """Route X: numpy run of the method (the Cholesky factor of a semidefinite matrix by eigh)."""
    w, q = np.linalg.eigh(np.array(v))
    factor = q * np.sqrt(np.clip(w, 0.0, None))
    z = np.random.default_rng(seed).standard_normal((TRIALS, len(mean)))
    y = (np.array(mean) + z @ factor.T) @ np.array(a)
    lo, hi = np.quantile(y, [(1 - P) / 2, (1 + P) / 2])
    return {
        "mean": float(y.mean()),
        "u": float(y.std(ddof=1)),
        "low": float(lo),
        "high": float(hi),
    }


def join(values: list[float]) -> str:
    """Return a comma-separated list of numbers."""
    return ",".join(num(x) for x in values)


def rows(dtype: type) -> list[str]:
    """Return the data rows of one type; stop when route X misses the bound."""
    out = []
    for mean, sd, r, a, seed in CASES:
        m = [float(dtype(x)) for x in mean]
        v = matrix(sd, r, dtype)
        coef = [float(dtype(x)) for x in a]
        o = oracle(m, v, coef)
        s = scales(o)
        x = numpy_run(m, v, coef, seed)
        args = join(m + [c for row in v for c in row] + coef + [P])
        for field in ("mean", "u", "low", "high"):
            if abs(x[field] - o[field]) > K * s[field]:
                message = f"route X misses the bound: n={len(m)} r={r} {field}"
                raise SystemExit(message)
            out.append(
                f"monte_carlo_fixed_correlated\t{len(m)}\t{args}\t-\t{num(o[field])}\t"
                f"{num(s[field])}\t{K}\ts{seed}/{field}"
            )
    one = [1.0, 1.0]
    errors = [
        ("mean", 0, num(P), "InvalidInput:mean"),
        (
            "v",
            2,
            join([0.0, 0.0, 1.0, 0.5, 0.25, 1.0, one[0], one[1], P]),
            "InvalidInput:v",
        ),
        (
            "v",
            2,
            join([0.0, 0.0, -1.0, 0.0, 0.0, 1.0, one[0], one[1], P]),
            "InvalidInput:v",
        ),
        (
            "p",
            2,
            join([0.0, 0.0, 1.0, 0.0, 0.0, 1.0, one[0], one[1], 1.0]),
            "InvalidInput:p",
        ),
        (
            "work",
            2,
            join([0.0, 0.0, 1.0, 0.0, 0.0, 1.0, one[0], one[1], P]),
            "InvalidInput:work",
        ),
        ("psd", 2, join([0.0, 0.0, 1.0, 2.0, 2.0, 1.0, one[0], one[1], P]), "NoValue"),
    ]
    for label, n, args, error in errors:
        out.append(
            f"monte_carlo_fixed_correlated\t{n}\t{args}\t{error}\t-\t-\t{K}\ts1/{label}"
        )
    return out


def main() -> None:
    """Write both data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    OUT.mkdir(exist_ok=True)
    for name, dtype, eps in (
        ("mc_correlated", np.float64, "2^-52"),
        ("mc_correlated_f32", np.float32, "2^-23"),
    ):
        head = [
            (
                f"# generator: tools/oracle/gen_mc_correlated.py {VERSION};"
                f" mpmath {version('mpmath')}"
                f" (not used: exact fractions); numpy {np.__version__}; date {date}; eps {eps}"
            ),
            "# file: Monte Carlo, correlated normal inputs, model y = a . x; O analytic, X numpy",
            (
                "# bound: |y - o| <= k scale (unit abs); scale = standard error of the field"
                f" for M = {TRIALS} trials (u/sqrt(M); u sqrt(1/2)/sqrt(M);"
                " sqrt(t(1-t))/f(x_t) u/sqrt(M)); k = 6"
            ),
            (
                "# args: mean (n), v (n*n, row by row), a (n), p; x: s<seed>/<field>;"
                " fields mean u low high (symmetric interval)"
            ),
            "function\tn\targs\terror\to\tscale\tk\tx",
        ]
        (OUT / f"{name}.tsv").write_text(
            "\n".join(head + rows(dtype)) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    main()
