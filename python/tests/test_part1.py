# Copyright (c) 2026 Kevin J. Rice
"""Tests of the ctypes package over the C library.

Expected bit patterns are from one run of the Rust functions through the C library, written as
hex: f64 as the integer of `struct.pack("<d", v)`, f32 as that of `struct.pack("<f", v)`.
A function that fills an output list adds the list to the result.
"""

from __future__ import annotations

import ast
import copy
import inspect
import multiprocessing
import re
import struct
from pathlib import Path

import pytest
import ricemath_gum as g

EXIT_NOT_FOUND = 7
ROOT = Path(__file__).resolve().parents[2]
Kind = g.DistributionKind
UNIT = g.Distribution(Kind.NORMAL, 0.0, 1.0)
RECT = g.Distribution(Kind.RECTANGULAR, 1.0, 3.0)
BAD = g.Distribution(Kind.NORMAL, 0.0, -1.0)
FILLS = ("output_covariance", "output_correlation")


def first(x: list[float]) -> tuple[float, list[float]]:
    """Return the constant coefficient and the others, as the identity on the first input."""
    return x[0], x[1:10] if len(x) % 10 == 0 else x[1:2]


def product(x: list[float]) -> tuple[float, list[float]]:
    """Return the product of two dual numbers (value, derivative) pairs."""
    return x[0] * x[2], [x[0] * x[3] + x[1] * x[2]]


def rng() -> int:
    """Return a fixed random word."""
    return 0x8000000000000000


def rng2() -> int:
    """Return another fixed random word."""
    return 0x2000000000000000


def word(value: object, *, single: bool) -> str:
    """Return the bit pattern of a float as hex, or an integer as text."""
    if not isinstance(value, float):
        return str(value)
    packed = struct.pack("<f" if single else "<d", value)
    return f"{int.from_bytes(packed, 'little'):x}"


def run(name: str, args: tuple[object, ...], *, single: bool) -> str:
    """Call the function and return the words of its result, and of its output list."""
    args = copy.deepcopy(args)
    result = getattr(g, name + ("_f32" if single else ""))(*args)
    values = list(result) if isinstance(result, tuple) else [result]
    values += args[-1] if name in FILLS else []
    return " ".join(word(v, single=single) for v in values)


