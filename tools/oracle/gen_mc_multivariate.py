"""Generate multivariate Monte Carlo O/X data without calling the crate."""

import argparse
import importlib.metadata
import math
import pathlib
import platform
from collections.abc import Iterable
from fractions import Fraction

import mpmath as mp
import numpy as np
from scipy.linalg import cholesky, solve_triangular


def compensated(values: Iterable[np.floating], dtype: type) -> np.floating:
    """Neumaier sum in target arithmetic, independent of the crate."""
    total, correction = dtype(0), dtype(0)
    for v in values:
        added = dtype(total + v)
        correction = dtype(
            correction + ((total - added) + v if abs(total) >= abs(v) else (v - added) + total)
        )
        total = added
    return dtype(total + correction)


def factors(y: np.ndarray, e: np.ndarray, c: np.ndarray, probabilities: np.ndarray) -> list:
    """Exact-input 60-digit Cholesky distances and input sensitivity scales."""
    a, b, matrix = mp.matrix(y.tolist()), mp.matrix(e.tolist()), mp.matrix(c.tolist())
    lower = mp.cholesky(matrix)
    distances = []
    for r in range(len(y)):
        delta = mp.matrix([a[r, j] - b[j] for j in range(len(e))])
        z = mp.lu_solve(lower, delta)
        k = mp.sqrt(mp.fdot(z, z))
        gradient = mp.lu_solve(matrix, delta)
        scale = k + sum(abs((abs(a[r, j]) + abs(b[j])) * gradient[j] / k) for j in range(len(e)))
        scale += sum(
            abs(matrix[i, j] * gradient[i] * gradient[j] / (2 * k))
            for i in range(len(e))
            for j in range(len(e))
        )
        distances.append((k, scale))
    distances.sort()
    return list(
        zip(
            *(distances[math.floor(float(p) * len(y) + 0.5) - 1] for p in probabilities),
            strict=True,
        )
    )


def mirror(
    y: np.ndarray, e: np.ndarray, c: np.ndarray, probabilities: np.ndarray, dtype: type
) -> list:
    """Target arithmetic mirror for the stated compensated method."""
    n, m = y.shape
    mean = np.array([dtype(compensated(y[:, i], dtype) / dtype(n)) for i in range(m)])
    cov = np.array(
        [
            [
                dtype(
                    compensated(
                        (dtype(dtype(r[i] - mean[i]) * dtype(r[j] - mean[j])) for r in y), dtype
                    )
                    / dtype(n - 1)
                )
                for j in range(m)
            ]
            for i in range(m)
        ]
    )
    lower = np.zeros_like(c)
    for i in range(m):
        for j in range(i + 1):
            v = dtype(
                c[i, j] - compensated((dtype(lower[i, k] * lower[j, k]) for k in range(j)), dtype)
            )
            lower[i, j] = np.sqrt(v) if i == j else dtype(v / lower[j, j])
    distances = []
    for row in y:
        z, square = np.zeros(m, dtype=dtype), dtype(0)
        for i in range(m):
            acc = compensated((dtype(lower[i, j] * z[j]) for j in range(i)), dtype)
            z[i] = dtype(dtype(dtype(row[i] - e[i]) - acc) / lower[i, i])
            square = dtype(square + dtype(z[i] * z[i]))
        distances.append(square)
    distances.sort()
    return [
        *mean,
        *cov.flat,
        *(np.sqrt(distances[math.floor(float(p) * n + 0.5) - 1]) for p in probabilities),
    ]


def version(name: str) -> str:
    """Report optional oracle package availability accurately."""
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return "unavailable"


