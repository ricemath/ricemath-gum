"""Generate contribution references: mpmath O, numpy X and a typed float mirror."""

import argparse
import importlib
import importlib.metadata
import math
import pathlib
import platform
import sys

import numpy as np

VERSION = "1"
ROOT = pathlib.Path(__file__).resolve().parents[2]
mp = importlib.import_module("mpmath")
sys.path.insert(0, str(ROOT / "tools/oracle"))
float_mirror = importlib.import_module("mirror")
FUNCTIONS = ("uncertainty_contributions", "contribution_shares", "relative_uncertainty_power_model")


Args = tuple[list[float], list[float], list[float]]
Typ = type[np.float32] | type[np.float64]


def generate(date: str, typ: Typ) -> None:
    """Write both precisions, including named validation and range errors."""
    info = np.finfo("float32" if typ == np.float32 else "float64")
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
             f"# sympy {sympy_version}; scipy {importlib.metadata.version("scipy")} (unused)",
             "# O defining formulas; X float64 hypot; k = max(8, ceil(mirror error/eps/scale)+4)",
             "# scale = |O|; bound k eps scale per output; errors checked by name",
             "function\tvariant\tc\tx\tu\toutlen\terror\to\tscale\tk\txref"]


    for fn in FUNCTIONS:
        for i, (c0, x0, u0) in enumerate(cases):
            data = ([float(typ(v)) for v in c0], [float(typ(v)) for v in x0],
                    [float(typ(v)) for v in u0])
            emit(fn, f"case{i}", data, len(c0), typ=typ, lines=lines)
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
        errors += [([float(info.max)], [1.0], [2.0], 1, "NoValue")]
        for i, (c, x, u, size, error) in enumerate(errors):
            emit(fn, f"error{i}", (c, x, u), size, error, typ=typ, lines=lines)
        emit(fn, "zero", ([1.0], [1.0], [0.0]), 1,
             "NoValue" if fn == FUNCTIONS[1] else "-", typ=typ, lines=lines)
    path = ROOT / "tests/data" / f"contributions{'_f32' if typ == np.float32 else ''}.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def emit(fn: str, variant: str, data: Args, outlen: int, error: str = "-",
         *, typ: Typ, lines: list[str]) -> None:
    """Append a reference row using independent formulas and the shared float mirror."""
    info = np.finfo("float32" if typ == np.float32 else "float64")
    c, x, u = data
    args = [",".join(repr(v) for v in a) or "-" for a in (c, x, u)]
    fields = [fn, variant, *args, str(outlen), error]
    if error == "-":
        a = [abs(mp.mpf(ci) * mp.mpf(ui)) for ci, ui in zip(c, u, strict=True)]
        variance = sum(ai**2 for ai in a)
        o = ([mp.sqrt(sum((ai / mp.mpf(xi)) ** 2
                         for ai, xi in zip(a, x, strict=True)))] if fn == FUNCTIONS[2]
             else [mp.sqrt(variance), *([ai**2 / variance for ai in a]
                                      if fn == FUNCTIONS[1] else a)])
        scale = [abs(v) for v in o]
        terms = np.abs(np.array(c, dtype=typ)) * np.array(u, dtype=typ)
        if fn == FUNCTIONS[2]:
            terms = terms / np.abs(np.array(x, dtype=typ))
        m = max(terms)
        scaled = (terms / m) ** typ(2) if m else terms
        total = sum(scaled, typ(0))
        norm = float_mirror.combined(terms, np.ones(len(terms)), typ)
        mirror = [float(norm)]
        if fn != FUNCTIONS[2]:
            mirror.extend(float(v) for v in (scaled / total if fn == FUNCTIONS[1] else terms))
        independent = np.abs(np.array(c, dtype=np.float64)) * np.array(u, dtype=np.float64)
        if fn == FUNCTIONS[2]:
            independent /= np.abs(np.array(x, dtype=np.float64))
        xnorm = np.hypot.reduce(independent)
        xref = [float(xnorm)]
        if fn != FUNCTIONS[2]:
            xref.extend(float(v) for v in ((independent / xnorm) ** 2
                                          if fn == FUNCTIONS[1] else independent))
        eps = mp.mpf(float(info.eps))
        k = max([8, *(math.ceil(float(abs(mp.mpf(v) - r) / (eps * s))) + 4
                     for v, r, s in zip(mirror, o, scale, strict=True) if s)])
        assert k <= 32
        fields += [",".join(mp.nstr(v, 65) for v in o),
                   ",".join(mp.nstr(v, 65) for v in scale), str(k),
                   ",".join(repr(v) for v in xref)]
    else:
        fields += ["-", "-", "-", "-"]
    lines.append("\t".join(fields))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        for typ in (np.float64, np.float32):
            generate(date, typ)
