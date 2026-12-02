"""Generate independent trapezoidal and arcsine coverage references (O/X)."""
import argparse
import datetime as dt
import pathlib
import platform

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]
import scipy.stats  # pyright: ignore[reportMissingImports]

ROOT = pathlib.Path(__file__).resolve().parents[2]
PS = (0.5, 0.6827, 0.9, 0.95, 0.99, 0.999999)
BS = (0, 0.1, 0.5, 0.9, 1)
BAD = (("factor", "0", "nan", "p"), ("factor", "1", "0", "p"),
       ("factor", "nan", "0", "p"), ("factor", "inf", "0", "p"),
       ("factor", "0.5", "-0.1", "beta"), ("factor", "0.5", "1.1", "beta"),
       ("factor", "0.5", "nan", "beta"), ("probability", "-1", "nan", "k"),
       ("probability", "nan", "0", "k"), ("probability", "1", "inf", "beta"),
       ("arcsine", "0", "0", "p"), ("arcsine", "1", "0", "p"),
       ("arcsine", "nan", "0", "p"), ("arcsine", "-inf", "0", "p"))


def trapezoid(a: mp.mpf, b: mp.mpf, *, quantile: bool) -> mp.mpf:
    """Integrate the symmetric density or invert its central probability."""
    u = mp.sqrt((1+b*b)/6)
    if quantile:
        x = a * (1 + b) / 2
        return (x if x <= b else 1 - mp.sqrt((1 - a) * (1 - b * b))) / u
    x = a * u
    if x >= 1:
        return mp.mpf(1)
    return 2*x/(1+b) if x <= b else 1 - (1-x)**2/(1-b*b)


def row(fn: str, a: float, b: float) -> str:
    """Evaluate O and X at identical representable inputs; G9 scale includes beta."""
    am, bm = mp.mpf(a), mp.mpf(b)
    u = mp.sqrt((1+bm*bm)/6)
    dist = scipy.stats.trapezoid((1-b)/2, (1+b)/2, loc=-1, scale=2)
    if fn == "arcsine":
        ref = mp.sqrt(2)*mp.sin(mp.pi*am/2)
        scale = abs(ref) + abs(am*mp.pi/mp.sqrt(2)*mp.cos(mp.pi*am/2))
        x = scipy.stats.arcsine.ppf((1+a)/2, loc=-1, scale=2) * np.sqrt(2)
    else:
        ref = trapezoid(am, bm, quantile=fn == "factor")
        scale = abs(ref) + abs(am*mp.diff(lambda v: trapezoid(v, bm, quantile=fn == "factor"), am))
        scale += abs(bm*mp.diff(lambda v: trapezoid(am, v, quantile=fn == "factor"), bm))
        x = dist.ppf((1+a)/2)/float(u) if fn == "factor" else 2*dist.cdf(a*float(u))-1
    # Fixed 32-epsilon bound, chosen before the implementation; no code under test is called.
    assert abs(float(ref)-x) <= 32*np.finfo(float).eps*float(scale), (fn, a, b)
    name = {"factor": "coverage_factor_trapezoidal",
            "probability": "coverage_probability_trapezoidal", "arcsine": "coverage_factor_arcsine"}
    return (f"{name[fn]}\t{a!r}\t{b!r}\t-\t{mp.nstr(ref, 40)}\t{float(x)!r}\t"
            f"{mp.nstr(scale, 25)}\t32")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        out = [(f"# gen_coverage_shapes.py v1; Python {platform.python_version()}; "
                f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
                f"sympy unused; {args.date}; precision 60 digits"),
               "# fn, arg, beta, error, O, X, scale (G9 derivatives), k; bound = k eps scale"]
        with mp.workdps(60):
            for beta in BS:
                b = float(dtype(beta))
                for p in PS:
                    a = float(dtype(p))
                    out.append(row("factor", a, b))
                    k = float(dtype(float(trapezoid(mp.mpf(a), mp.mpf(b), quantile=True))))
                    out.append(row("probability", k, b))
                out.extend(row("probability", k, b) for k in (0.0, 10.0))
            out.extend(row("arcsine", float(dtype(p)), 0.0) for p in PS)
        names = {"factor": "coverage_factor_trapezoidal",
                 "probability": "coverage_probability_trapezoidal",
                 "arcsine": "coverage_factor_arcsine"}
        out.extend(f"{names[f]}\t{a}\t{b}\t{err}\t0\t0\t1\t32" for f, a, b, err in BAD)
        path = ROOT / "tests" / "data" / f"coverage_shapes{suffix}.tsv"
        path.write_text("\n".join(out) + "\n", encoding="utf-8")
