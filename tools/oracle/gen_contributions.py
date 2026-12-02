"""Generate contribution references: mpmath O, numpy X and a typed float mirror."""

import argparse
import importlib.metadata
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

VERSION = "1"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = ("uncertainty_contributions", "contribution_shares", "relative_uncertainty_power_model")


Args = tuple[list[float], list[float], list[float]]
Typ = type[np.float32] | type[np.float64]


def references(fn: str, args: Args) -> list[mp.mpf]:
    """Evaluate the defining formulas at 60 digits without the Rust implementation."""
    c, x, u = args
    a = [abs(mp.mpf(ci) * mp.mpf(ui)) for ci, ui in zip(c, u, strict=True)]
    if fn == FUNCTIONS[2]:
        return [mp.sqrt(sum((ai / mp.mpf(xi)) ** 2 for ai, xi in zip(a, x, strict=True)))]
    variance = sum(ai**2 for ai in a)
    return [mp.sqrt(variance), *([ai**2 / variance for ai in a] if fn == FUNCTIONS[1] else a)]


def floats(fn: str, args: Args, typ: Typ, *, mirror: bool) -> list[float]:
    """Independent X uses hypot; the mirror follows the specified scaled summation."""
    c, x, u = args
    a = np.abs(np.array(c, dtype=typ)) * np.array(u, dtype=typ)
    if fn == FUNCTIONS[2]:
        a = a / np.abs(np.array(x, dtype=typ))
    m = max(a)
    s = sum(((ai / m) ** typ(2) for ai in a), typ(0)) if m else typ(0)
    norm = m * np.sqrt(s) if mirror else np.hypot.reduce(a)
    if fn == FUNCTIONS[2]:
        return [float(norm)]
    out = ((a / m) ** typ(2) / s if mirror else (a / norm) ** 2) if fn == FUNCTIONS[1] else a
    return [float(norm), *(float(v) for v in (out if fn == FUNCTIONS[1] else a))]


def generate(date: str, typ: Typ) -> None:
    """Write both precisions, including named validation and range errors."""
    small, large = (1e-20, 1e18) if typ == np.float32 else (1e-160, 1e150)
    cases = [([(-1.0) ** i * (i + 1) for i in range(n)], [2.0] * n,
              [0.125 * (i + 1) for i in range(n)]) for n in (1, 2, 3, 5, 10)]
    cases += [([1.0, -2.0], [1.0, -1.0], [v, v]) for v in (small, large)]
    cases += [([-2.0, 0.0, 3.0], [-2.0, 1.0, 4.0], [0.0, 2.0, 0.5])]
    try:
        sympy_version = importlib.metadata.version("sympy")
    except importlib.metadata.PackageNotFoundError:
        sympy_version = "not installed (unused)"
    lines = [f"# gen_contributions.py v{VERSION}; date {date}; Python {platform.python_version()}",
             f"# mpmath {mp.__version__}; numpy {np.__version__}; precision 60 digits",
             f"# sympy {sympy_version}; scipy {scipy.__version__} (unused)",
             "# O defining formulas; X float64 hypot; k = max(8, ceil(mirror error/eps/scale)+4)",
             "# scale = |O|; bound k eps scale per output; errors checked by name",
             "function\tvariant\tc\tx\tu\toutlen\terror\to\tscale\tk\txref"]

    def emit(fn: str, variant: str, data: Args, outlen: int, error: str = "-") -> None:
        c, x, u = data
        args = [",".join(repr(float(v)) for v in a) or "-" for a in (c, x, u)]
        fields = [fn, variant, *args, str(outlen), error]
        if error == "-":
            o = references(fn, data)
            scale = [abs(v) for v in o]
            mirror = floats(fn, data, typ, mirror=True)
            eps = mp.mpf(float(np.finfo(typ).eps))
            k = max([8, *(math.ceil(float(abs(mp.mpf(v) - r) / (eps * s))) + 4
                         for v, r, s in zip(mirror, o, scale, strict=True) if s)])
            assert k <= 32
            fields += [",".join(mp.nstr(v, 65) for v in o),
                       ",".join(mp.nstr(v, 65) for v in scale), str(k),
                       ",".join(repr(v) for v in floats(fn, data, np.float64, mirror=False))]
        else:
            fields += ["-", "-", "-", "-"]
        lines.append("\t".join(fields))

    for fn in FUNCTIONS:
        for i, (c0, x0, u0) in enumerate(cases):
            data = tuple([float(typ(v)) for v in a] for a in (c0, x0, u0))
            emit(fn, f"case{i}", data, len(c0))
        name = "p" if fn == FUNCTIONS[2] else "c"
        errors = [([], [], [], 0, f"InvalidInput:{name}"),
                  ([math.nan], [0.0], [-1.0], 0, f"InvalidInput:{name}"),
                  ([1.0], [1.0], [], 1, "InvalidInput:u"),
                  ([1.0], [1.0], [-1.0], 0, "InvalidInput:u"),
                  ([1.0], [1.0], [math.inf], 1, "InvalidInput:u")]
        if fn == FUNCTIONS[2]:
            errors += [([1.0], x, [-1.0], 1, "InvalidInput:x")
                       for x in ([], [0.0], [math.inf], [math.nan])]
        else:
            errors += [([1.0], [1.0], [1.0], 0, "InvalidInput:out")]
        errors += [([float(np.finfo(typ).max)], [1.0], [2.0], 1, "NoValue")]
        for i, (c, x, u, size, error) in enumerate(errors):
            emit(fn, f"error{i}", (c, x, u), size, error)
        emit(fn, "zero", ([1.0], [1.0], [0.0]), 1,
             "NoValue" if fn == FUNCTIONS[1] else "-")
    name = "contributions_f32.tsv" if typ == np.float32 else "contributions.tsv"
    path = ROOT / "tests" / "data" / name
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Generate deterministic fixtures for the supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    mp.mp.dps = 60
    date = parser.parse_args().date
    for typ in (np.float64, np.float32):
        generate(date, typ)


if __name__ == "__main__":
    main()
