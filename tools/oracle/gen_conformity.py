"""Generate conformity-assessment references (O: mpmath, X: scipy) and the Gauss-Legendre nodes.

python3 tools/oracle/gen_conformity.py --date YYYY-MM-DD

Writes tests/data/conformity.tsv and src/conformity_nodes.rs. Shares no code with the crate.
Row: fn, args (space separated), error name or -, O (comma separated outputs), X ('-' when
none), mode (abs or rel), tolerance f64, tolerance f32.
"""
import argparse
import datetime as dt
import pathlib
import platform

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]
import scipy.integrate  # pyright: ignore[reportMissingImports]
import scipy.stats  # pyright: ignore[reportMissingImports]

ROOT = pathlib.Path(__file__).resolve().parents[2]
INF = float("inf")
N_GL = 16


def num(v: float) -> str:
    """Text of a float that the Rust parser reads back to the same double."""
    return repr(float(v))


def ncdf(x):
    return mp.ncdf(x)


def tcdf(x, nu):
    """Student t distribution function; normal for nu = inf; lower-tail form."""
    if nu == mp.inf:
        return ncdf(x)
    if x == -mp.inf:
        return mp.mpf(0)
    if x == mp.inf:
        return mp.mpf(1)
    tail = mp.betainc(nu / 2, mp.mpf(1) / 2, 0, nu / (nu + x * x), regularized=True) / 2
    return tail if x <= 0 else 1 - tail


def conf(y, u, nu, lo, hi):
    y, u, nu, lo, hi = (mp.mpf(v) for v in (y, u, nu, lo, hi))
    return tcdf((hi - y) / u, nu) - tcdf((lo - y) / u, nu)


def nonconf(y, u, nu, lo, hi):
    y, u, nu, lo, hi = (mp.mpf(v) for v in (y, u, nu, lo, hi))
    return tcdf((lo - y) / u, nu) + tcdf(-(hi - y) / u, nu)


def accept_limits(lo, hi, u, p):
    lo, hi, u, p = (mp.mpf(v) for v in (lo, hi, u, p))
    z = mp.sqrt(2) * mp.erfinv(2 * p - 1)
    if lo == -mp.inf and hi == mp.inf:
        return -mp.inf, mp.inf
    if hi == mp.inf:
        return lo + z * u, mp.inf
    if lo == -mp.inf:
        return -mp.inf, hi - z * u
    mid = (lo + hi) / 2
    f = lambda y: conf(y, u, mp.inf, lo, hi) - p
    a_hi = mp.findroot(f, (mid, hi + 50 * u), solver="anderson", tol=mp.mpf(10) ** -50, maxsteps=500)
    return lo + hi - a_hi, a_hi


def risks(y0, u0, lo, hi, al, ah, um):
    y0, u0, lo, hi, al, ah, um = (mp.mpf(v) for v in (y0, u0, lo, hi, al, ah, um))
    g0 = lambda e: mp.npdf(e, y0, u0)
    acc = lambda e: ncdf((ah - e) / um) - ncdf((al - e) / um)
    pts = sorted({p for p in (lo, hi, al, ah, y0) if abs(p) != mp.inf})
    ends = [-mp.inf, *pts, mp.inf]

    def integral(fn, inside):
        total = mp.mpf(0)
        for a, b in zip(ends[:-1], ends[1:]):
            mid = (a + 1) if b == mp.inf else ((b - 1) if a == -mp.inf else (a + b) / 2)
            if (lo <= mid <= hi) == inside:
                total += mp.quad(lambda e: g0(e) * fn(e), [a, b] if abs(a) == mp.inf or abs(b) == mp.inf
                                 else [a, (a + b) / 2, b])
        return total
    return integral(acc, False), integral(lambda e: 1 - acc(e), True)


def fmt(vals):
    return ",".join(mp.nstr(v, 40) if abs(v) != mp.inf else ("inf" if v > 0 else "-inf") for v in vals)


def row(fn, args, err, o, x, mode, t64, t32):
    return "\t".join((fn, " ".join(num(a) for a in args), err, o, x, mode, t64, t32))


