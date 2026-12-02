"""Generate O/X values for the chi-square coverage region factor; no library under test is called."""
import argparse
import datetime as dt
import math
import pathlib
import platform

import mpmath
import numpy as np
import scipy
import scipy.stats

ROOT = pathlib.Path(__file__).resolve().parents[2]
MS = (1, 2, 3, 4, 5, 10, 20, 50, 100)
PS = ("0.5", "0.6827", "0.9", "0.95", "0.99", "0.999")


def oracle_probability(k: mpmath.mpf, m: int) -> mpmath.mpf:
    """Route O: regularized lower incomplete gamma at m/2 and k^2/2."""
    return mpmath.gammainc(mpmath.mpf(m) / 2, 0, k * k / 2, regularized=True)


def oracle_factor(p: mpmath.mpf, m: int) -> mpmath.mpf:
    """Route O: root of the lower tail minus p, started from the scipy value."""
    start = float(scipy.stats.chi2.ppf(float(p), m)) ** 0.5
    return mpmath.findroot(lambda k: oracle_probability(k, m) - p, start)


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
        total = t(total + t(math.erfc(math.sqrt(float(h)))))
    return float(total)


def multiplier(err: float, eps: float, scale: float) -> int:
    """Least power of 2 at or above max(64, 8 err / (eps scale))."""
    bound = max(64.0, 8.0 * err / (eps * scale))
    return 2 ** math.ceil(math.log2(bound))


def rows(dtype: type, date: str) -> list[str]:
    """Build the rows of one precision."""
    mpmath.mp.dps = 60
    eps = float(np.finfo(dtype).eps)
    out = [f"# gen_coverage_region.py v1; Python {platform.python_version()}; "
           f"mpmath {mpmath.__version__}; scipy {scipy.__version__}; numpy {np.__version__}; "
           f"date {date}; precision 60 digits",
           "# columns: fn, arg (p or k), m, error or -, ref, x (scipy), scale, k (bound = k eps scale)"]
    for m in MS:
        for ps in PS:
            p = dtype(float(ps))
            pm = mpmath.mpf(float(p))
            kref = oracle_factor(pm, m)
            k = dtype(float(kref))
            kx = float(np.sqrt(scipy.stats.chi2.ppf(float(p), m)))
            # error of Q at the true k, converted to k by the slope dQ/dk
            q_ref = 1 - pm
            err_q = abs(mirror_tail(float(kref) ** 2 / 2, m, dtype) - float(q_ref))
            slope = 2 * float(kref) ** (m - 1) * math.exp(-float(kref) ** 2 / 2) / (
                2 ** (m / 2) * math.gamma(m / 2)) if m < 100 else float(
                    mpmath.exp(mpmath.log(2) + (m - 1) * mpmath.log(kref) - kref ** 2 / 2
                               - (mpmath.mpf(m) / 2) * mpmath.log(2) - mpmath.loggamma(mpmath.mpf(m) / 2)))
            mult_f = multiplier(err_q / slope, eps, float(kref))
            out.append(f"coverage_region_factor\t{float(p)!r}\t{m}\t-\t{mpmath.nstr(kref, 40)}"
                       f"\t{kx!r}\t{float(kref)!r}\t{mult_f}")
            ref_p = oracle_probability(mpmath.mpf(float(k)), m)
            err_p = abs(mirror_tail(float(k) ** 2 / 2, m, dtype) - float(1 - ref_p))
            px = float(scipy.stats.chi2.cdf(float(k) ** 2, m))
            out.append(f"coverage_region_probability\t{float(k)!r}\t{m}\t-\t{mpmath.nstr(ref_p, 40)}"
                       f"\t{px!r}\t1\t{multiplier(err_p, eps, 1.0)}")
    for fn, arg, m, name in (
        ("coverage_region_factor", "0", 2, "p"),
        ("coverage_region_factor", "1", 2, "p"),
        ("coverage_region_factor", "nan", 2, "p"),
        ("coverage_region_factor", "inf", 2, "p"),
        ("coverage_region_factor", "0.95", 0, "m"),
        ("coverage_region_factor", "0.95", 101, "m"),
        ("coverage_region_probability", "-1", 2, "k"),
        ("coverage_region_probability", "nan", 2, "k"),
        ("coverage_region_probability", "1", 0, "m"),
        ("coverage_region_probability", "1", 101, "m"),
    ):
        out.append(f"{fn}\t{arg}\t{m}\t{name}\t0\t0\t1\t1")
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        path = ROOT / "tests" / "data" / f"coverage_region{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(rows(dtype, str(args.date))) + "\n", encoding="utf-8")
