"""Generate O/X chi-square coverage region values without calling the library under test."""
import argparse
import datetime as dt
import math
import pathlib
import platform

import mpmath  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]
import scipy.stats  # pyright: ignore[reportMissingImports]

ROOT = pathlib.Path(__file__).resolve().parents[2]
MS = (1, 2, 3, 4, 5, 10, 20, 50, 100)
PS = ("0.5", "0.6827", "0.9", "0.95", "0.99", "0.999")
BAD = (("factor", "0", 2, "p"), ("factor", "1", 2, "p"), ("factor", "nan", 2, "p"),
       ("factor", "inf", 2, "p"), ("factor", "0.95", 0, "m"), ("factor", "0.95", 101, "m"),
       ("probability", "-1", 2, "k"), ("probability", "nan", 2, "k"),
       ("probability", "1", 0, "m"), ("probability", "1", 101, "m"))


def oracle_probability(k: mpmath.mpf, m: int) -> mpmath.mpf:
    """Route O: regularized lower incomplete gamma at m/2 and k^2/2."""
    return mpmath.gammainc(mpmath.mpf(m) / 2, 0, k * k / 2, regularized=True)


def mirror_tail(h: float, m: int, dtype: type) -> float:
    """Float mirror of the series for Q in the target dtype; its error sets the bound."""
    t = dtype
    ln_h = np.log(t(h))
    total = t(0)
    if m % 2 == 0:
        for j in range(m // 2 - 1, -1, -1):
            total = t(total + np.exp(t(-t(h) + t(j) * ln_h - t(math.lgamma(j + 1)))))
    else:
        for j in range((m - 1) // 2, 0, -1):
            jf = t(j) - t(0.5)
            total = t(total + np.exp(t(-t(h) + jf * ln_h - t(math.lgamma(j + 0.5)))))
        total = t(total + t(math.erfc(math.sqrt(h))))
    return float(total)


def rows(dtype: type, date: str) -> list[str]:
    """Build rows; bound factor is the least power of 2 >= 8 err / (eps scale)."""
    eps = float(np.finfo(dtype).eps)
    head = (f"# gen_coverage_region.py v1; Python {platform.python_version()}; "
            f"mpmath {mpmath.__version__}; scipy {scipy.__version__}; numpy {np.__version__}; "
            f"date {date}; precision 60 digits")
    out = [head, ("# columns: fn, arg (p or k), m, error or -, ref, x (scipy), scale, "
                  "k (bound = k eps scale)")]
    with mpmath.workdps(60):
        for m in MS:
            half = mpmath.mpf(m) / 2
            for ps in PS:
                p = dtype(float(ps))
                pm = mpmath.mpf(float(p))
                kx = float(np.sqrt(scipy.stats.chi2.ppf(float(p), m)))
                kref = mpmath.findroot(lambda k, m=m, pm=pm: oracle_probability(k, m) - pm, kx)
                k = dtype(float(kref))
                err_q = abs(mirror_tail(float(kref) ** 2 / 2, m, dtype) - float(1 - pm))
                slope = mpmath.exp(mpmath.log(2) + (m - 1) * mpmath.log(kref) - kref**2 / 2
                                   - half * mpmath.log(2) - mpmath.loggamma(half))
                mult = 2 ** math.ceil(math.log2(max(
                    64.0, 8.0 * err_q / float(slope) / (eps * float(kref)))))
                out.append(f"coverage_region_factor\t{float(p)!r}\t{m}\t-\t{mpmath.nstr(kref, 40)}"
                           f"\t{kx!r}\t{float(kref)!r}\t{mult}")
                ref_p = oracle_probability(mpmath.mpf(float(k)), m)
                err_p = abs(mirror_tail(float(k) ** 2 / 2, m, dtype) - float(1 - ref_p))
                mult_p = 2 ** math.ceil(math.log2(max(64.0, 8.0 * err_p / eps)))
                out.append(f"coverage_region_probability\t{float(k)!r}\t{m}\t-\t"
                           f"{mpmath.nstr(ref_p, 40)}"
                           f"\t{float(scipy.stats.chi2.cdf(float(k) ** 2, m))!r}\t1\t{mult_p}")
    out += [f"coverage_region_{fn}\t{arg}\t{m}\t{name}\t0\t0\t1\t1" for fn, arg, m, name in BAD]
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        path = ROOT / "tests" / "data" / f"coverage_region{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(rows(dtype, str(args.date))) + "\n", encoding="utf-8")