# name, arguments, f64 words, f32 words: two valid inputs for each function
CASES = (
    ("normal_cdf", (0.5,), "3fe62075e232ac77", "3f3103af"),
    ("normal_cdf", (-1.3,), "3fb8c7eaa3883ae1", "3dc63f57"),
    ("normal_quantile", (0.975,), "3fff5c0331eeff83", "3ffae021"),
    ("normal_quantile", (0.1,), "bff4813c36e26d32", "bfa409e2"),
    (
        "student_t_cdf",
        (
            1.5,
            5.0,
        ),
        "3fece5c5412c8d75",
        "3f672e2a",
    ),
    (
        "student_t_cdf",
        (
            -0.7,
            12.0,
        ),
        "3fcfd356f8eb56ad",
        "3e7e9ab8",
    ),
    (
        "student_t_quantile",
        (
            0.9,
            4.0,
        ),
        "3ff888034d51aecb",
        "3fc44019",
    ),
    (
        "student_t_quantile",
        (
            0.55,
            30.0,
        ),
        "3fc038ad0beb226e",
        "3e01c56a",
    ),
    (
        "coverage_factor",
        (
            0.95,
            10.0,
        ),
        "4001d33a7661d304",
        "400e99d3",
    ),
    (
        "coverage_factor",
        (
            0.99,
            3.0,
        ),
        "40175d175480d3a6",
        "40bae8bf",
    ),
    (
        "expanded_uncertainty",
        (
            0.5,
            0.95,
            10.0,
        ),
        "3ff1d33a7661d304",
        "3f8e99d3",
    ),
    (
        "expanded_uncertainty",
        (
            2.0,
            0.9,
            5.0,
        ),
        "40101ed1ae7a9632",
        "4080f68d",
    ),
    (
        "coverage_probability",
        (
            2.0,
            10.0,
        ),
        "3feda6ce22d7be21",
        "3f6d3671",
    ),
    (
        "coverage_probability",
        (
            1.5,
            4.0,
        ),
        "3fe95810624dd2f2",
        "3f4ac083",
    ),
    (
        "combined_standard_uncertainty",
        (
            [1.0, 2.0],
            [0.1, 0.2],
        ),
        "3fda634bd77fe1a5",
        "3ed31a5f",
    ),
    (
        "combined_standard_uncertainty",
        (
            [0.5, -1.0, 2.0],
            [0.1, 0.2, 0.3],
        ),
        "3fe44d3dc9ce62a2",
        "3f2269ef",
    ),
    (
        "combined_standard_uncertainty_correlated",
        (
            [1.0, 2.0],
            [0.1, 0.2],
            [1.0, 0.5, 0.5, 1.0],
        ),
        "3fdd54178e8830d5",
        "3eeaa0bd",
    ),
    (
        "combined_standard_uncertainty_correlated",
        (
            [1.0, 1.0],
            [0.3, 0.4],
            [1.0, -0.2, -0.2, 1.0],
        ),
        "3fdcc3b130e28a68",
        "3ee61d8a",
    ),
    (
        "combined_standard_uncertainty_covariance",
        (
            [1.0, 2.0],
            [0.01, 0.0, 0.0, 0.04],
        ),
        "3fda634bd77fe1a5",
        "3ed31a5f",
    ),
    (
        "combined_standard_uncertainty_covariance",
        (
            [1.0, -1.0],
            [0.04, 0.01, 0.01, 0.09],
        ),
        "3fd539f5433125c4",
        "3ea9cfaa",
    ),
    ("uniform_open", (0,), "3ca0000000000000", "33800000"),
    ("uniform_open", (9223372036854775808,), "3fe0000000000001", "3f000001"),
    (
        "sample",
        (
            UNIT,
            rng,
        ),
        "bff2d6abe44afc42",
        "bf96b55e",
    ),
    (
        "sample",
        (
            RECT,
            rng2,
        ),
        "3ff4000000000001",
        "3fa00001",
    ),
    (
        "sensitivity_coefficients",
        (
            product,
            [2.0, 3.0],
            [0.0, 0.0],
        ),
        "4018000000000000",
        "40c00000",
    ),
    (
        "sensitivity_coefficients",
        (
            product,
            [1.5, -2.0],
            [0.0, 0.0],
        ),
        "c008000000000000",
        "c0400000",
    ),
    (
        "mixed_derivatives",
        (
            first,
            [1.0, 2.0],
            0,
            1,
        ),
        "3ff0000000000000 3ff0000000000000 0 0 0 0 0 0 0 0",
        "3f800000 3f800000 0 0 0 0 0 0 0 0",
    ),
    (
        "mixed_derivatives",
        (
            first,
            [3.0, 4.0],
            0,
            0,
        ),
        "4008000000000000 3ff0000000000000 3ff0000000000000 0 0 0 0 0 0 0",
        "40400000 3f800000 3f800000 0 0 0 0 0 0 0",
    ),
    (
        "coverage_factor_trapezoidal",
        (
            0.95,
            0.5,
        ),
        "3ffc4419cb3143bf",
        "3fe220ce",
    ),
    (
        "coverage_factor_trapezoidal",
        (
            0.9,
            0.2,
        ),
        "3ffa85ff028a7498",
        "3fd42ff7",
    ),
    (
        "coverage_probability_trapezoidal",
        (
            1.6,
            0.5,
        ),
        "3fece57ca595c02b",
        "3f672be5",
    ),
    (
        "coverage_probability_trapezoidal",
        (
            1.2,
            0.2,
        ),
        "3fe7a740275a61bc",
        "3f3d3a01",
    ),
    ("coverage_factor_arcsine", (0.95,), "3ff68ec3151f6f01", "3fb47618"),
    ("coverage_factor_arcsine", (0.5,), "3ff0000000000000", "3f7fffff"),
    (
        "coverage_region_probability",
        (
            2.0,
            3,
        ),
        "3fe7a215fa1953c5",
        "3f3d10b0",
    ),
    (
        "coverage_region_probability",
        (
            1.5,
            2,
        ),
        "3fe59c726dc42a70",
        "3f2ce394",
    ),
    (
        "coverage_region_factor",
        (
            0.95,
            2,
        ),
        "400394fc4a554b48",
        "401ca7e0",
    ),
    (
        "coverage_region_factor",
        (
            0.9,
            3,
        ),
        "4004009199b6c0d2",
        "4020048e",
    ),
    (
        "output_covariance",
        (
            [1.0, 2.0],
            1,
            [0.01, 0.0, 0.0, 0.04],
            [0.0],
        ),
        "0 3fc5c28f5c28f5c3",
        "0 3e2e147b",
    ),
    (
        "output_covariance",
        (
            [1.0, 2.0, 3.0, 4.0],
            2,
            [0.01, 0.0, 0.0, 0.04],
            [0.0, 0.0, 0.0, 0.0],
        ),
        "0 3fc5c28f5c28f5c3 3fd6666666666667 3fd6666666666667 3fe75c28f5c28f5c",
        "0 3e2e147b 3eb33333 3eb33333 3f3ae147",
    ),
    (
        "output_correlation",
        (
            [0.01, 0.002, 0.002, 0.04],
            2,
            [0.0, 0.0, 0.0, 0.0],
        ),
        "0 3ff0000000000000 3fb9999999999999 3fb9999999999999 3ff0000000000000",
        "0 3f800000 3dccccce 3dccccce 3f800000",
    ),
    (
        "output_correlation",
        (
            [0.09, -0.01, -0.01, 0.04],
            2,
            [0.0, 0.0, 0.0, 0.0],
        ),
        "0 3ff0000000000000 bfc5555555555555 bfc5555555555555 3ff0000000000000",
        "0 3f800000 be2aaaaa be2aaaaa 3f800000",
    ),
    (
        "second_order_standard_uncertainty",
        (
            first,
            [1.0, 2.0],
            [0.1, 0.2],
        ),
        "3fb999999999999a",
        "3dcccccd",
    ),
    (
        "second_order_standard_uncertainty",
        (
            first,
            [3.0, 1.0],
            [0.5, 0.1],
        ),
        "3fe0000000000000",
        "3f000000",
    ),
)
ERRORS = (
    ("normal_quantile", (2.0,), (257, "p", 0)),
    ("student_t_cdf", (1.0, -1.0), (513, "nu", 1)),
    ("coverage_factor", (2.0, 5.0), (257, "p", 0)),
    ("combined_standard_uncertainty", ([1.0], [1.0, 2.0]), (769, "u", 2)),
    ("sensitivity_coefficients", (product, [1.0, 2.0], [0.0]), (1281, "c", 4)),
    ("mixed_derivatives", (first, [1.0, 2.0], 5, 0), (1281, "i", 4)),
    ("sample", (BAD, rng), (257, "standard_deviation", 0)),
    ("second_order_standard_uncertainty", (first, [1.0, 2.0], [0.1]), (1281, "u", 4)),
)


