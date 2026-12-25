# Copyright (c) 2026 Kevin J. Rice
"""Replay the native reference through Python, preserving bits and C error details.

The reference stores f32 results widened to f64. Random states occupy raw u64
slots, even when their words encode NaNs. Helpers are reusable by thread tests.
"""

from __future__ import annotations

import importlib
import os
import re
import struct
from dataclasses import dataclass, replace
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pyrmathgum as g
import pytest
from pyrmathgum import _errors, _functions

from .test_part1 import product

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator
    from types import ModuleType

# Reference order: name, integer slot positions, C parameters (lengths/contexts count).
# The callable is resolved once for each precision, without using binding internals.
SIGNATURES = (
    ("normal_cdf", (), "z"),
    ("normal_quantile", (), "p"),
    ("student_t_cdf", (), "t nu"),
    ("student_t_quantile", (), "p nu"),
    ("coverage_factor", (), "p nu"),
    ("expanded_uncertainty", (), "u_c p nu"),
    ("coverage_probability", (), "k nu"),
    ("type_b_degrees_of_freedom", (), "relative_uncertainty"),
    ("combined_standard_uncertainty", (0,), "c _ u _"),
    ("combined_standard_uncertainty_correlated", (0,), "c _ u _ r _"),
    ("combined_standard_uncertainty_covariance", (0,), "c _ v _"),
    ("effective_degrees_of_freedom", (0,), "c _ u _ nu _"),
    ("uniform_open", (0,), "bits"),
    ("mc_summary", (), "values _ p"),
    ("sample", (0, 4), "distribution rng _"),
    ("monte_carlo_fixed", (0, 2, 3, 4), "model _ inputs _ rng _ p x _ values _"),
    (
        "monte_carlo_adaptive",
        (0, 2, 3, 4, 5),
        "model _ inputs _ rng _ p significant_digits x _ values _",
    ),
    ("uncertainty_budget", (0,), "model _ x _ u _ nu _ r _ p c _"),
    ("sensitivity_coefficients", (0,), "model _ x _ c _"),
    ("mixed_derivatives", (0, 1, 2), "model _ x _ i j"),
    ("second_order_standard_uncertainty", (0, 1), "model _ x _ u _"),
    ("uncertainty_contributions", (0,), "c _ u _ out _"),
    ("contribution_shares", (0,), "c _ u _ out _"),
    ("relative_uncertainty_power_model", (0,), "p _ x _ u _"),
    ("output_covariance", (0, 1), "c _ m v _ out _"),
    ("output_correlation", (0,), "u_y _ m out _"),
    ("coverage_factor_trapezoidal", (), "p beta"),
    ("coverage_probability_trapezoidal", (), "k beta"),
    ("coverage_factor_arcsine", (), "p"),
    ("coverage_region_probability", (1,), "k m"),
    ("coverage_region_factor", (1,), "p m"),
    ("monte_carlo_fixed_correlated", (0, 2, 3, 4), "model _ mean _ v _ rng _ p work _ values _"),
    ("type_a_evaluation", (), "values _"),
    ("type_a_covariance_of_means", (0,), "x _ y _"),
    ("type_a_correlation", (0,), "x _ y _"),
    ("gum_validation", (5,), "y u_expanded low high u_mc significant_digits"),
    ("mc_multivariate_summary", (0,), "values _ m estimate _ covariance _"),
    ("mc_coverage_region_factor", (0,), "values _ m estimate _ covariance _ p work _"),
    ("type_b_rectangular", (), "half_width"),
    ("type_b_triangular", (), "half_width"),
    ("type_b_arcsine", (), "half_width"),
    ("type_b_trapezoidal", (), "half_width beta"),
    ("type_b_curvilinear_trapezoidal", (), "half_width d"),
)
TABLE: dict[str, tuple[Callable, Callable, tuple[int, ...], list[str]]] = {
    name: (getattr(g, name), getattr(g, name + "_f32"), integers, parameters.split())
    for name, integers, parameters in SIGNATURES
}
NAMES = tuple(TABLE)
DUAL_WIDTH = 2
SQUARE_MODEL = 2
MAX_DIFFERENCES = 10
MASK = (1 << 64) - 1
POWERS = ((0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2), (3, 0), (2, 1), (1, 2), (0, 3))


@dataclass(frozen=True)
class Row:
    """One decoded native call; arguments remain immutable for repeated replay."""

    precision: str
    name: str
    label: str
    arguments: tuple[float | int, ...]
    expected: tuple[str, ...]
    status: int
    field: str


