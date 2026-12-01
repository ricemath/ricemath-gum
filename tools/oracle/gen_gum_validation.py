"""gen_gum_validation.py: write tests/data/gum_validation.tsv and gum_validation_f32.tsv.

Route O is exact decimal arithmetic on the exact values of the inputs in the type. Route X is
numpy in float64. The float mirror (numpy in the type) only sets the bound k of each row.

Usage: python -I tools/oracle/gen_gum_validation.py --date YYYY-MM-DD
"""

import argparse
import decimal
import math
import pathlib

import mpmath
import numpy as np

OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data"
# Offsets of (low, high) from y -+ U in units of delta: |offset| below 1 passes that side.
SIDES = [(0.5, -0.5), (2.0, 0.5), (-0.5, -2.0), (-2.0, 2.0), (0.5, 0.5), (0.5, 2.0)]
CASES = [(u, n) for u in (0.000999, 0.001, 0.0012, 9.95, 0.0999, 99.96) for n in (1, 2, 3)]
GOOD = (1.0, 0.5, 0.0, 2.0, 0.1, 2)
ERRORS = [("y", 0, math.nan), ("u_expanded", 1, -0.5), ("low", 2, math.inf), ("high", 3, -1.0),
          ("u_mc", 4, 0.0), ("u_mc", 4, math.inf), ("significant_digits", 5, 0),
          ("significant_digits", 5, 7)]


def delta_exact(u: float, digits: int) -> decimal.Decimal:
    """Half of the last decimal place of u written with that many significant digits."""
    rounded = decimal.Context(prec=digits).plus(decimal.Decimal(u))
    return decimal.Decimal(5).scaleb(rounded.adjusted() - digits)


def route_o(args: list) -> dict:
    """Return the exact fields."""
    y, big_u, low, high = (decimal.Decimal(a) for a in args[:4])
    delta = delta_exact(args[4], args[5])
    d_low, d_high = abs(y - big_u - low), abs(y + big_u - high)
    return {"d_low": d_low, "d_high": d_high, "delta": delta,
            "passed": int(d_low <= delta and d_high <= delta)}


def numpy_fields(args: list, kind: type) -> dict:
    """Return the fields computed by numpy in the type `kind`."""
    y, big_u, low, high, u = (kind(a) for a in args[:5])
    text = np.format_float_scientific(np.float64(u), precision=args[5] - 1, unique=False)
    delta = kind(0.5 * 10.0 ** (int(text.split("e")[1]) - args[5] + 1))
    d_low, d_high = np.abs(y - big_u - low), np.abs(y + big_u - high)
    return {"d_low": d_low, "d_high": d_high, "delta": delta,
            "passed": int(d_low <= delta and d_high <= delta)}


def rows(kind: type) -> list[str]:
    """Return the rows of one type."""
    eps = float(np.finfo(kind).eps)
    out = []
    for i, (u_mc, digits) in enumerate(CASES):
        a, b = SIDES[i % len(SIDES)]
        y, big_u, u = (float(kind(f * u_mc)) for f in (5.0, 2.0, 1.0))
        delta = float(delta_exact(u, digits))
        args = [y, big_u, float(kind(y - big_u - a * delta)),
                float(kind(y + big_u + b * delta)), u, digits]
        exact, mirror = route_o(args), numpy_fields(args, kind)
        other = numpy_fields(args, np.float64)
        if not exact["passed"] == mirror["passed"] == other["passed"]:
            msg = f"case {args}: a float decision differs from the exact decision"
            raise ValueError(msg)
        for field, value in exact.items():
            scale, k = 1.0, 0
            if field != "passed":
                scale = float(value) if field == "delta" else max(abs(v) for v in args[:4])
                error = abs(decimal.Decimal(float(mirror[field])) - value)
                k = 16
                while k < 4 * float(error) / (eps * scale):
                    k *= 2
            out.append("\t".join(["gum_validation", field, ",".join(map(repr, args)), "-",
                                  repr(float(value)), repr(scale), str(k),
                                  repr(float(other[field]))]))
    for name, index, bad in ERRORS:
        args = list(GOOD)
        args[index] = bad
        out.append("\t".join(["gum_validation", "-", ",".join(map(repr, args)), name,
                              "-", "-", "-", "-"]))
    return out


def main() -> None:
    """Write both data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    decimal.setcontext(decimal.Context(prec=1200))  # route O differences stay exact
    OUT.mkdir(exist_ok=True)
    for kind, name in ((np.float64, "gum_validation.tsv"), (np.float32, "gum_validation_f32.tsv")):
        header = [
            f"# made by tools/oracle/gen_gum_validation.py; do not edit; date {date}",
            f"# mpmath {mpmath.__version__}, numpy {np.__version__}",
            "# bound |y - o| <= k eps scale; k = least power of 2 >= 4x float mirror error, >= 16",
            "# k = 0: equality (flag)",
            "# function\tfield\targs\terror\to\tscale\tk\tx",
        ]
        (OUT / name).write_text("\n".join(header + rows(kind)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
