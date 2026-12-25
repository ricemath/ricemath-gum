"""Generate the comparison fixtures (scores, degrees of equivalence, consensus); no crate calls.

Exact fractions for the scores, Q and the DerSimonian-Laird values; mpmath (60 digits) root
finding for Mandel-Paule and the chi-square tail. Shares no code with the crate.
Usage: python3 tools/oracle/gen_comparison.py --date YYYY-MM-DD
"""

import argparse
import importlib
import importlib.metadata
import math
import pathlib
import platform
import random
from typing import cast
from fractions import Fraction

mp = importlib.import_module("mpmath")
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent


def fr(v: float) -> Fraction:
    """Return the exact value of a float."""
    return Fraction(v)


def num(v: object) -> str:
    """Write a reference number with 65 digits."""
    if isinstance(v, Fraction):
        v = mp.mpf(v.numerator) / v.denominator
    return mp.nstr(v, 65)


def fl(values: list[float]) -> str:
    """Write floats exactly (repr round-trips)."""
    return ",".join(repr(v) for v in values) or "-"


def sqrt_frac(f: Fraction) -> object:
    """Square root of an exact fraction at working precision."""
    return mp.sqrt(mp.mpf(f.numerator) / f.denominator)


def row(fn: str, variant: str, p: list[float], q: list[float], *tail: object) -> str:
    """One tab separated row; tail is (index, error, outputs)."""
    i, error, o = tail
    outputs = cast("list[object]", o)
    return "\t".join([fn, variant, fl(p), fl(q), str(i), str(error),
                      ",".join(num(v) for v in outputs) or "-"])


def scores(rng: random.Random) -> list[str]:
    """Rows of the scores and the degrees of equivalence."""
    out = []
    for k in range(12):
        x, xr = round(rng.uniform(-5, 5), 3), round(rng.uniform(-5, 5), 3)
        a, b = round(rng.uniform(0.01, 2), 3), round(rng.uniform(0.01, 2), 3)
        cov = round(rng.uniform(-0.2, 0.2) * min(a, b) ** 2, 6)
        s = sqrt_frac(fr(a) ** 2 + fr(b) ** 2)
        d = fr(x) - fr(xr)
        dd = mp.mpf(d.numerator) / d.denominator
        out.append(row("en_number", f"c{k}", [x, a, xr, b], [], 0, "-", [dd / s]))
        out.append(row("zeta_score", f"c{k}", [x, a, xr, b], [], 0, "-", [dd / s]))
        out.append(row("z_score", f"c{k}", [x, xr, a], [], 0, "-", [dd / mp.mpf(a)]))
        out.append(row("z_prime_score", f"c{k}", [x, xr, a, b], [], 0, "-", [dd / s]))
        var = fr(a) ** 2 + fr(b) ** 2 - 2 * fr(cov)
        ud = sqrt_frac(var)
        out.append(row("degree_of_equivalence", f"c{k}", [x, a, xr, b, cov], [], 0, "-",
                       [dd, ud, 2 * ud]))
        ud0 = sqrt_frac(fr(a) ** 2 + fr(b) ** 2)
        out.append(row("pairwise_degree_of_equivalence", f"c{k}", [x, a, xr, b], [], 0, "-",
                       [dd, ud0, 2 * ud0]))
    for kind in ("En", "Zeta", "Z", "ZPrime"):
        first, second = (1, 1) if kind == "En" else (2, 3)
        for sc in (0.0, 0.5, 1.0, 1.0001, -2.0, 2.5, -3.0, 3.5):
            klass = 0 if abs(sc) <= first else (1 if abs(sc) <= second else 2)
            out.append(row("score_class", kind, [sc], [], 0, "-", [klass]))
    nan, inf = math.nan, math.inf
    out.append(row("score_class", "Zeta", [nan], [], 0, "InvalidInput:score", []))
    out += [
        row("en_number", "err_x", [nan, 1, 0, 1], [], 0, "InvalidInput:x", []),
        row("en_number", "err_ux", [1, -1, 0, 1], [], 0, "InvalidInput:expanded_u_x", []),
        row("en_number", "err_xref", [1, 1, inf, 1], [], 0, "InvalidInput:x_ref", []),
        row("en_number", "err_uref", [1, 1, 0, nan], [], 0, "InvalidInput:expanded_u_ref", []),
        row("en_number", "zero", [1, 0, 0, 0], [], 0, "NoValue", []),
        row("zeta_score", "err_ux", [1, -1, 0, 1], [], 0, "InvalidInput:u_x", []),
        row("zeta_score", "err_uref", [1, 1, 0, -1], [], 0, "InvalidInput:u_ref", []),
        row("z_score", "err_sigma", [1, 0, 0], [], 0, "InvalidInput:sigma_pt", []),
        row("z_score", "err_assigned", [1, nan, 1], [], 0, "InvalidInput:assigned", []),
        row("z_prime_score", "err_sigma", [1, 0, -1, 1], [], 0, "InvalidInput:sigma_pt", []),
        row("z_prime_score", "err_u", [1, 0, 1, -1], [], 0, "InvalidInput:u_assigned", []),
        row("degree_of_equivalence", "err_cov", [1, 1, 0, 1, nan], [], 0,
            "InvalidInput:covariance", []),
        row("degree_of_equivalence", "err_u", [1, -1, 0, 1, 0], [], 0, "InvalidInput:u_x", []),
        row("degree_of_equivalence", "neg_var", [1, 1, 0, 1, 5], [], 0, "NoValue", []),
    ]
    return out


