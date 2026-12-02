"""Generate independent multivariate O/X values; G9 unmeasured coverage bound 256."""
import argparse
import importlib
import importlib.metadata
import math
import pathlib
import platform
from fractions import Fraction
from itertools import product

import numpy as np

mp = importlib.import_module("mpmath")
linalg = importlib.import_module("scipy.linalg")


def factors(y: np.ndarray, e: np.ndarray, c: np.ndarray, p: np.ndarray) -> tuple[list, list]:
    """60-digit distances and analytic input sensitivities at the selected trials."""
    matrix, center = mp.matrix(c.tolist()), mp.matrix(e.tolist())
    lower, distances = mp.cholesky(matrix), []
    for row in y:
        delta = mp.matrix(row.tolist()) - center
        z, g = mp.lu_solve(lower, delta), mp.lu_solve(matrix, delta)
        k = mp.sqrt(mp.fdot(z, z))
        scale = k + sum((abs(float(v)) + abs(center[i])) * abs(g[i]) / k
                        for i, v in enumerate(row))
        scale += sum(abs(matrix[i, j] * g[i] * g[j]) / (2 * k)
                     for i, j in product(range(len(e)), repeat=2))
        distances.append((k, scale))
    distances.sort()
    selected = [distances[math.floor(float(v) * len(y) + 0.5) - 1] for v in p]
    return [k for k, _ in selected], [scale for _, scale in selected]
def version(name: str) -> str:
    """Report optional package availability."""
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return "unavailable"
def generate(dtype: type, date: str) -> None:
    """Generate all requested dimensions, trial counts, offsets and named errors."""
    rows, rng = [], np.random.default_rng(1022026)
    for m, n, offset in product((1, 2, 3), (2, 5, 10, 40), (0, 1e6)):
        y = (8 * rng.normal(size=(n, m)) @ (np.eye(m) + 0.3) + offset).astype(dtype)
        a = [[Fraction(float(v)) for v in row] for row in y]
        mean = [sum((row[i] for row in a), Fraction(0)) / n for i in range(m)]
        cov = [sum(((row[i] - mean[i]) * (row[j] - mean[j]) for row in a), Fraction(0)) / (n - 1)
               for i, j in product(range(m), repeat=2)]
        o = [mp.mpf(v.numerator) / v.denominator for v in (*mean, *cov)]
        e = np.array(list(map(float, mean)), dtype=dtype)
        c = np.array(list(map(float, cov)), dtype=dtype).reshape(m, m)
        if n <= m:
            c = np.eye(m, dtype=dtype)  # Explicit nonsingular metric for undersampled trials.
        p, xx = np.array([0.5, 0.95], dtype=dtype), y.astype(float)
        k, scales_k = factors(xx, e.astype(float), c.astype(float), p)
        z = linalg.solve_triangular(linalg.cholesky(c.astype(float), lower=True),
                                   (xx - e).T, lower=True)
        d = np.sort(np.sum(z * z, axis=0))
        x = [*xx.mean(axis=0), *np.atleast_2d(np.cov(xx, rowvar=False, ddof=1)).flat,
             *(math.sqrt(d[math.floor(float(v) * n + 0.5) - 1]) for v in p)]
        scales = [abs(o[i]) + sum(abs(row[i]) for row in a) / n for i in range(m)]
        scales += [abs(o[m + i * m + j]) + sum(abs(row[i] * (row[j] - mean[j]))
                   + abs(row[j] * (row[i] - mean[i])) for row in a) / (n - 1)
                   for i, j in product(range(m), repeat=2)]
        rows.append(["mc_multivariate_summary", m, y.flat, e, c.flat, p, m * m + n,
                     "-", [*o, *k], [*scales, *scales_k], 256, x])
    for fn, y, m, e, c, p, work, error in (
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
        function = "mc_multivariate_summary" if fn == "s" else "mc_coverage_region_factor"
        for probability in p or [None]:
            probabilities = [] if probability is None else [probability]
            rows.append([function, m, y, e, c, probabilities, work, error, [], [], 256, []])
    versions = ", ".join(f"{v} {version(v)}" for v in ("mpmath", "sympy", "numpy", "scipy"))
    header = (f"# gen_mc_multivariate.py v1; Python {platform.python_version()}; "
              f"{versions}; {date}; 60 digits\n"
              "# O: fractions/mpmath; X: NumPy/SciPy; | groups cases; n <= m identity metric.\n"
              "# Bound k eps scale; scale = |o| + sum |a do/da|; G9 unmeasured coverage k=256.\n"
              "function\tm\tvalues\testimate\tcovariance\tp\twork\terror\to\tscale\tk\txref\n")
    def field(v: str | int | np.flatiter | list | np.ndarray) -> str:
        return str(v) if isinstance(v, (str, int)) else ",".join(str(float(a)) for a in v) or "-"
    path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    suffix = "_f32" if dtype == np.float32 else ""
    (path / f"mc_multivariate{suffix}.tsv").write_text(
        header + "".join(batch[0][0] + "\t" + "\t".join(
            "|".join(field(row[i]) for row in batch) for i in range(1, 12)) + "\n"
            for batch in (rows[:24],
                          [r for r in rows[24:] if r[0] == "mc_multivariate_summary"],
                          [r for r in rows[24:] if r[0] == "mc_coverage_region_factor"])),
        encoding="utf-8")
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for target in (np.float64, np.float32):
            generate(target, parser.parse_args().date)