def rows():
    out = []
    # conformity_probability and nonconformance_probability
    tols = ((-2.0, 2.0), (-10.0, 10.0), (0.1, 0.2), (-INF, 2.0), (-2.0, INF), (-0.001, 0.001))
    for lo, hi in tols:
        for y, u in ((0.0, 1.0), (1.5, 0.5), (-3.0, 0.7), (2.0, 1.0), (0.15, 0.02)):
            for nu in (INF, 4.0, 2.5, 30.0):
                ref = conf(y, u, nu, lo, hi)
                xs = scipy.stats.norm if nu == INF else scipy.stats.t(nu)
                xv = xs.cdf((hi - y) / u) - xs.cdf((lo - y) / u) if nu == INF else xs.cdf((hi - y) / u) - xs.cdf((lo - y) / u)
                out.append(row("conformity_probability", (y, u, nu, lo, hi), "-", fmt([ref]), num(xv), "abs", "4e-14", "4e-6"))
    for y, u, nu in ((13.4, 1.0, INF), (-13.4, 1.0, INF), (40.0, 2.0, 5.0), (0.0, 1.0, INF), (3.0, 0.5, 8.0), (-2.0, 1.0, INF)):
        ref = nonconf(y, u, nu, -2.0, 2.0)
        xs = scipy.stats.norm if nu == INF else scipy.stats.t(nu)
        xv = xs.cdf((-2.0 - y) / u) + xs.sf((2.0 - y) / u)
        out.append(row("nonconformance_probability", (y, u, nu, -2.0, 2.0), "-", fmt([ref]), num(xv), "rel", "1e-10", "1e-3"))
    # far outside: probability about 1e-30, relative tolerance through the tail form
    for y in (13.4, -13.4, 15.0, -12.0):
        ref = conf(y, 1.0, INF, -2.0, 2.0)
        xv = scipy.stats.norm.sf((-2.0 - y) / 1.0) - scipy.stats.norm.sf((2.0 - y) / 1.0) if y < 0 else \
            scipy.stats.norm.cdf((2.0 - y) / 1.0) - scipy.stats.norm.cdf((-2.0 - y) / 1.0)
        out.append(row("conformity_probability", (y, 1.0, INF, -2.0, 2.0), "-", fmt([ref]), "-", "rel", "1e-10", "1e-3"))
    # acceptance_limits
    for lo, hi, u, p in ((-2.0, 2.0, 0.5, 0.95), (-2.0, 2.0, 0.1, 0.99), (-INF, 10.0, 1.0, 0.95), (0.0, INF, 0.3, 0.9),
                         (-1.0, 1.0, 0.2, 0.5), (-1.0, 1.0, 0.2, 0.2), (-3.0, 3.0, 0.4, 0.999), (5.0, 6.0, 0.05, 0.97),
                         (-INF, INF, 1.0, 0.95)):
        a = accept_limits(lo, hi, u, p)
        xv = "-"
        if lo == -INF and hi != INF:
            xv = num(hi - scipy.stats.norm.ppf(p) * u) + "," + "-inf"
            xv = "-inf," + num(hi - scipy.stats.norm.ppf(p) * u)
        out.append(row("acceptance_limits", (lo, hi, u, p), "-", fmt(a), xv, "abs", "1e-12", "2e-5"))
    # no y reaches the probability
    out.append(row("acceptance_limits", (-0.1, 0.1, 1.0, 0.95), "NoValue", "0", "-", "abs", "0", "0"))
    # guard bands
    for uu, m in ((0.5, 1.0), (0.5, -0.5), (1.0, 0.0), (0.25, 2.0)):
        out.append(row("guard_band_simple", (uu, m), "-", fmt([mp.mpf(uu) * m]), "-", "abs", "1e-15", "1e-6"))
    for lo, hi, w in ((-2.0, 2.0, 0.5), (-2.0, 2.0, -0.5), (0.0, 10.0, 0.0), (-INF, 3.0, 1.0), (0.0, INF, -1.0)):
        out.append(row("acceptance_limits_guarded", (lo, hi, w), "-", fmt([mp.mpf(lo) + w, mp.mpf(hi) - w]), "-", "abs", "1e-15", "1e-6"))
    out.append(row("acceptance_limits_guarded", (-1.0, 1.0, 1.5), "w", "0", "-", "abs", "0", "0"))
    # decision: y u lower upper rule param ; outputs: A or R, probability
    for y, u, lo, hi, rule, par in ((0.0, 0.5, -2.0, 2.0, 0.0, 0.0), (2.1, 0.5, -2.0, 2.0, 0.0, 0.0), (1.9, 0.5, -2.0, 2.0, 1.0, 0.5),
                                    (1.4, 0.5, -2.0, 2.0, 1.0, 0.5), (1.4, 0.5, -2.0, 2.0, 1.0, -0.5), (1.5, 0.5, -2.0, 2.0, 2.0, 0.8),
                                    (1.5, 0.5, -2.0, 2.0, 2.0, 0.9), (0.0, 1.0, -2.0, INF, 2.0, 0.95), (3.0, 1.0, -2.0, INF, 0.0, 0.0)):
        pr = conf(y, u, INF, lo, hi)
        if rule == 0.0:
            acc = lo <= y <= hi
        elif rule == 1.0:
            acc = lo + par <= y <= hi - par
        else:
            acc = pr >= par
        out.append(row("decision", (y, u, lo, hi, rule, par), "-", ("A," if acc else "R,") + mp.nstr(pr, 40), "-", "abs", "4e-14", "4e-6"))
    for lo, hi, u in ((-2.0, 2.0, 0.5), (0.0, 1.0, 0.01), (-5.0, 5.0, 1.0)):
        out.append(row("measurement_capability_index", (lo, hi, u), "-", fmt([(mp.mpf(hi) - lo) / (4 * mp.mpf(u))]), "-", "rel", "1e-14", "1e-5"))
        out.append(row("test_uncertainty_ratio", (lo, hi, u), "-", fmt([(mp.mpf(hi) - lo) / (2 * mp.mpf(u))]), "-", "rel", "1e-14", "1e-5"))
    # global risks: y0 u0 lower upper a_lower a_upper u_m
    mp.mp.dps = 30
    for args in ((0, 1, -2, 2, -2, 2, 0.5), (0, 1, -2, 2, -1.5, 1.5, 0.5), (0, 1, -2, 2, -2.5, 2.5, 0.5),
                 (0.5, 0.5, -2, 2, -1.8, 1.8, 0.2), (1.0, 2.0, -3, 3, -2, 2, 1.0), (0, 0.3, -1, 1, -0.9, 0.9, 0.05),
                 (3, 1, -2, 2, -2, 2, 0.5), (0, 1, -INF, 2, -INF, 1.5, 0.5), (0, 1, -2, INF, -1.5, INF, 0.4),
                 (0, 1, -2, 2, -1.0, 1.0, 0.1), (-1, 0.8, -2, 2, -2.2, 2.2, 0.3), (0.2, 1.5, -4, 4, -3.5, 3.5, 0.7)):
        args = tuple(float(a) for a in args)
        c, p = risks(*args)
        xc = "-"
        out.append(row("consumer_risk", args, "-", fmt([c]), xc, "abs", "1e-12", "2e-5"))
        out.append(row("producer_risk", args, "-", fmt([p]), "-", "abs", "1e-12", "2e-5"))
    mp.mp.dps = 80
    return out


