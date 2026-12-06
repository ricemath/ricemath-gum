"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The inputs are chosen inside the main range, near the ends of each range_note and on each side of a
regime change. Every input is rounded to float32 first, so the same row serves f32 and f64. The
oracle is route O of tools/oracle/formulas.py (mpmath, 60 digits). With `--upstream-src PATH` the
script tries to import scipy from PATH (route X); a missing package gives `-`.
"""

from __future__ import annotations

import argparse
import importlib
import struct
import sys
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Sequence

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

fm = importlib.import_module("formulas")

INF = float("inf")

# function: list of inputs. Inputs are given as decimals; they are rounded to float32.
POINTS = {
    "normal_cdf": [(0.3171,), (-2.7183,), (5.4321,), (-8.1234,), (1.0e-6,)],
    "normal_quantile": [
        (0.3217,),
        (0.0123,),
        (1.0e-7,),
        (0.9871,),
        (0.5000001,),
        (0.4999999,),
    ],
    "student_t_cdf": [
        (0.731, 4.5),
        (-2.37, 11.3),
        (1.9, 0.7),
        (3.3, 100000.5),
        (-0.05, 2.5),
        (40.5, 1.5),
    ],
    "student_t_quantile": [
        (0.8123, 3.7),
        (0.0217, 29.5),
        (0.9, 0.6),
        (0.3, 1000000.5),
        (0.5000001, 7.3),
    ],
    "coverage_factor": [
        (0.9545, 5.5),
        (0.99, 17.3),
        (0.6827, 2.2),
        (0.9123, INF),
        (0.9973, 1000.5),
    ],
    "coverage_probability": [
        (1.37, 6.5),
        (2.31, 24.7),
        (0.0123, 3.3),
        (5.7, 2.4),
        (2.4137, INF),
    ],
    "expanded_uncertainty": [
        (0.0371, 0.9731, 8.5),
        (12.5, 0.9, 3.3),
        (0.001, 0.99, 60.5),
        (470.0, 0.95, INF),
    ],
    "type_b_degrees_of_freedom": [(0.13,), (0.31,), (0.0713,), (0.4321,), (0.9,)],
}

ORACLES = {
    "normal_cdf": lambda a: fm.ncdf(a[0]),
    "normal_quantile": lambda a: fm.nquantile(a[0]),
    "student_t_cdf": lambda a: fm.tcdf(a[0], a[1]),
    "student_t_quantile": lambda a: fm.tquantile(a[0], a[1]),
    "coverage_factor": lambda a: fm.coverage_factor(a[0], a[1]),
    "coverage_probability": lambda a: fm.coverage_probability(a[0], a[1]),
    "expanded_uncertainty": lambda a: a[0] * fm.coverage_factor(a[1], a[2]),
    "type_b_degrees_of_freedom": lambda a: 1 / (2 * a[0] ** 2),
}


def f32(x: float) -> float:
    """Round x to the nearest float32."""
    try:
        return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return x


def oracle(name: str, a: Sequence[float | mp.mpf]) -> mp.mpf:
    """Oracle value of one function at the arguments a."""
    return ORACLES[name]([mp.mpf(v) for v in a])


def scale(name: str, a: list[float], o: mp.mpf) -> mp.mpf:
    """|o| + sum |a_i do/da_i| (the rounding of each argument), as in the fixture header."""
    s = abs(o)
    for i, v in enumerate(a):
        if v in {INF, 0}:
            continue

        def g(x: mp.mpf, i: int = i) -> mp.mpf:
            b = [mp.mpf(w) for w in a]
            b[i] = x
            return oracle(name, b)

        s += abs(mp.mpf(v) * mp.diff(g, mp.mpf(v)))
    return s


def fixture_keys() -> set[tuple[str, tuple[float, ...]]]:
    """Set of (function, args) of tests/fixtures/, as float64 and as float32."""
    keys = set()
    for fn in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / fn).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            if len(f) < 4 or f[3] == "-":
                continue
            args = [float(v) for v in f[3].split(",")]
            keys.add((f[0], tuple(args)))
            keys.add((f[0], tuple(f32(v) for v in args)))
    return keys


def upstream(src: str | None, name: str, a: list[float]) -> str:
    """Upstream value as text, or `-` when there is none."""
    if src is None:
        return "-"
    sys.path.insert(0, src)
    try:
        stats = importlib.import_module("scipy.stats")
    except ImportError:
        return "-"
    funcs = {"normal_cdf": stats.norm.cdf, "normal_quantile": stats.norm.ppf}
    if name not in funcs:
        return "-"
    return repr(float(funcs[name](a[0])))


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ns = ap.parse_args()
    mp.mp.dps = 60
    keys = fixture_keys()
    out = []
    version = "none"
    if ns.upstream_src:
        try:
            sys.path.insert(0, ns.upstream_src)
            scipy = importlib.import_module("scipy")

            version = scipy.__version__
        except ImportError:
            version = "none"
    today = datetime.now(tz=UTC).date().isoformat()
    out.append(
        f"# generator: tools/sverif/fresh_points.py {today} "
        f"mpmath {mp.__version__} upstream {version}"
    )
    out.append(
        "# columns: function; args (float32-exact decimals); oracle (17 digits); "
        "scale (unit eps); upstream or '-'"
    )
    for name, rows in POINTS.items():
        for raw in rows:
            a = [f32(v) for v in raw]
            if (name, tuple(a)) in keys:
                msg = f"input of {name} is in the fixtures: {a}"
                raise SystemExit(msg)
            o = oracle(name, a)
            sc = scale(name, a, o)
            args = ",".join(repr(v) for v in a)
            row = [name, args, mp.nstr(o, 17), mp.nstr(sc, 17)]
            row.append(upstream(ns.upstream_src, name, a))
            out.append("\t".join(row))
    target = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
