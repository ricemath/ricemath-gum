"""Generate conformity-assessment references (O: mpmath, X: scipy) and the Gauss-Legendre nodes.

python3 tools/oracle/gen_conformity.py --date YYYY-MM-DD

Writes tests/data/conformity.tsv and src/conformity_nodes.rs. Shares no code with the crate.
Row: fn, args (space separated), error name or -, O (comma separated outputs), X ('-' when
none), mode (abs or rel), tolerance f64, tolerance f32.
"""

import argparse
import datetime as dt
import itertools
import pathlib
import platform
from itertools import starmap
from typing import Any

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]
import scipy.stats  # pyright: ignore[reportMissingImports]

ROOT = pathlib.Path(__file__).resolve().parents[2]
INF = float("inf")
NAN = float("nan")
N_GL = 16
type MPF = Any
type Num = float | MPF
Tol = tuple[str, str, str]
DIGITS = 80
RISK_DIGITS = 30


def num(v: Num) -> str:
    """Text of a float that the Rust parser reads back to the same double."""
    return repr(float(v))


def tcdf(x: Num, nu: Num) -> MPF:
    """Student t distribution function (normal for nu = inf), from the lower tail."""
    if nu == mp.inf:
        return mp.ncdf(x)
    if x == -mp.inf:
        return mp.mpf(0)
    if x == mp.inf:
        return mp.mpf(1)
    tail = mp.betainc(nu / 2, mp.mpf(1) / 2, 0, nu / (nu + x * x), regularized=True) / 2
    return tail if x <= 0 else 1 - tail


def conf(args: tuple[Num, ...]) -> MPF:
    """Probability of the true value inside the tolerance: args y, u, nu, lower, upper."""
    y, u, nu, lo, hi = (mp.mpf(v) for v in args)
    return tcdf((hi - y) / u, nu) - tcdf((lo - y) / u, nu)


def nonconf(args: tuple[Num, ...]) -> MPF:
    """Probability of the true value outside the tolerance, from the two tails."""
    y, u, nu, lo, hi = (mp.mpf(v) for v in args)
    return tcdf((lo - y) / u, nu) + tcdf(-(hi - y) / u, nu)


def accept_limits(lo: Num, hi: Num, u: Num, p: Num) -> tuple[MPF, MPF]:
    """Return the acceptance limits (A_L, A_U) for a minimum probability p (normal)."""
    lo, hi, u, p = (mp.mpf(v) for v in (lo, hi, u, p))
    z = mp.sqrt(2) * mp.erfinv(2 * p - 1)
    if lo == -mp.inf and hi == mp.inf:
        return -mp.inf, mp.inf
    if hi == mp.inf:
        return lo + z * u, mp.inf
    if lo == -mp.inf:
        return -mp.inf, hi - z * u

    def gap(y: MPF) -> MPF:
        return conf((y, u, mp.inf, lo, hi)) - p

    a_hi = mp.findroot(
        gap, ((lo + hi) / 2, hi + 50 * u), solver="anderson", tol=mp.mpf(10) ** -50, maxsteps=500
    )
    return lo + hi - a_hi, a_hi


def risks(args: tuple[Num, ...]) -> tuple[MPF, MPF]:
    """Consumer and producer risk by quadrature: y0 u0 lower upper a_lower a_upper u_m."""
    y0, u0, lo, hi, al, ah, um = (mp.mpf(v) for v in args)

    def accepted(e: MPF) -> MPF:
        return mp.ncdf((ah - e) / um) - mp.ncdf((al - e) / um)

    def rejected(e: MPF) -> MPF:
        return 1 - accepted(e)

    pts = sorted({p for p in (lo, hi, al, ah, y0) if abs(p) != mp.inf})
    ends = [-mp.inf, *pts, mp.inf]

    def integral(fn: object, *, inside: bool) -> MPF:
        total = mp.mpf(0)
        for a, b in itertools.pairwise(ends):
            if b == mp.inf:
                mid = a + 1
            elif a == -mp.inf:
                mid = b - 1
            else:
                mid = (a + b) / 2
            if (lo <= mid <= hi) == inside:
                knots = [a, b] if mp.inf in (abs(a), abs(b)) else [a, (a + b) / 2, b]
                total += mp.quad(lambda e: mp.npdf(e, y0, u0) * fn(e), knots)  # type: ignore[operator]
        return total

    return integral(accepted, inside=False), integral(rejected, inside=True)


def fmt(vals: list[Num]) -> str:
    """Comma separated outputs, 40 digits."""
    return ",".join(
        str(mp.nstr(v, 40)) if abs(v) != mp.inf else ("inf" if v > 0 else "-inf") for v in vals
    )