def decode_line(line: str) -> Row:
    """Decode one R record, preserving random words before converting any float."""
    tag, precision, number, label, arguments, expected, status, field = line.split("\t")
    if tag != "R" or precision not in {"f64", "f32"}:
        pytest.fail("invalid record tag or precision")
    name = NAMES[int(number)]
    integers = TABLE[name][2]
    raw = {0} if name == "uniform_open" else {4} if name == "sample" else set()
    if name.startswith("monte_carlo_"):
        raw.add(2)
    values = []
    for i, word in enumerate(arguments.split(",") if arguments != "-" else []):
        if not re.fullmatch("[0-9a-f]{16}", word):
            pytest.fail(f"invalid input word: {word}")
        value = int(word, 16) if i in raw else struct.unpack("<d", bytes.fromhex(word)[::-1])[0]
        values.append(int(value) if i in integers else value)
    return Row(
        precision,
        name,
        label,
        tuple(values),
        tuple(expected.split(",")) if expected != "-" else (),
        int(status),
        field,
    )


def load_rows() -> tuple[list[Row], int]:
    """Require the gate's reference path and its terminal count; never skip replay."""
    path = os.environ.get("RICEMATH_GUM_RESULTS")
    if not path:
        pytest.fail("RICEMATH_GUM_RESULTS must name the native fixture_results.tsv")
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    if not lines or not re.fullmatch(r"END \d+", lines[-1]):
        pytest.fail("missing END count")
    return [decode_line(line) for line in lines[:-1]], int(lines[-1].split()[1])


