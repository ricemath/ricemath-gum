# Copyright (c) 2026 Kevin J. Rice
"""Locate and load the C library, with ctypes mirrors of its structs and the prototype table."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The C library is in none of the three searched places."""


class Detail(ctypes.Structure):
    """Mirror of `rm_gum_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def _distribution(real: type) -> type[ctypes.Structure]:
    class Distribution(ctypes.Structure):
        """Mirror of `rm_gum_distribution`."""

        _fields_ = (("a", real), ("b", real), ("c", real), ("kind", ctypes.c_int32))

    return Distribution


Distribution = _distribution(ctypes.c_double)
DistributionF32 = _distribution(ctypes.c_float)
RANDOM = ctypes.CFUNCTYPE(ctypes.c_uint64, ctypes.c_void_p)
ENV = "RICEMATH_GUM_LIB"
FILE = {"darwin": "libricemath_gum_capi.dylib", "win32": "ricemath_gum_capi.dll"}.get(
    sys.platform,
    "libricemath_gum_capi.so",
)

# Argument kinds, in C order, without the trailing `detail`: x scalar, b u64, n size_t,
# m u32, a input array (pointer, length), o output array (pointer, length), d distribution
# pointer, r random callback (function, context), f Taylor callback (function, context).
# Result kinds: x scalar, u uint32, t ten scalars.
PROTOTYPES = (
    ("normal_cdf", "x", "x"),
    ("normal_quantile", "x", "x"),
    ("student_t_cdf", "xx", "x"),
    ("student_t_quantile", "xx", "x"),
    ("coverage_factor", "xx", "x"),
    ("expanded_uncertainty", "xxx", "x"),
    ("coverage_probability", "xx", "x"),
    ("combined_standard_uncertainty", "aa", "x"),
    ("combined_standard_uncertainty_correlated", "aaa", "x"),
    ("combined_standard_uncertainty_covariance", "aa", "x"),
    ("uniform_open", "b", "x"),
    ("sample", "dr", "x"),
    ("sensitivity_coefficients", "fao", "x"),
    ("mixed_derivatives", "fann", "t"),
    ("coverage_factor_trapezoidal", "xx", "x"),
    ("coverage_probability_trapezoidal", "xx", "x"),
    ("coverage_factor_arcsine", "x", "x"),
    ("coverage_region_probability", "xm", "x"),
    ("coverage_region_factor", "xm", "x"),
    ("output_covariance", "anao", "u"),
    ("output_correlation", "ano", "u"),
    ("second_order_standard_uncertainty", "faa", "x"),
)
FIXED = (
    ("rm_gum_error_kind", (ctypes.c_int32,), ctypes.c_int32),
    ("rm_gum_error_kind_name", (ctypes.c_int32,), ctypes.c_char_p),
    ("rm_gum_version", (), ctypes.c_char_p),
)


def taylor(real: type) -> type:
    """Return the Taylor callback type for the float type `real`."""
    pointer = ctypes.POINTER(real)
    return ctypes.CFUNCTYPE(real, pointer, ctypes.c_size_t, ctypes.c_void_p, pointer)


def argtypes(kinds: str, result: str, real: type) -> list[type]:
    """Return the C argument types of one prototype, `detail` last."""
    pointer = ctypes.POINTER(real)
    size = ctypes.c_size_t
    one = {
        "x": [real],
        "b": [ctypes.c_uint64],
        "n": [size],
        "m": [ctypes.c_uint32],
        "a": [pointer, size],
        "o": [pointer, size],
        "d": [ctypes.POINTER(DistributionF32 if real is ctypes.c_float else Distribution)],
        "r": [RANDOM, ctypes.c_void_p],
        "f": [taylor(real), ctypes.c_void_p],
    }
    out = {"x": pointer, "u": ctypes.POINTER(ctypes.c_uint32), "t": pointer}[result]
    flat = [t for k in kinds for t in one[k]]
    return [*flat, out, ctypes.POINTER(Detail)]


def candidates() -> tuple[str | None, Path, Path]:
    """Return `RICEMATH_GUM_LIB`, the `_lib` file of an installed wheel and the checkout file."""
    here = Path(__file__).resolve().parent
    return os.environ.get(ENV), here / "_lib" / FILE, here.parents[1] / "target" / "release" / FILE


def load() -> ctypes.CDLL:
    """Load the library from `RICEMATH_GUM_LIB`, the wheel `_lib` folder or `target/release`."""
    given, bundled, checkout = candidates()
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    else:
        path = checkout
    if not path.is_file():
        msg = f"C library not found: {ENV}={given!r}; wheel {bundled}; checkout {checkout}"
        raise LibraryNotFoundError(msg)
    lib = ctypes.CDLL(str(path))
    for name, args, result in FIXED:
        function = getattr(lib, name)
        function.argtypes, function.restype = list(args), result
    for name, kinds, result in PROTOTYPES:
        for suffix, real in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            function = getattr(lib, f"rm_gum_{name}{suffix}")
            function.argtypes, function.restype = argtypes(kinds, result, real), ctypes.c_int32
    return lib


LIB = load()
