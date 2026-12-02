"""Generate independent Type B bounds: 60-digit O, SciPy X, target-float mirror."""

import argparse
import importlib
import importlib.metadata
import math
import operator
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
integrate = importlib.import_module("scipy.integrate")
stats = importlib.import_module("scipy.stats")

NAMES = ["type_b_" + s for s in (
    "rectangular", "triangular", "arcsine", "trapezoidal", "curvilinear_trapezoidal")]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            info = np.finfo("float32" if dtype is np.float32 else "float64")
            rows = []
            widths = [0, 1e-300, 3.7e-9, 0.5, 1, 2.5e30, 1e300]
            if dtype is np.float32:
                widths = [0, info.tiny, 3.7e-9, 0.5, 1, 2.5e30,
                          info.max]
            for width in widths:
                for kind in range(5):
                    for shape in ([0] if kind < 3 else [0, 0.25, 0.5, 1] if kind == 3
                                  else [0, 0.1, 0.5, 1]):
                        a = dtype(width)
                        b = dtype(shape if kind == 3 else a * dtype(shape))
                        aa, bb = mp.mpf(float(a)), mp.mpf(float(b))
                        # Route O: closed forms at 60 digits on target-rounded inputs.
                        if kind < 3:
                            o = aa / mp.sqrt((3, 6, 2)[kind])
                            mirror = dtype(a / dtype(np.sqrt(dtype((3, 6, 2)[kind]))))
                        elif kind == 3:
                            o = aa * mp.sqrt((1 + bb * bb) / 6)
                            mirror = dtype(a * np.sqrt(dtype(dtype(1 + dtype(b * b)) / dtype(6))))
                        else:
                            o = mp.sqrt(aa * aa / 3 + bb * bb / 9)
                            r = dtype(b / a) if a else dtype(0)
                            mirror = dtype(a * np.sqrt(dtype(dtype(1) / dtype(3)
                                                            + dtype(r * r) / dtype(9))))
                        # Route X: scale unit-width SciPy moments to avoid extreme squares.
                        if kind < 4:
                            distributions = (
                                stats.uniform(loc=-1, scale=2), stats.triang(0.5, loc=-1, scale=2),
                                stats.arcsine(loc=-1, scale=2),
                                stats.trapezoid((1 - float(b)) / 2, (1 + float(b)) / 2,
                                                loc=-1, scale=2))
                            x = float(distributions[kind].std()) * float(a)
                        elif not a or not b:
                            x = float(stats.uniform.std(loc=-1, scale=2)) * float(a)
                        else:
                            # A=a*t and x=a*z make dblquad compute variance/a**2.
                            ratio = float(b) / float(a)
                            variance, _ = integrate.dblquad(
                                lambda z, t, ratio=ratio: z * z / (4 * t * ratio),
                                1 - ratio, 1 + ratio,
                                operator.neg, operator.pos, epsabs=1e-13, epsrel=1e-13)
                            x = float(a) * math.sqrt(variance)
                        scale = 2 * o + (aa * bb * bb / (6 * mp.sqrt((1 + bb * bb) / 6))
                                         if kind == 3 else 0)
                        error = (abs(mp.mpf(float(mirror)) - o)
                                 / (float(info.eps) * scale)) if scale else 0
                        k = 16
                        while k < 4 * error:
                            k *= 2
                        rows.append((NAMES[kind], float(a), float(b), "-", mp.nstr(o, 62),
                                     mp.nstr(scale, 62), k, x))
            for kind in range(5):
                rows.extend((NAMES[kind], a, math.nan, "half_width", "-", 0, 16, "-")
                            for a in (-1, math.nan, math.inf, -math.inf))
            for kind, name in ((3, "beta"), (4, "d")):
                for a, b in ((1, -1), (1, math.nan), (1, math.inf), (1, 1.01),
                             (0, 1.1), (0, math.nan)):
                    rows.append((NAMES[kind], a, b, name, "-", 0, 16, "-"))
            try:
                sympy_version = importlib.metadata.version("sympy")
            except importlib.metadata.PackageNotFoundError:
                sympy_version = "unavailable (not used)"
            header = (f"# gen_type_b.py v1; {date}; Python {platform.python_version()}; "
                      f"mpmath {mp.__version__}; sympy {sympy_version}; "
                      f"numpy {np.__version__}; scipy {importlib.metadata.version('scipy')}; "
                      "60 digits\n"
                      "# O closed forms; X SciPy moments/dblquad in unit-width coordinates.\n"
                      "# Target-rounded inputs; scale=|o|+sum |arg*d(o)/d(arg)|.\n"
                      "# k: smallest power of two >=4*mirror error/(eps*scale), floor 16.\n"
                      "function\ta\tb\terror\to\tscale\tk\tx\n")
            path = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
            suffix = "_f32" if dtype is np.float32 else ""
            (path / f"type_b{suffix}.tsv").write_text(
                header + "".join("\t".join(map(str, row)) + "\n" for row in rows), encoding="utf-8")
