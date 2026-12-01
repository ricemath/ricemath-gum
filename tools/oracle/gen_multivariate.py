"""Generate independent multivariate O/X values; no library under test is called."""
from __future__ import annotations

import argparse
import datetime as dt
import importlib.metadata
import math
import pathlib
from decimal import Decimal, localcontext
from fractions import Fraction

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]


def exact(c: np.ndarray, v: np.ndarray) -> tuple[list[list[Fraction]], list[list[Fraction]]]:
    """Evaluate the definition and absolute term sums with exact input fractions."""
    cf = [[Fraction(float(x)) for x in row] for row in c]
    vf = [[Fraction(float(x)) for x in row] for row in v]
    terms = [[[cf[i][p] * vf[p][q] * cf[j][q]
               for p in range(c.shape[1]) for q in range(c.shape[1])]
              for j in range(c.shape[0])] for i in range(c.shape[0])]
    return ([[sum(t) for t in row] for row in terms],
            [[sum(map(abs, t)) for t in row] for row in terms])


def decimal(x: Fraction) -> Decimal:
    """Convert an exact fraction at the caller's decimal precision."""
    return Decimal(x.numerator) / Decimal(x.denominator)


def mirror_entry(c: np.ndarray, v: np.ndarray, i: int, j: int) -> float:
    """Mirror scaled sums in the target dtype to set the bound before Rust replay."""
    t = c.dtype.type
    mi, mj, mv = max(abs(c[i])), max(abs(c[j])), np.max(abs(v))
    a, b, e = c[i]/mi, c[j]/mj, v/mv
    total = t(0)
    for p in range(c.shape[1]):
        if i == j:
            for q in range(p, c.shape[1]):
                term = t(t(a[p]*b[q])*e[p, q])
                total = t(total + (t(2)*term if q > p else term))
        else:
            inner = t(0)
            for q in range(c.shape[1]):
                inner = t(inner + t(e[p, q]*b[q]))
            total = t(total + t(a[p]*inner))
    mantissa, exponent = 1.0, 0
    for factor in [total, mi, mj, mv]:
        fraction, power = math.frexp(float(factor))
        mantissa *= fraction
        exponent += power
    return float(t(math.ldexp(mantissa, exponent)))


def rows(dtype: type, date: str) -> list[str]:
    """Build both functions' rows from exact fractions and independent NumPy products."""
    try:
        mp_version = importlib.metadata.version("mpmath")
    except importlib.metadata.PackageNotFoundError:
        mp_version = "unavailable (Fraction/Decimal used)"
    result = [(f"# gen_multivariate.py v1; Python {__import__('platform').python_version()}; "
              f"mpmath {mp_version}; numpy {np.__version__}; date {date}; Decimal precision 80"),
              ("# scale=sum |terms| (correlation: divided by standard uncertainties); "
              "k=least power of 2 >= max(16, 4*mirror error/(eps*scale))"),
              "# function n args(entry,m,c,v; correlation:entry,m,u_y) error o scale k x"]
    eps = float(np.finfo(dtype).eps)
    for m, n in [(1, 3), (2, 2), (3, 4)]:
        for kind in range(3):
            c = np.array([[(-1 if kind == 1 and (i+j) % 2 else 1) * (i+j+1)
                           for j in range(n)] for i in range(m)], dtype=dtype)
            if kind == 2:
                c *= dtype(math.sqrt(float(np.finfo(dtype).max)) / (16*n))
            v = np.full((n, n), dtype(0.25), dtype=dtype)
            np.fill_diagonal(v, dtype(1))
            o, scales = exact(c, v)
            x = c.astype(np.float64) @ v.astype(np.float64) @ c.astype(np.float64).T
            i, j = 0, m-1
            for fn in ["output_covariance", "output_correlation"]:
                with localcontext() as context:
                    context.prec = 80
                    ref, scale = decimal(o[i][j]), decimal(scales[i][j])
                    values = list(c.flat) + list(v.flat)
                    cross = float(x[i, j])
                    mirror = mirror_entry(c, v, i, j)
                    if fn == "output_correlation":
                        values = [dtype(float(decimal(t))) for row in o for t in row]
                        uf = [Fraction(float(t)) for t in values]
                        divisor = (decimal(uf[i*m+i]) * decimal(uf[j*m+j])).sqrt()
                        ref = decimal(uf[i*m+j])/divisor
                        scale = abs(ref)
                        si, sj = np.sqrt(values[i*m+i]), np.sqrt(values[j*m+j])
                        cross = float(values[i*m+j]) / math.sqrt(float(values[i*m+i]))
                        cross /= math.sqrt(float(values[j*m+j]))
                        mirror = 1.0 if i == j else float(dtype(
                            dtype(values[i*m+j]/max(si, sj))/min(si, sj)))
                    bound = max(16.0, 4*abs(mirror-float(ref))/(eps*float(scale)))
                    k = 2 ** math.ceil(math.log2(bound))
                    args = ",".join(map(str, [i*m+j, m, *map(float, values)]))
                    result.append(f"{fn}\t{c.size}\t{args}\t-\t{ref}\t{scale}\t{k}\t{cross!r}")
    for fn, n, args, error in [
        ("output_covariance", 1, "0,0,1,1", "m"),
        ("output_covariance", 0, "0,1,1", "c"),
        ("output_covariance", 1, "0,2,1,1", "c"),
        ("output_covariance", 1, "0,1,nan,1", "c"),
        ("output_covariance", 1, "0,1,1", "v"),
        ("output_covariance", 1, "0,1,1,-1", "v"),
        ("output_covariance", 2, "0,1,1,1,1,0,1,1", "v"),
        ("output_correlation", 1, "0,1,0", "NoValue"),
    ]:
        result.append(f"{fn}\t{n}\t{args}\t{error}\t0\t1\t16\t0")
    return result


def main() -> None:
    """Write only the two task-owned data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        path = ROOT / "tests" / "data" / f"multivariate{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(rows(dtype, str(args.date))) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
