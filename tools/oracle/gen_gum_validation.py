"""Generate GUM validation data: exact-decimal O, numpy float64 X, typed mirror bounds."""
import argparse
import decimal
import math
import pathlib
from importlib.metadata import version

import numpy as np

OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
SIDES = [(0.5, -0.5), (2.0, 0.5), (-0.5, -2.0), (-2.0, 2.0), (0.5, 0.5), (0.5, 2.0)]
CASES = [(u, n) for u in (0.000999, 0.001, 0.0012, 9.95) for n in (1, 2, 3)]
CASES += [(u, n) for u in (0.0999, 99.96) for n in (1, 3)]
ERRORS = [("y", 0, math.nan), ("u_expanded", 1, -0.5), ("low", 2, math.inf), ("high", 3, -1.0),
          ("u_mc", 4, 0.0), ("u_mc", 4, math.inf), ("significant_digits", 5, 0),
          ("significant_digits", 5, 7)]


def delta_exact(u: float, digits: int) -> decimal.Decimal:
    """Half the last decimal place after rounding the exact input to significant digits."""
    rounded = decimal.Context(prec=digits).plus(decimal.Decimal(u))
    return decimal.Decimal(5).scaleb(rounded.adjusted() - digits)


def fields(args: list, kind: type | None = None) -> dict:
    """Compute exact decimal fields (O), or independent numpy fields (X and mirror)."""
    y, big_u, low, high, u, digits = args
    if kind is None:
        y, big_u, low, high = map(decimal.Decimal, args[:4])
        delta = delta_exact(u, digits)
    else:
        y, big_u, low, high, u = map(kind, args[:5])
        text = np.format_float_scientific(np.float64(u), precision=digits - 1, unique=False)
        delta = kind(0.5 * 10.0 ** (int(text.split("e")[1]) - digits + 1))
    d_low, d_high = abs(y - big_u - low), abs(y + big_u - high)
    return {"d_low": d_low, "d_high": d_high, "delta": delta,
            "passed": int(d_low <= delta and d_high <= delta)}


def rows(kind: type) -> list[str]:
    """Generate every field and error for the requested float type."""
    out = []
    for i, (u_mc, digits) in enumerate(CASES):
        a, b = SIDES[i % len(SIDES)]
        y, big_u, u = (float(kind(f * u_mc)) for f in (5.0, 2.0, 1.0))
        delta = float(delta_exact(u, digits))
        args = [y, big_u, float(kind(y - big_u - a * delta)),
                float(kind(y + big_u + b * delta)), u, digits]
        exact, mirror, other = fields(args), fields(args, kind), fields(args, np.float64)
        if not exact["passed"] == mirror["passed"] == other["passed"]:
            raise ValueError(args)
        for field, value in exact.items():
            scale, k = 1.0, 0
            if field != "passed":
                scale = float(value) if field == "delta" else max(abs(v) for v in args[:4])
                error = abs(decimal.Decimal(float(mirror[field])) - value)
                ratio = 4 * float(error) / (float(np.finfo(kind).eps) * scale)
                k = 2 ** max(4, math.ceil(math.log2(max(1.0, ratio))))
            out.append("\t".join(map(str, ["gum_validation", field, ",".join(map(repr, args)),
                                          "-", float(value), scale, k, float(other[field]) ])))
    for name, index, bad in ERRORS:
        args = [1.0, 0.5, 0.0, 2.0, 0.1, 2]
        args[index] = bad
        out.append("\t".join(["gum_validation", "-", ",".join(map(repr, args)), name] + ["-"] * 4))
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    decimal.setcontext(decimal.Context(prec=1200))  # Exact differences even for subnormal inputs.
    for kind, name in ((np.float64, "gum_validation.tsv"), (np.float32, "gum_validation_f32.tsv")):
        header = [f"# made by tools/oracle/gen_gum_validation.py; do not edit; date {date}",
                  f"# mpmath {version('mpmath')}, numpy {np.__version__}",
                  "# bound |y-o| <= k eps scale; k = least power of 2 >= 4x mirror error, >= 16; "
                  "flag: k=0 equality; columns: function field args error o scale k x"]
        (OUT / name).write_text("\n".join(header + rows(kind)) + "\n", encoding="utf-8")