def make_case(rng: random.Random, kind: str, n: int) -> tuple[list[float], list[float]]:
    """Values and standard uncertainties of one comparison."""
    u = [round(rng.uniform(0.2, 2.0), 3) for _ in range(n)]
    mu = round(rng.uniform(-3, 3), 3)
    if kind == "equal":
        u = [u[0]] * n
    x = [round(mu + rng.gauss(0, 1) * (0.05 if kind == "consistent" else 1.0) * ui
               if kind != "equal" else mu + rng.gauss(0, 1.5) * ui, 4) for ui in u]
    if kind == "outlier":
        x[0] = round(mu + 12 * u[0], 4)
    return x, u


def consensus(x: list[float], u: list[float], label: str) -> list[str]:
    """Rows of chi-square, DerSimonian-Laird and Mandel-Paule."""
    n = len(x)
    fx, fu = [fr(v) for v in x], [fr(v) for v in u]
    w = [1 / (a * a) for a in fu]
    s1, s2 = sum(w), sum(a * a for a in w)
    xref = sum(a * b for a, b in zip(w, fx, strict=True)) / s1
    q = sum(a * (b - xref) ** 2 for a, b in zip(w, fx, strict=True))
    q_mp = mp.mpf(q.numerator) / q.denominator
    p = mp.gammainc(mp.mpf(n - 1) / 2, q_mp / 2, mp.inf, regularized=True)
    rows = [row("consistency_chi_square", label, x, u, 0, "-", [q_mp, n - 1, p])]
    tau2 = max(Fraction(0), (q - (n - 1)) / (s1 - s2 / s1))
    ws = [1 / (a * a + tau2) for a in fu]
    mean = sum(a * b for a, b in zip(ws, fx, strict=True)) / sum(ws)
    rows.append(row("consensus_dersimonian_laird", label, x, u, 0, "-",
                    [mean, sqrt_frac(1 / sum(ws)), tau2]))

    def big_f(t: object) -> object:
        wt = [1 / ((mp.mpf(a.numerator) / a.denominator) ** 2 + t) for a in fu]
        m = sum(a * (mp.mpf(b.numerator) / b.denominator)
                for a, b in zip(wt, fx, strict=True)) / sum(wt)
        return sum(a * (mp.mpf(b.numerator) / b.denominator - m) ** 2
                   for a, b in zip(wt, fx, strict=True)) - (n - 1)

    t = mp.mpf(0)
    if big_f(mp.mpf(0)) > 0:
        hi = mp.mpf(1)
        while big_f(hi) > 0:
            hi *= 2
        t = mp.findroot(big_f, (mp.mpf(0), hi), solver="anderson", tol=mp.mpf(10) ** -50,
                        maxsteps=500)
    wt = [1 / ((mp.mpf(a.numerator) / a.denominator) ** 2 + t) for a in fu]
    m = sum(a * (mp.mpf(b.numerator) / b.denominator)
                for a, b in zip(wt, fx, strict=True)) / sum(wt)
    rows.append(row("consensus_mandel_paule", label, x, u, 0, "-",
                    [m, mp.sqrt(1 / sum(wt)), t]))
    # degree of equivalence to the weighted mean, for every index of the first 3 cases
    uref2 = 1 / s1
    for i in range(min(n, 3)):
        ud = sqrt_frac(fu[i] ** 2 - uref2)
        d = fx[i] - xref
        rows.append(row("degree_of_equivalence_to_weighted_mean", f"{label}_i{i}", x, u, i, "-",
                        [d, ud, 2 * ud]))
    return rows