@pytest.mark.parametrize(("name", "args", "f64", "f32"), CASES)
def test_bits_of_the_core(name: str, args: tuple[object, ...], f64: str, f32: str) -> None:
    """Each function and its f32 twin return the bits of the Rust core."""
    if (run(name, args, single=False), run(name, args, single=True)) != (f64, f32):
        pytest.fail(f"{name}{args}: bits differ from the Rust core")


@pytest.mark.parametrize(("name", "args", "want"), ERRORS)
def test_error_of_the_c_code(
    name: str,
    args: tuple[object, ...],
    want: tuple[int, str, int],
) -> None:
    """An error input raises the class with the status, name, reason and position of the call."""
    for suffix in ("", "_f32"):
        with pytest.raises(g.InvalidInputError) as caught:
            getattr(g, name + suffix)(*args)
        error = caught.value
        found = (error.status, error.name, error.position, error.kind_name, bool(error.reason))
        if found != (*want[:1], want[1], want[2], "invalid_input", True) or not isinstance(
            error,
            ValueError,
        ):
            pytest.fail(f"{name}{suffix}: {found}")


def test_stubs_match_the_functions() -> None:
    """Every name of `__all__` is in the stub, with the same parameter names."""
    tree = ast.parse((ROOT / "python/ricemath_gum/__init__.pyi").read_text())
    stub = {
        node.name: [a.arg for a in node.args.args] if isinstance(node, ast.FunctionDef) else None
        for node in tree.body
        if isinstance(node, ast.FunctionDef | ast.ClassDef)
    }
    for name in g.__all__:
        if name not in stub:
            pytest.fail(f"{name} is not in the stub")
        function = getattr(g, name)
        if (
            inspect.isfunction(function)
            and list(inspect.signature(function).parameters) != stub[name]
        ):
            pytest.fail(f"{name}: parameter names differ")


def test_version_is_the_crate_version() -> None:
    """`__version__` equals the version of Cargo.toml."""
    found = re.search(r'^version = "(.*)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    if found is None or found.group(1) != g.__version__:
        pytest.fail("version differs from Cargo.toml")


def test_missing_library_fails_the_import(monkeypatch: pytest.MonkeyPatch) -> None:
    """A missing `RICEMATH_GUM_LIB` file makes the import of a fresh process fail."""
    monkeypatch.setenv("RICEMATH_GUM_LIB", str(ROOT / "target/none.so"))
    code = (
        "import sys\ntry:\n    import ricemath_gum\nexcept OSError as error:\n"
        "    sys.exit(7 if type(error).__name__ == 'LibraryNotFoundError' else 1)"
    )
    process = multiprocessing.get_context("spawn").Process(target=exec, args=(code,))
    process.start()
    process.join()
    if process.exitcode != EXIT_NOT_FOUND:
        pytest.fail(f"exit code {process.exitcode}")
