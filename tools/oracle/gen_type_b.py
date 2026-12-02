"""Generate independent Type B bounds: 60-digit O, SciPy X, target-float mirror."""

import argparse
import importlib.metadata
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
from scipy import integrate, stats

NAMES = ["type_b_" + s for s in (
    "rectangular", "triangular", "arcsine", "trapezoidal", "curvilinear_trapezoidal")]


def oracle(kind: int, a: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Evaluate closed forms at 60 digits on exactly target-rounded inputs."""
    if kind < 3:
        return a / mp.sqrt((3, 6, 2)[kind])
    if kind == 3:
        return a * mp.sqrt((1 + b * b) / 6)
    return mp.sqrt(a * a / 3 + b * b / 9)


def crosscheck(kind: int, a: float, b: float) -> float:
    """Evaluate SciPy moments in unit-width coordinates without extreme squares.

    Substitution A=a*t, x=a*z makes dblquad compute variance/a**2.
    At d=0 the mixing distribution collapses to the uniform distribution.
    """
    if kind < 4:
        distributions = (stats.uniform(loc=-1, scale=2), stats.triang(0.5, loc=-1, scale=2),
                         stats.arcsine(loc=-1, scale=2),
                         stats.trapezoid((1 - b) / 2, (1 + b) / 2, loc=-1, scale=2))
        return float(distributions[kind].std()) * a
    if not a or not b:
        return float(stats.uniform.std(loc=-1, scale=2)) * a
    ratio = b / a
    variance, _ = integrate.dblquad(
        lambda z, t: z * z / (4 * t * ratio), 1 - ratio, 1 + ratio,
        lambda t: -t, lambda t: t, epsabs=1e-13, epsrel=1e-13)
    return a * math.sqrt(variance)


def float_mirror(kind: int, a: np.floating, b: np.floating, dtype: type) -> np.floating:
    """Mirror the stated operation order in the target type."""
    if kind < 3:
        return dtype(a / dtype(np.sqrt(dtype((3, 6, 2)[kind]))))
    if kind == 3:
        return dtype(a * np.sqrt(dtype(dtype(1 + dtype(b * b)) / dtype(6))))
    r = dtype(b / a) if a else dtype(0)
    return dtype(a * np.sqrt(dtype(dtype(1) / dtype(3) + dtype(r * r) / dtype(9))))


def generate(dtype: type, date: str) -> None:
    """Generate normal, extreme, zero, and ordered error rows for one target type."""
    rows = []
    widths = [0, 1e-300, 3.7e-9, 0.5, 1, 2.5e30, 1e300]
    if dtype is np.float32:
        widths = [0, np.finfo(dtype).tiny, 3.7e-9, 0.5, 1, 2.5e30,
                  np.finfo(dtype).max]
    for width in widths:
        for kind in range(5):
            for shape in ([0] if kind < 3 else [0, 0.25, 0.5, 1] if kind == 3
                          else [0, 0.1, 0.5, 1]):
                a = dtype(width)
                b = dtype(shape if kind == 3 else a * dtype(shape))
                aa, bb = mp.mpf(float(a)), mp.mpf(float(b))
                o = oracle(kind, aa, bb)
                x = crosscheck(kind, float(a), float(b))
                mirror = float_mirror(kind, a, b, dtype)
                scale = 2 * o + (aa * bb * bb / (6 * mp.sqrt((1 + bb * bb) / 6))
                                 if kind == 3 else 0)
                error = (abs(mp.mpf(float(mirror)) - o)
                         / (float(np.finfo(dtype).eps) * scale)) if scale else 0
                k = 16
                while k < 4 * error:
                    k *= 2
                rows.append((NAMES[kind], float(a), float(b), "-", mp.nstr(o, 62),
                             mp.nstr(scale, 62), k, x))
    for kind in range(5):
        rows.extend((NAMES[kind], a, math.nan, "half_width", "-", 0, 16, "-")
                    for a in [-1, math.nan, math.inf, -math.inf])
    for kind, name in [(3, "beta"), (4, "d")]:
        for a, b in [(1, -1), (1, math.nan), (1, math.inf), (1, 1.01),
                     (0, 1.1), (0, math.nan)]:
            rows.append((NAMES[kind], a, b, name, "-", 0, 16, "-"))
    try:
        sympy_version = importlib.metadata.version("sympy")
    except importlib.metadata.PackageNotFoundError:
        sympy_version = "unavailable (not used)"
    header = (f"# gen_type_b.py v1; {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; sympy {sympy_version}; "
              f"numpy {np.__version__}; scipy {importlib.metadata.version('scipy')}; 60 digits\n"
              "# O closed forms; X SciPy moments/dblquad in unit-width coordinates.\n"
              "# Target-rounded inputs; scale=|o|+sum |arg*d(o)/d(arg)|.\n"
              "# k: smallest power of two >=4*mirror error/(eps*scale), floor 16.\n"
              "function\ta\tb\terror\to\tscale\tk\tx\n")
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
    suffix = "_f32" if dtype is np.float32 else ""
    (path / f"type_b{suffix}.tsv").write_text(
        header + "".join("\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60):
        for target in (np.float64, np.float32):
            generate(target, parser.parse_args().date)