def main(date: str) -> None:
    """Write tests/data/comparison.tsv."""
    rng = random.Random(1262026)
    lines = [f"# gen_comparison.py v1; date {date}; Python {platform.python_version()}",
             f"# mpmath {importlib.metadata.version('mpmath')}; precision 60 digits; fractions",
             "# tolerance: 1e-12 relative (f64), 1e-4 relative (f32, scores only); tau2 = 0 exact",
             "function\tvariant\tp\tq\ti\terror\to"]
    lines += scores(rng)
    kinds = ["consistent", "outlier", "equal", "general"]
    for k in range(60):
        n = 2 + (k * 29) // 59
        kind = kinds[k % 4]
        x, u = make_case(rng, kind, n)
        lines += consensus(x, u, f"{kind}{k}_n{n}")
    # the hand cases of the task text, as inputs of the generator
    lines += consensus([10.0, 12.0, 11.0], [0.5] * 3, "hand3")
    lines += consensus([10.0, 12.0, 11.0, 13.0], [0.5, 1.0, 0.5, 2.0], "hand4")
    x, u = [1.0, 2.0, 3.0], [1.0, 1.0, 1.0]
    lines += [
        row("consensus_dersimonian_laird", "err_n", [1.0], [1.0], 0, "InvalidInput:values", []),
        row("consensus_dersimonian_laird", "err_nan", [1.0, math.nan], [1.0, 1.0], 0,
            "InvalidInput:values", []),
        row("consensus_dersimonian_laird", "err_len", x, [1.0, 1.0], 0,
            "InvalidInput:uncertainties", []),
        row("consensus_dersimonian_laird", "err_u0", x, [1.0, 0.0, 1.0], 0,
            "InvalidInput:uncertainties", []),
        row("consensus_mandel_paule", "err_n", [], [], 0, "InvalidInput:values", []),
        row("consensus_mandel_paule", "err_uneg", x, [1.0, -1.0, 1.0], 0,
            "InvalidInput:uncertainties", []),
        row("consistency_chi_square", "err_n", [1.0], [1.0], 0, "InvalidInput:values", []),
        row("consistency_chi_square", "err_uinf", x, [1.0, math.inf, 1.0], 0,
            "InvalidInput:uncertainties", []),
        row("degree_of_equivalence_to_weighted_mean", "err_i", x, u, 3, "InvalidInput:i", []),
        row("degree_of_equivalence_to_weighted_mean", "err_n", [1.0], [1.0], 0,
            "InvalidInput:values", []),
    ]
    path = ROOT / "tests" / "data" / "comparison.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        main(parser.parse_args().date)