BAD = (
    ("conformity_probability", (0.0, 0.0, INF, -1.0, 1.0), "u"), ("conformity_probability", (0.0, -1.0, INF, -1.0, 1.0), "u"),
    ("conformity_probability", (float("nan"), 1.0, INF, -1.0, 1.0), "y"), ("conformity_probability", (0.0, 1.0, 0.0, -1.0, 1.0), "nu"),
    ("conformity_probability", (0.0, 1.0, INF, 1.0, 1.0), "lower"), ("conformity_probability", (0.0, 1.0, INF, 2.0, 1.0), "lower"),
    ("nonconformance_probability", (0.0, 0.0, INF, -1.0, 1.0), "u"), ("nonconformance_probability", (0.0, 1.0, -1.0, -1.0, 1.0), "nu"),
    ("acceptance_limits", (-1.0, 1.0, 0.0, 0.9), "u"), ("acceptance_limits", (1.0, 1.0, 1.0, 0.9), "lower"),
    ("acceptance_limits", (-1.0, 1.0, 1.0, 1.0), "min_probability"), ("acceptance_limits", (-1.0, 1.0, 1.0, 0.0), "min_probability"),
    ("guard_band_simple", (float("nan"), 1.0), "expanded_uncertainty"), ("guard_band_simple", (1.0, INF), "multiplier"),
    ("acceptance_limits_guarded", (1.0, 1.0, 0.0), "lower"), ("acceptance_limits_guarded", (-1.0, 1.0, float("nan")), "w"),
    ("decision", (0.0, 0.0, -1.0, 1.0, 0.0, 0.0), "u"), ("decision", (0.0, 1.0, 1.0, -1.0, 0.0, 0.0), "lower"),
    ("decision", (0.0, 1.0, -1.0, 1.0, 2.0, 1.0), "p"),
    ("measurement_capability_index", (-1.0, 1.0, 0.0), "u"), ("measurement_capability_index", (1.0, -1.0, 1.0), "lower"),
    ("measurement_capability_index", (-INF, 1.0, 1.0), "lower"),
    ("test_uncertainty_ratio", (-1.0, 1.0, 0.0), "expanded_uncertainty"), ("test_uncertainty_ratio", (1.0, 1.0, 1.0), "lower"),
    ("consumer_risk", (0.0, 0.0, -1.0, 1.0, -1.0, 1.0, 0.5), "u0"), ("consumer_risk", (0.0, 1.0, 1.0, -1.0, -1.0, 1.0, 0.5), "lower"),
    ("consumer_risk", (0.0, 1.0, -1.0, 1.0, 1.0, -1.0, 0.5), "a_lower"), ("consumer_risk", (0.0, 1.0, -1.0, 1.0, -1.0, 1.0, 0.0), "u_m"),
    ("producer_risk", (0.0, -1.0, -1.0, 1.0, -1.0, 1.0, 0.5), "u0"), ("producer_risk", (float("nan"), 1.0, -1.0, 1.0, -1.0, 1.0, 0.5), "y0"),
    ("producer_risk", (0.0, 1.0, -1.0, 1.0, -1.0, 1.0, -0.5), "u_m"),
)