def row(fn: str, args: tuple[Num, ...], out: tuple[str, str], tol: Tol) -> str:
    """One data row: out is (O, X); tol is (mode, tolerance f64, tolerance f32)."""
    return "\t".join((fn, " ".join(num(a) for a in args), "-", out[0], out[1], *tol))


def bad_row(fn: str, args: tuple[Num, ...], name: str) -> str:
    """One error row: the name of the argument that must be reported."""
    return "\t".join((fn, " ".join(num(a) for a in args), name, "0", "-", "abs", "0", "0"))


def prob_rows() -> list[str]:
    """Rows of conformity_probability and nonconformance_probability."""
    out = []
    tols = ((-2.0, 2.0), (-10.0, 10.0), (0.1, 0.2), (-INF, 2.0), (-2.0, INF), (-0.001, 0.001))
    for lo, hi in tols:
        for y, u in ((0.0, 1.0), (1.5, 0.5), (-3.0, 0.7), (2.0, 1.0), (0.15, 0.02)):
            for nu in (INF, 4.0, 2.5, 30.0):
                dist = scipy.stats.norm if nu == INF else scipy.stats.t(nu)
                xv = dist.cdf((hi - y) / u) - dist.cdf((lo - y) / u)
                args = (y, u, nu, lo, hi)
                out.append(
                    row(
                        "conformity_probability",
                        args,
                        (fmt([conf(args)]), num(xv)),
                        ("abs", "4e-14", "4e-6"),
                    )
                )
    for y, u, nu in (
        (13.4, 1.0, INF),
        (-13.4, 1.0, INF),
        (40.0, 2.0, 5.0),
        (0.0, 1.0, INF),
        (3.0, 0.5, 8.0),
        (-2.0, 1.0, INF),
    ):
        args = (y, u, nu, -2.0, 2.0)
        dist = scipy.stats.norm if nu == INF else scipy.stats.t(nu)
        xv = dist.cdf((-2.0 - y) / u) + dist.sf((2.0 - y) / u)
        out.append(
            row(
                "nonconformance_probability",
                args,
                (fmt([nonconf(args)]), num(xv)),
                ("rel", "1e-10", "1e-3"),
            )
        )
    # far outside: probability about 1e-30, relative tolerance through the tail form
    out.extend(
        row(
            "conformity_probability",
            (y, 1.0, INF, -2.0, 2.0),
            (fmt([conf((y, 1.0, INF, -2.0, 2.0))]), "-"),
            ("rel", "1e-10", "1e-3"),
        )
        for y in (13.4, -13.4, 15.0, -12.0)
    )
    return out


def limit_rows() -> list[str]:
    """Rows of acceptance_limits, the guard band functions and the indices."""
    out = []
    cases = (
        (-2.0, 2.0, 0.5, 0.95),
        (-2.0, 2.0, 0.1, 0.99),
        (-INF, 10.0, 1.0, 0.95),
        (0.0, INF, 0.3, 0.9),
        (-1.0, 1.0, 0.2, 0.5),
        (-1.0, 1.0, 0.2, 0.2),
        (-3.0, 3.0, 0.4, 0.999),
        (5.0, 6.0, 0.05, 0.97),
        (-INF, INF, 1.0, 0.95),
    )
    for case in cases:
        xv = "-"
        if case[0] == -INF and case[1] != INF:
            xv = "-inf," + num(case[1] - scipy.stats.norm.ppf(case[3]) * case[2])
        out.append(
            row(
                "acceptance_limits",
                case,
                (fmt(list(accept_limits(*case))), xv),
                ("abs", "1e-12", "2e-5"),
            )
        )
    for uu, m in ((0.5, 1.0), (0.5, -0.5), (1.0, 0.0), (0.25, 2.0)):
        out.append(
            row(
                "guard_band_simple", (uu, m), (fmt([mp.mpf(uu) * m]), "-"), ("abs", "1e-15", "1e-6")
            )
        )
    for lo, hi, w in (
        (-2.0, 2.0, 0.5),
        (-2.0, 2.0, -0.5),
        (0.0, 10.0, 0.0),
        (-INF, 3.0, 1.0),
        (0.0, INF, -1.0),
    ):
        ref = fmt([mp.mpf(lo) + w, mp.mpf(hi) - w])
        out.append(
            row("acceptance_limits_guarded", (lo, hi, w), (ref, "-"), ("abs", "1e-15", "1e-6"))
        )
    for lo, hi, u in ((-2.0, 2.0, 0.5), (0.0, 1.0, 0.01), (-5.0, 5.0, 1.0)):
        width = mp.mpf(hi) - lo
        out.extend(
            (
                row(
                    "measurement_capability_index",
                    (lo, hi, u),
                    (fmt([width / (4 * mp.mpf(u))]), "-"),
                    ("rel", "1e-14", "1e-5"),
                ),
                row(
                    "test_uncertainty_ratio",
                    (lo, hi, u),
                    (fmt([width / (2 * mp.mpf(u))]), "-"),
                    ("rel", "1e-14", "1e-5"),
                ),
            )
        )
    out.extend(
        (
            bad_row("acceptance_limits", (-0.1, 0.1, 1.0, 0.95), "NoValue"),
            bad_row("acceptance_limits_guarded", (-1.0, 1.0, 1.5), "w"),
        )
    )
    return out