def generate(dtype: type, date: str) -> None:
    """Write each combination as a joint summary/region replay row."""
    rows, rng = [], np.random.default_rng(1022026)
    for m in (1, 2, 3):
        for n in (2, 5, 10, 40):
            for offset in (0, 1e6):
                y = (
                    8 * rng.normal(size=(n, m)) @ (np.eye(m) + 0.3 * np.ones((m, m))) + offset
                ).astype(dtype)
                exact = [[Fraction(float(v)) for v in row] for row in y]
                means = [sum(row[i] for row in exact) / n for i in range(m)]
                cov = [
                    sum((row[i] - means[i]) * (row[j] - means[j]) for row in exact) / (n - 1)
                    for i in range(m)
                    for j in range(m)
                ]
                o = [mp.mpf(v.numerator) / v.denominator for v in [*means, *cov]]
                e = np.array(list(map(float, means)), dtype=dtype)
                # With fewer trials than dimensions + 1, use a supplied identity metric.
                c = (
                    np.eye(m, dtype=dtype)
                    if n <= m
                    else np.array(list(map(float, cov)), dtype=dtype).reshape(m, m)
                )
                p = np.array([0.5, 0.95], dtype=dtype)
                k, scales_k = factors(y.astype(float), e.astype(float), c.astype(float), p)
                xx = y.astype(float)
                delta = solve_triangular(
                    cholesky(c.astype(float), lower=True), (xx - e).T, lower=True
                )
                distances = np.sort(np.sum(delta * delta, axis=0))
                x = [
                    *np.mean(xx, axis=0),
                    *np.atleast_2d(np.cov(xx, rowvar=False, ddof=1)).flat,
                    *(math.sqrt(distances[math.floor(float(v) * n + 0.5) - 1]) for v in p),
                ]
                scales = [abs(o[i]) + sum(abs(row[i]) for row in exact) / n for i in range(m)]
                scales += [
                    abs(o[m + i * m + j])
                    + sum(
                        abs(row[i] * (row[j] - means[j])) + abs(row[j] * (row[i] - means[i]))
                        for row in exact
                    )
                    / (n - 1)
                    for i in range(m)
                    for j in range(m)
                ]
                scales += list(scales_k)
                o += list(k)
                observed = max(
                    abs(float(v) - float(w)) / (np.finfo(dtype).eps * float(s))
                    for v, s, a in zip(
                        mirror(y, e, c, p, dtype), scales, zip(o, x, strict=True), strict=True
                    )
                    for w in a
                )
                bound = 2 ** math.ceil(math.log2(max(16, 4 * observed)))
                rows.append(
                    [
                        "mc_multivariate_summary",
                        m,
                        y.flat,
                        e,
                        c.flat,
                        p,
                        m * m + n,
                        "-",
                        o,
                        scales,
                        bound,
                        x,
                    ]
                )
    for function, y, m, e, c, p, work, error in (
        ("s", [math.nan], 0, [], [], [], 0, "InvalidInput:values"),
        ("s", [1, 2], 0, [], [], [], 0, "InvalidInput:m"),
        ("s", [1, 2, 3], 2, [], [], [], 0, "InvalidInput:m"),
        ("s", [1], 1, [], [], [], 0, "InvalidInput:values"),
        ("s", [1, 2], 1, [], [], [], 0, "InvalidInput:estimate"),
        ("s", [1, 2], 1, [0], [], [], 0, "InvalidInput:covariance"),
        ("r", [1, 2], 1, [math.inf], [1], [0.5], 3, "InvalidInput:estimate"),
        ("r", [1, 2], 1, [0], [math.nan], [0.5], 3, "InvalidInput:covariance"),
        ("r", [1, 2], 1, [0], [1], [0, 1, math.nan, -1], 0, "InvalidInput:p"),
        ("r", [1, 2], 1, [0], [1], [0.5], 2, "InvalidInput:work"),
        ("r", [1, 2], 1, [0], [0], [0.5], 3, "NoValue"),
        ("r", [1, 2], 1, [0], [1], [0.01], 3, "InvalidInput:values"),
    ):
        rows.append(
            [
                "mc_multivariate_summary" if function == "s" else "mc_coverage_region_factor",
                m,
                y,
                e,
                c,
                p,
                work,
                error,
                [],
                [],
                16,
                [],
            ]
        )
    versions = ", ".join(f"{v} {version(v)}" for v in ("mpmath", "sympy", "numpy", "scipy"))
    header = (
        f"# gen_mc_multivariate.py v1; Python {platform.python_version()}; "
        f"{versions}; {date}; 60 digits\n"
        "# O: fractions and mpmath; X: NumPy mean/cov, SciPy Cholesky/triangular solve.\n"
        "# Joint summary/factor rows at both p; n <= m uses supplied identity metric.\n"
        "# Bound k eps scale; scale = |o| + sum |a do/da|; "
        "k = power of two >= max(16, 4*mirror O/X error).\n"
        "function\tm\tvalues\testimate\tcovariance\tp\twork\terror\to\tscale\tk\txref\n"
    )

    def field(v: str | int | Iterable) -> str:
        return str(v) if isinstance(v, (str, int)) else ",".join(str(float(a)) for a in v) or "-"

    suffix = "_f32" if dtype == np.float32 else ""
    path = (
        pathlib.Path(__file__).resolve().parents[2]
        / "tests"
        / "data"
        / f"mc_multivariate{suffix}.tsv"
    )
    path.write_text(
        header + "".join("\t".join(map(field, row)) + "\n" for row in rows), encoding="utf-8"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for target in (np.float64, np.float32):
            generate(target, parser.parse_args().date)