def random_source(seed: int) -> Iterator[int]:
    """Yield call-local SplitMix64 words from the reference's state word."""
    while True:
        seed = (seed + 0x9E3779B97F4A7C15) & MASK
        z = ((seed ^ (seed >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        yield z ^ (z >> 31)


def model_callback(kind: int, width: int, precision: str) -> Callable:
    """Evaluate the reference's sum, product or sum of squares in the caller's type."""

    def rounded(value: float) -> float:
        return struct.unpack("<f", struct.pack("<f", value))[0] if precision == "f32" else value

    def evaluate(values: list[float]) -> float | tuple[float, list[float]]:
        out = [float(kind == 1)] + [0.0] * (width - 1)
        for start in range(0, len(values), width):
            value = values[start : start + width]
            if kind in {1, SQUARE_MODEL}:
                left = out if kind == 1 else value
                if width == 1:
                    term = [rounded(left[0] * value[0])]
                elif width == DUAL_WIDTH:
                    scalar, derivative = product([left[0], left[1], value[0], value[1]])
                    term = [
                        rounded(scalar),
                        rounded(rounded(left[1] * value[0]) + rounded(left[0] * value[1]))
                        if precision == "f32"
                        else derivative[0],
                    ]
                else:
                    term = [0.0] * width
                    for i, (s, t) in enumerate(POWERS):
                        for j, (u, v) in enumerate(POWERS):
                            if (s + u, t + v) in POWERS:
                                k = POWERS.index((s + u, t + v))
                                term[k] = rounded(term[k] + rounded(left[i] * value[j]))
            else:
                term = value
            out = term if kind == 1 else [rounded(a + b) for a, b in zip(out, term, strict=True)]
        return out[0] if width == 1 else (out[0], out[1:])

    return evaluate


def counted(values: list) -> list:
    """Consume a length-prefixed slice from the numbered call layout."""
    n = int(values.pop(0))
    result, values[:n] = values[:n], []
    return result


def slice_arguments(row: Row) -> tuple[list, list, bool]:
    """Adapt the numbered slice layouts and allocate each call's output buffers."""
    a, name = list(row.arguments), row.name
    if name in {"output_covariance", "output_correlation"}:
        m = int(a.pop(0))
        c = counted(a) if name == "output_covariance" else a.copy()
        out = [0.0] * (m * m)
        return ([c, m, a, out] if name == "output_covariance" else [c, m, out]), out, True
    if name in {"mc_multivariate_summary", "mc_coverage_region_factor"}:
        m = int(a.pop(0))
        if name == "mc_multivariate_summary":
            estimate, covariance = [0.0] * m, [0.0] * (m * m)
            return [a, m, estimate, covariance], estimate + covariance, True
        p, estimate, covariance = a.pop(0), counted(a), counted(a)
        return (
            [a, m, estimate, covariance, p, [0.0] * (m * m + (len(a) // m if m else 0))],
            [],
            False,
        )
    first = counted(a)
    if name in {
        "effective_degrees_of_freedom",
        "relative_uncertainty_power_model",
        "combined_standard_uncertainty_correlated",
    }:
        return [first, counted(a), a], [], False
    if name in {"uncertainty_contributions", "contribution_shares"}:
        out = [0.0] * len(first)
        return [first, a, out], out, False
    return [first, a], [], False


def call_arguments(row: Row) -> tuple[list, list, bool]:
    """Convert the numbered ABI layout to Python arguments and caller-owned outputs."""
    a, name = list(row.arguments), row.name
    if name in {"sample", "uniform_open", "mc_summary", "type_a_evaluation"}:
        layouts = {
            "sample": lambda: [
                g.Distribution(g.DistributionKind(int(a[0])), *a[1:4]),
                random_source(int(a[4])).__next__,
            ],
            "uniform_open": lambda: a,
            "mc_summary": lambda: [a[1:], a[0]],
            "type_a_evaluation": lambda: [a],
        }
        return layouts[name](), [], False
    if name.startswith(
        ("combined_", "output_", "mc_multi", "mc_coverage_", "contribution_"),
    ) or name in {
        "effective_degrees_of_freedom",
        "relative_uncertainty_power_model",
        "uncertainty_contributions",
        "type_a_covariance_of_means",
        "type_a_correlation",
    }:
        return slice_arguments(row)
    if not (
        name.startswith("monte_carlo_")
        or name
        in {
            "sensitivity_coefficients",
            "mixed_derivatives",
            "second_order_standard_uncertainty",
            "uncertainty_budget",
        }
    ):
        return a, [], False
    kind = int(a.pop(0))
    width = 2 if name in {"sensitivity_coefficients", "uncertainty_budget"} else 10
    model = model_callback(kind, 1 if name.startswith("monte_carlo_") else width, row.precision)
    if not name.startswith("monte_carlo_"):
        out = [0.0] * len(a) if name == "sensitivity_coefficients" else []
        if name == "sensitivity_coefficients":
            args = [model, a, out]
        elif name == "mixed_derivatives":
            i, j = a.pop(0), a.pop(0)
            args = [model, a, i, j]
        elif name == "second_order_standard_uncertainty":
            args = [model, counted(a), a]
        else:
            p, x, u, nu = a.pop(0), counted(a), counted(a), counted(a)
            out = [0.0] * len(x)
            args = [model, x, u, nu, a, p, [], out]
        return args, out, False
    p, seed, n = a.pop(0), int(a.pop(0)), int(a.pop(0))
    rng, values = random_source(seed).__next__, [0.0] * n
    if name == "monte_carlo_fixed_correlated":
        mean = counted(a)
        return [model, mean, a, rng, p, [0.0] * (len(mean) ** 2 + 2 * len(mean)), values], [], False
    digits = [a.pop(0)] if name == "monte_carlo_adaptive" else []
    n = int(a.pop(0))
    inputs = [
        g.Distribution(g.DistributionKind(int(a[i])), *a[i + 1 : i + 4]) for i in range(0, 4 * n, 4)
    ]
    return [model, inputs, rng, p, *digits, [0.0] * n, values], [], False


BACKENDS = ("ctypes", "pyo3")


def native_pyo3() -> ModuleType:
    """Return the pyo3 module: the installed one, else the gate build in RICEMATH_GUM_PYO3_DIR."""
    installed = vars(g).get("_native_pyo3")  # the import switch of the package
    if installed is not None:
        return installed
    folder = os.environ.get("RICEMATH_GUM_PYO3_DIR")
    if not folder:
        pytest.fail("pyrmathgum._native_pyo3 is not installed and RICEMATH_GUM_PYO3_DIR is not set")
    if folder not in g.__path__:
        g.__path__.append(folder)
    return importlib.import_module("pyrmathgum._native_pyo3")


def backend_table(backend: str) -> tuple[dict[str, Callable], tuple[type[g.GumError], ...], int]:
    """Return the callables of one backend, its error classes and its count of pyo3 callables.

    The pyo3 backend takes each function that the pyo3 module has, and the ctypes function for
    the others, as `import pyrmathgum` does when the module is present.
    """
    ctypes_layer = dict(_functions.FUNCTIONS)
    classes: set[type[g.GumError]] = {g.GumError, cast("type[g.GumError]", _errors.GumError)}
    if backend == "ctypes":
        return ctypes_layer, tuple(classes), 0
    native = native_pyo3()
    names = [name for name in ctypes_layer if callable(getattr(native, name, None))]
    classes.add(native.GumError)
    return (
        ctypes_layer | {name: getattr(native, name) for name in names},
        tuple(classes),
        len(names),
    )


def compare_call(
    row: Row,
    backend: tuple[dict[str, Callable], tuple[type[g.GumError], ...], int] | None = None,
) -> str | None:
    """Replay one call; return a diagnostic on differing bits, status, kind or field."""
    args, output, only_output = call_arguments(row)
    code, field, kind, words = 0, "-", 0, ()
    if backend is None:
        double, single, _, _ = TABLE[row.name]
        functions, errors = {row.name: double, row.name + "_f32": single}, (g.GumError,)
    else:
        functions, errors, _ = backend
    try:
        result = functions[row.name + ("_f32" if row.precision == "f32" else "")](*args)
    except errors as error:
        code, field, kind = error.status, error.name or "-", error.kind
    else:
        values = list(result) if isinstance(result, tuple) else [result]
        if row.name == "mixed_derivatives":
            values = values[:6]  # The numbered ABI exposes the first six derivatives.
        if row.name == "mc_multivariate_summary":
            output = args[2] + args[3]
        values = output if only_output else values + output
        words = tuple(struct.pack("<d", float(value))[::-1].hex() for value in values)
    names = TABLE[row.name][3]
    reference_field = row.field
    if reference_field in {
        "kind",
        "mean",
        "standard_deviation",
        "lower",
        "mode",
        "upper",
        "scale",
        "degrees_of_freedom",
    }:
        reference_field = next(
            (name for name in names if name in {"distribution", "inputs"}),
            reference_field,
        )
    status = row.status
    if status & 255 == 1:
        status = 1 + 256 * (names.index(reference_field) + 1) if reference_field in names else 1
    expected = (status, row.field, row.status & 255, row.expected)
    found = (code, field, kind, words)
    return (
        f"{row.precision} {row.name} {row.label}: {found} != {expected}"
        if found != expected
        else None
    )


@pytest.mark.parametrize("name", BACKENDS)
def test_fixture_rows_replay(name: str) -> None:
    """Given native rows, when a backend replays every row, then bits and errors agree.

    Each row is an f64 or an f32 call; both precisions run through each backend.
    """
    rows, _ = load_rows()
    backend = backend_table(name)
    if name == "pyo3" and not backend[2]:
        pytest.fail("the pyo3 module serves no function")
    differences = []
    count = 0
    for row in rows:
        difference = compare_call(row, backend)
        if difference:
            count += 1
            if len(differences) < MAX_DIFFERENCES:
                differences.append(difference)
    if count:
        pytest.fail(f"{count} replay differences:\n" + "\n".join(differences))

    # A damaged reference must be detected as well.
    success = next(row for row in rows if not row.status and row.expected)
    error = next(row for row in rows if row.status)
    wrong_bits = f"{int(success.expected[0], 16) ^ 1:016x}"
    altered = (
        replace(success, expected=(wrong_bits, *success.expected[1:])),
        replace(success, status=2),
        replace(error, status=3),
        replace(error, field="wrong_field"),
    )
    for row in altered:
        if compare_call(row, backend) is None:
            pytest.fail(f"comparison missed altered reference: {row}")


def test_every_function_covered(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given the reference, when decoded, then its functions and END count are covered."""
    rows, end = load_rows()
    if len(rows) != end:
        pytest.fail(f"R count {len(rows)} differs from END {end}")
    source = Path(__file__).resolve().parents[2] / "wasm/src/lib.rs"
    catalog = (
        source.read_text(encoding="utf-8").split("pub const FUNCTION_NAMES:")[1].split("];", 1)[0]
    )
    names = re.findall(r'c"([a-z_0-9]+)"', catalog)
    # The WebAssembly table has the numbered ABI first; the conformity and comparison
    # functions follow it and are not in the numbered ABI of the C library.
    if tuple(names[: len(NAMES)]) != NAMES:
        pytest.fail("function table differs from numbered ABI")
    # Budget fixtures use models outside the numbered ABI's built-in set.
    for precision in ("f64", "f32"):
        seen = {row.name for row in rows if row.precision == precision}
        if seen != set(TABLE) - {"uncertainty_budget"}:
            pytest.fail(f"{precision}: missing fixture functions {set(TABLE) - seen}")

    monkeypatch.delenv("RICEMATH_GUM_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_GUM_RESULTS"):
        load_rows()