def decision_rows() -> list[str]:
    """Rows of decision: args y u lower upper rule param; outputs letter and probability."""
    out = []
    cases = (
        (0.0, 0.5, -2.0, 2.0, 0.0, 0.0),
        (2.1, 0.5, -2.0, 2.0, 0.0, 0.0),
        (1.9, 0.5, -2.0, 2.0, 1.0, 0.5),
        (1.4, 0.5, -2.0, 2.0, 1.0, 0.5),
        (1.4, 0.5, -2.0, 2.0, 1.0, -0.5),
        (1.5, 0.5, -2.0, 2.0, 2.0, 0.8),
        (1.5, 0.5, -2.0, 2.0, 2.0, 0.9),
        (0.0, 1.0, -2.0, INF, 2.0, 0.95),
        (3.0, 1.0, -2.0, INF, 0.0, 0.0),
    )
    for y, u, lo, hi, rule, par in cases:
        pr = conf((y, u, INF, lo, hi))
        if rule == 0.0:
            accept = lo <= y <= hi
        elif rule == 1.0:
            accept = lo + par <= y <= hi - par
        else:
            accept = pr >= par
        letter = "A," if accept else "R,"
        out.append(
            row(
                "decision",
                (y, u, lo, hi, rule, par),
                (letter + str(mp.nstr(pr, 40)), "-"),
                ("abs", "4e-14", "4e-6"),
            )
        )
    return out


def risk_rows() -> list[str]:
    """Rows of consumer_risk and producer_risk: y0 u0 lower upper a_lower a_upper u_m."""
    out = []
    cases = (
        (0, 1, -2, 2, -2, 2, 0.5),
        (0, 1, -2, 2, -1.5, 1.5, 0.5),
        (0, 1, -2, 2, -2.5, 2.5, 0.5),
        (0.5, 0.5, -2, 2, -1.8, 1.8, 0.2),
        (1.0, 2.0, -3, 3, -2, 2, 1.0),
        (0, 0.3, -1, 1, -0.9, 0.9, 0.05),
        (3, 1, -2, 2, -2, 2, 0.5),
        (0, 1, -INF, 2, -INF, 1.5, 0.5),
        (0, 1, -2, INF, -1.5, INF, 0.4),
        (0, 1, -2, 2, -1.0, 1.0, 0.1),
        (-1, 0.8, -2, 2, -2.2, 2.2, 0.3),
        (0.2, 1.5, -4, 4, -3.5, 3.5, 0.7),
    )
    tol = ("abs", "1e-12", "2e-5")
    with mp.workdps(RISK_DIGITS):
        for raw in cases:
            args = tuple(float(a) for a in raw)
            consumer, producer = risks(args)
            out.extend(
                (
                    row("consumer_risk", args, (fmt([consumer]), "-"), tol),
                    row("producer_risk", args, (fmt([producer]), "-"), tol),
                )
            )
    return out