def sep(v: float) -> str:
    """Rust literal with underscores in groups of three after the point."""
    whole, frac = repr(float(v)).split(".")
    return whole + "." + "_".join(frac[i:i + 3] for i in range(0, len(frac), 3))


def nodes() -> str:
    """Gauss-Legendre nodes and weights (positive half) by Newton refinement at 50 digits."""
    xs0 = np.polynomial.legendre.leggauss(N_GL)[0]
    lines = ["//! Gauss-Legendre rule with 16 points on [-1, 1]: the positive half of the nodes and the",
             "//! weights. Written by `tools/oracle/gen_conformity.py` (mpmath at 50 digits); do not edit.", "",
             f"/// Positive nodes, ascending.", f"pub(crate) const GL_NODES: [f64; {N_GL // 2}] = ["]
    with mp.workdps(50):
        pairs = []
        for x0 in sorted(v for v in xs0 if v > 0):
            x = mp.findroot(lambda t: mp.legendre(N_GL, t), mp.mpf(float(x0)))
            dp = mp.diff(lambda t: mp.legendre(N_GL, t), x)
            pairs.append((x, 2 / ((1 - x * x) * dp * dp)))
    lines += [f"    {sep(x)}," for x, _ in pairs] + ["];", "",
              "/// Weights of the positive nodes.", f"pub(crate) const GL_WEIGHTS: [f64; {N_GL // 2}] = ["]
    lines += [f"    {sep(w)}," for _, w in pairs] + ["];", ""]
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    mp.mp.dps = 80
    head = [f"# gen_conformity.py v1; Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}; {args.date}; precision 80 digits (risks 30)",
            "# fn, args, error, O, X, mode, tol f64, tol f32"]
    data = rows()
    data += [row(f, a, e, "0", "-", "abs", "0", "0") for f, a, e in BAD]
    (ROOT / "tests" / "data" / "conformity.tsv").write_text("\n".join(head + data) + "\n", encoding="utf-8")
    (ROOT / "src" / "conformity_nodes.rs").write_text(nodes(), encoding="utf-8")
    print(len(data), "rows")
