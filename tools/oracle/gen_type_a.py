"""Generate Type A O/X fixtures and mirror-derived bounds; no crate calls."""

import argparse
import importlib
import importlib.metadata
import math
import pathlib
import platform
from collections.abc import Iterable
from fractions import Fraction

import numpy as np

mp = importlib.import_module("mpmath")

FUNCTIONS = ("type_a_evaluation", "type_a_covariance_of_means", "type_a_correlation")


def compensated(values: Iterable[np.floating], dtype: type) -> np.floating:
    """Mirror Neumaier summation in the target type."""
    total, correction = dtype(0), dtype(0)
    for v in values:
        added = dtype(total + v)
        correction = dtype(correction + ((total - added) + v if abs(total) >= abs(v)
                                         else (v - added) + total))
        total = added
    return dtype(total + correction)


def generate(dtype: type, date: str) -> None:
    """Write generated rows for one target type, including argument-order errors."""
    rows = []
    rng = np.random.default_rng(1002026)
    for n in (2, 3, 5, 10, 100, 1000):
        for offset in (0, 1e6, 1e12, None):
            x = (np.full(n, 7, dtype=dtype) if offset is None
                 else (rng.normal(size=n) + offset).astype(dtype))
            y = (0.6 * x.astype(np.float64) + rng.normal(size=n)).astype(dtype)
            a, b = [list(map(Fraction.from_float, map(float, v))) for v in (x, y)]
            ma, mb = sum(a, Fraction(0)) / n, sum(b, Fraction(0)) / n
            va = sum(((v - ma) * (v - ma) for v in a), Fraction(0)) / (n - 1)
            vb = sum(((v - mb) * (v - mb) for v in b), Fraction(0)) / (n - 1)
            cov = sum(((v - ma) * (w - mb) for v, w in zip(a, b, strict=True)),
                      Fraction(0)) / (n * (n - 1))
            product = va * vb
            ma, va, cov, product = [mp.mpf(v.numerator) / v.denominator
                                    for v in (ma, va, cov, product)]
            o = [ma, mp.sqrt(va), mp.sqrt(va / n), n - 1,
                 cov, cov * n / mp.sqrt(product) if product else None]
            xx, yy = x.astype(np.float64), y.astype(np.float64)
            with np.errstate(invalid="ignore", divide="ignore"):
                ref = [np.mean(xx), np.std(xx, ddof=1), np.std(xx, ddof=1) / math.sqrt(n),
                       n - 1, np.cov(xx, yy, ddof=1)[0, 1] / n, np.corrcoef(xx, yy)[0, 1]]
            mx, my = [dtype(compensated(v, dtype) / dtype(n)) for v in (x, y)]
            sx, sy = [dtype(np.sqrt(dtype(compensated((dtype((v - m) * (v - m)) for v in z),
                                                    dtype) / dtype(n - 1))))
                      for z, m in ((x, mx), (y, my))]
            ux, uy = dtype(sx / np.sqrt(dtype(n))), dtype(sy / np.sqrt(dtype(n)))
            c = dtype(compensated((dtype((v - mx) * (w - my))
                                   for v, w in zip(x, y, strict=True)), dtype)
                      / dtype(dtype(n) * dtype(n - 1)))
            r = dtype(np.clip(dtype(c / dtype(ux * uy)), -1, 1)) if ux * uy else None
            mirror = [mx, sx, ux, dtype(n - 1), c, r]
            magnitude = max(1.0, float(np.max(np.abs(x))), float(np.max(np.abs(y))))
            scales = [magnitude, magnitude, magnitude / math.sqrt(n), n,
                      magnitude * max(1.0, float(o[1])) / n, magnitude / max(1.0, float(o[1]))]
            for function, indices in zip(FUNCTIONS, ((0, 1, 2, 3), (4,), (5,)), strict=True):
                error = "NoValue" if o[indices[0]] is None else "-"
                k = max([8.0] + [math.ceil(abs(float(mirror[i]) - float(target))
                         / (np.finfo(dtype).eps * scales[i])) * 2 + 4
                         for i in indices for target in (o[i], ref[i]) if error == "-"])
                rows.append((function, f"n{n}_{offset}", x, y, error,
                             [o[i] for i in indices] if error == "-" else [],
                             [scales[i] for i in indices], k,
                             [ref[i] for i in indices] if error == "-" else []))
    for function, x, y, error in (
        (FUNCTIONS[0], [], [], "InvalidInput:values"),
        (FUNCTIONS[0], [1], [], "InvalidInput:values"),
        (FUNCTIONS[0], [math.nan, 1], [], "InvalidInput:values"),
        (FUNCTIONS[0], [math.inf, 1], [], "InvalidInput:values"),
        (FUNCTIONS[1], [1], [math.nan], "InvalidInput:x"),
        (FUNCTIONS[1], [math.nan, 1], [], "InvalidInput:x"),
        (FUNCTIONS[1], [1, 2], [1], "InvalidInput:y"),
        (FUNCTIONS[2], [1, 2], [math.inf, 1], "InvalidInput:y"),
        (FUNCTIONS[2], [1, 1], [1, 2], "NoValue"),
        (FUNCTIONS[2], [1, 2], [1, 1], "NoValue"),
    ):
        rows.append((function, "error", x, y, error, [], [1], 8, []))
    path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    path.mkdir(exist_ok=True)
    suffix = "_f32" if dtype is np.float32 else ""
    try:
        sympy_version = importlib.metadata.version("sympy")
    except importlib.metadata.PackageNotFoundError:
        sympy_version = "unavailable (not used)"
    header = (f"# gen_type_a.py v1; {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; sympy {sympy_version}; numpy {np.__version__}; "
              f"scipy {importlib.metadata.version("scipy")}; 60 digits\n"
              "# O exact fractions then 60-digit roots; X NumPy float64; bound k eps scale.\n"
              "# scale: input magnitude for mean/s, magnitude/sqrt(n) for u, n for nu; "
              "magnitude*max(1,s)/n for cov; magnitude/max(1,s) for r.\n"
              "# k: twice worst mirror discrepancy against O/X in eps scale, plus 4; floor 8.\n"
              "function\tvariant\tx\ty\terror\to\tscale\tk\txref\n")
    (path / f"type_a{suffix}.tsv").write_text(
        header + "".join("\t".join(
            (",".join(str(float(a)) for a in v) or "-")
            if isinstance(v, (list, np.ndarray)) else str(v)
            for v in row) + "\n" for row in rows), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        for target_type in (np.float64, np.float32):
            generate(target_type, date)