BAD = (
    ("conformity_probability", (0.0, 0.0, INF, -1.0, 1.0), "u"),
    ("conformity_probability", (0.0, -1.0, INF, -1.0, 1.0), "u"),
    ("conformity_probability", (NAN, 1.0, INF, -1.0, 1.0), "y"),
    ("conformity_probability", (0.0, 1.0, 0.0, -1.0, 1.0), "nu"),
    ("conformity_probability", (0.0, 1.0, INF, 1.0, 1.0), "lower"),
    ("conformity_probability", (0.0, 1.0, INF, 2.0, 1.0), "lower"),
    ("nonconformance_probability", (0.0, 0.0, INF, -1.0, 1.0), "u"),
    ("nonconformance_probability", (0.0, 1.0, -1.0, -1.0, 1.0), "nu"),
    ("acceptance_limits", (-1.0, 1.0, 0.0, 0.9), "u"),
    ("acceptance_limits", (1.0, 1.0, 1.0, 0.9), "lower"),
    ("acceptance_limits", (-1.0, 1.0, 1.0, 1.0), "min_probability"),
    ("acceptance_limits", (-1.0, 1.0, 1.0, 0.0), "min_probability"),
    ("guard_band_simple", (NAN, 1.0), "expanded_uncertainty"),
    ("guard_band_simple", (1.0, INF), "multiplier"),
    ("acceptance_limits_guarded", (1.0, 1.0, 0.0), "lower"),
    ("acceptance_limits_guarded", (-1.0, 1.0, NAN), "w"),
    ("decision", (0.0, 0.0, -1.0, 1.0, 0.0, 0.0), "u"),
    ("decision", (0.0, 1.0, 1.0, -1.0, 0.0, 0.0), "lower"),
    ("decision", (0.0, 1.0, -1.0, 1.0, 2.0, 1.0), "p"),
    ("measurement_capability_index", (-1.0, 1.0, 0.0), "u"),
    ("measurement_capability_index", (1.0, -1.0, 1.0), "lower"),
    ("measurement_capability_index", (-INF, 1.0, 1.0), "lower"),
    ("test_uncertainty_ratio", (-1.0, 1.0, 0.0), "expanded_uncertainty"),
    ("test_uncertainty_ratio", (1.0, 1.0, 1.0), "lower"),
    ("consumer_risk", (0.0, 0.0, -1.0, 1.0, -1.0, 1.0, 0.5), "u0"),
    ("consumer_risk", (0.0, 1.0, 1.0, -1.0, -1.0, 1.0, 0.5), "lower"),
    ("consumer_risk", (0.0, 1.0, -1.0, 1.0, 1.0, -1.0, 0.5), "a_lower"),
    ("consumer_risk", (0.0, 1.0, -1.0, 1.0, -1.0, 1.0, 0.0), "u_m"),
    ("producer_risk", (0.0, -1.0, -1.0, 1.0, -1.0, 1.0, 0.5), "u0"),
    ("producer_risk", (NAN, 1.0, -1.0, 1.0, -1.0, 1.0, 0.5), "y0"),
    ("producer_risk", (0.0, 1.0, -1.0, 1.0, -1.0, 1.0, -0.5), "u_m"),
)


def sep(v: Num) -> str:
    """Rust literal with underscores in groups of three after the point."""
    whole, frac = repr(float(v)).split(".")
    return whole + "." + "_".join(frac[i : i + 3] for i in range(0, len(frac), 3))


def nodes() -> str:
    """Gauss-Legendre nodes and weights (positive half) by Newton refinement at 50 digits."""
    xs0 = np.polynomial.legendre.leggauss(N_GL)[0]
    lines = [
        "//! Gauss-Legendre rule with 16 points on [-1, 1]: the positive half of the nodes and the",
        "//! weights. Written by `tools/oracle/gen_conformity.py` (mpmath at 50 digits);",
        "//! do not edit.",
        "",
        "/// Positive nodes, ascending.",
        f"pub(crate) const GL_NODES: [f64; {N_GL // 2}] = [",
    ]

    def leg(t: MPF) -> MPF:
        return mp.legendre(N_GL, t)

    with mp.workdps(50):
        pairs = []
        for x0 in sorted(v for v in xs0 if v > 0):
            x = mp.findroot(leg, mp.mpf(float(x0)))
            dp = mp.diff(leg, x)
            pairs.append((x, 2 / ((1 - x * x) * dp * dp)))
    lines += [f"    {sep(x)}," for x, _ in pairs]
    lines += [
        "];",
        "",
        "/// Weights of the positive nodes.",
        f"pub(crate) const GL_WEIGHTS: [f64; {N_GL // 2}] = [",
    ]
    lines += [f"    {sep(w)}," for _, w in pairs]
    return "\n".join([*lines, "];", ""])


def main() -> None:
    """Write the data file and the node file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    args = parser.parse_args()
    mp.workdps(DIGITS).__enter__()
    head = [
        (
            f"# gen_conformity.py v1; Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}; {args.date}; "
            f"precision {DIGITS} digits (risks {RISK_DIGITS})"
        ),
        "# fn, args, error, O, X, mode, tol f64, tol f32",
    ]
    data = [*prob_rows(), *limit_rows(), *decision_rows(), *risk_rows()]
    data += starmap(bad_row, BAD)
    table = "\n".join([*head, *data]) + "\n"
    (ROOT / "tests" / "data" / "conformity.tsv").write_text(table, encoding="utf-8")
    (ROOT / "src" / "conformity_nodes.rs").write_text(nodes(), encoding="utf-8")
    print(len(data), "rows")


if __name__ == "__main__":
    main()
