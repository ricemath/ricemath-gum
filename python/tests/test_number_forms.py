# Copyright (c) 2026 Kevin J. Rice
"""Exercise type dispatch through the existing public names."""

import ast
import copy
import csv
import inspect
import operator
import re
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathgum as g
import pytest
from pyrmathgum import _conformity, _functions
from pyrmathgum._number_forms import FORMS


def test_exact_result() -> None:
    """Given rational inputs, when an exact form runs, then it returns a Fraction."""
    result = g.guard_band_simple(Fraction(1, 3), 2)
    if not (isinstance(result, Fraction)):
        pytest.fail("check failed: isinstance(result, Fraction)")
    if not (result == Fraction(2, 3)):
        pytest.fail("check failed: result == Fraction(2, 3)")


def test_rounded_integer_loss() -> None:
    """Given 2**53 + 1, when a rounded form runs, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        g.normal_cdf(2**53 + 1)


def _rows() -> list[dict[str, str]]:

    with (Path(__file__).resolve().parents[2] / "docs/number-forms.tsv").open() as source:
        return list(csv.DictReader(source, delimiter="\t"))


def _example(text: str) -> tuple:

    text = re.sub(r"_(?:f64|f32)", "", text).replace("&mut ", "").replace("&", "")
    text = re.sub(
        r"\[([^][]+);\s*(\d+)\]",
        lambda m: "[" + ",".join([m[1]] * int(m[2])) + "]",
        text,
    )
    return ast.literal_eval("(" + text + ",)")


def _formula(node: ast.expr, inputs: dict[str, Fraction]) -> Fraction:
    """Evaluate only the arithmetic operators in an indexed exact formula."""
    if isinstance(node, ast.Name):
        return inputs[node.id]
    if isinstance(node, ast.Constant):
        return Fraction(node.value)
    if not (isinstance(node, ast.BinOp)):
        pytest.fail("check failed: isinstance(node, ast.BinOp)")
    operation = {ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv}
    return operation[type(node.op)](_formula(node.left, inputs), _formula(node.right, inputs))


def test_index_coverage() -> None:
    """Given each indexed form, when coverage runs, then a binding or page reason exists."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    exclusions = page.split("The following functions retain f32", 1)[-1]
    header = (root / "capi/include/ricemath_gum.h").read_text()
    for row in _rows():
        name = row["function"]
        if row["f64"] == "-" or name == "score_class":
            continue
        if name not in FORMS:
            if f"`{name}`" not in page:
                pytest.fail('check failed: f"`{name}`" in page')
            continue
        if not (callable(getattr(g, name))):
            pytest.fail("check failed: callable(getattr(g, name))")
        if not (row["f32"] == "-" or callable(getattr(g, name + "_f32"))):
            pytest.fail('check failed: row["f32"] == "-" or callable(getattr(g, name + "_f32"))')
        if row["ratio"] != "-" and f"rm_gum_{name}_ratio(" in header:
            if not (FORMS[name][2] == row["ratio"]):
                pytest.fail('check failed: FORMS[name][2] == row["ratio"]')
        elif row["ratio"] != "-":
            if f"`{name}`" not in exclusions:
                pytest.fail('check failed: f"`{name}`" in exclusions')


@pytest.mark.parametrize(
    "row",
    [r for r in _rows() if r["example"] and r["function"] != "decision"],
    ids=lambda r: r["function"],
)
def test_index_examples(row: dict[str, str]) -> None:
    """Given an indexed example, when forms run, then they agree with the plain backend."""
    name = row["function"]
    if name not in FORMS:
        return
    args = _example(row["example"])
    plain = {**_functions.FUNCTIONS, **_conformity.FUNCTIONS}[name]
    result = getattr(g, name)(*copy.deepcopy(args))
    expected = plain(*copy.deepcopy(args))
    if not (result == expected):
        pytest.fail("check failed: result == expected")
    if not (
        getattr(g, name + "_f32")(*copy.deepcopy(args))
        == pytest.approx(
            expected,
            rel=2e-5,
            abs=2e-6,
        )
    ):
        pytest.fail(
            'check failed: getattr(g, name + "_f32")(*copy.deepcopy(args)) == pytest.approx(         expected,         rel=2e-5'
        )
    scalar, arrays, mode, _ = FORMS[name]
    numpy = pytest.importorskip("numpy")
    parameters = tuple(inspect.signature(plain).parameters)
    narrow = tuple(
        numpy.float32(v) if p in scalar else [numpy.float32(x) for x in v] if p in arrays else v
        for p, v in zip(parameters, args, strict=True)
    )
    if not (
        getattr(g, name)(*copy.deepcopy(narrow))
        == getattr(g, name + "_f32")(
            *copy.deepcopy(args),
        )
    ):
        pytest.fail(
            'check failed: getattr(g, name)(*copy.deepcopy(narrow)) == getattr(g, name + "_f32")(         *copy.deepcopy(args) '
        )
    if mode == "-":
        return

    parameters = tuple(inspect.signature(plain).parameters)
    ratios = tuple(
        Fraction(str(v)) if p in scalar else v for p, v in zip(parameters, args, strict=True)
    )
    actual = getattr(g, name)(*ratios)
    if not (actual == pytest.approx(expected)):
        pytest.fail("check failed: actual == pytest.approx(expected)")
    if mode == "exact":
        if not (isinstance(actual, Fraction)):
            pytest.fail("check failed: isinstance(actual, Fraction)")
        if not (
            actual
            == _formula(
                ast.parse(row["formula"], mode="eval").body,
                dict(zip(parameters, ratios, strict=True)),
            )
        ):
            pytest.fail(
                'check failed: actual == _formula(             ast.parse(row["formula"], mode="eval").body,             dict(zip(pa'
            )
    else:
        # A rounded rational conversion must reach the same floating backend value.
        def bits(value: float) -> bytes:
            return struct.pack("d", value)

        if isinstance(actual, tuple):
            if not (tuple(map(bits, actual)) == tuple(map(bits, expected))):
                pytest.fail("check failed: tuple(map(bits, actual)) == tuple(map(bits, expected))")
        elif not (bits(actual) == bits(expected)):
            pytest.fail("check failed: bits(actual) == bits(expected)")
    numpy = pytest.importorskip("numpy")
    narrow = tuple(
        numpy.float32(v) if p in scalar else v for p, v in zip(parameters, args, strict=True)
    )
    if not (getattr(g, name)(*narrow) == getattr(g, name + "_f32")(*args)):
        pytest.fail('check failed: getattr(g, name)(*narrow) == getattr(g, name + "_f32")(*args)')
    integers = tuple(int(v) if p in scalar else v for p, v in zip(parameters, args, strict=True))
    # Integers can put a probability or uncertainty outside its domain; errors must agree.
    try:
        integer_expected = plain(*integers)
    except g.GumError as error:
        with pytest.raises(type(error)):
            getattr(g, name)(*integers)
    else:
        if not (getattr(g, name)(*integers) == pytest.approx(integer_expected)):
            pytest.fail(
                "check failed: getattr(g, name)(*integers) == pytest.approx(integer_expected)"
            )


def test_mixed_inputs_and_boundaries() -> None:
    """Given boundary types, when dispatched, then no integer bits are silently lost."""
    if not (g.guard_band_simple(2**53 + 1, 1) == Fraction(2**53 + 1)):
        pytest.fail("check failed: g.guard_band_simple(2**53 + 1, 1) == Fraction(2**53 + 1)")
    if not (g.guard_band_simple(2, 0.5) == 1.0):
        pytest.fail("check failed: g.guard_band_simple(2, 0.5) == 1.0")
    if not (g.guard_band_simple(Fraction(1, 3), 3.0) == 1.0):
        pytest.fail("check failed: g.guard_band_simple(Fraction(1, 3), 3.0) == 1.0")
    with pytest.raises(ValueError, match="representable"):
        g.guard_band_simple(2**53 + 1, 1.0)
    with pytest.raises(ZeroDivisionError):
        g.guard_band_simple(Fraction(1, 0), 1)
    with pytest.raises(TypeError, match="bool"):
        g.normal_cdf(z=True)
    with pytest.raises(TypeError, match="bool"):
        g.combined_standard_uncertainty([True], [1.0])
    with pytest.raises((ValueError, ArithmeticError)):
        g.type_b_rectangular_f32(1e40)


def test_numpy_not_imported() -> None:
    """Given no numpy import, when the package runs, then numpy remains unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmathgum as g; g.normal_cdf(0.0); "
                "assert 'numpy' not in sys.modules"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    if not (result.returncode == 0):
        pytest.fail(result.stderr)


@pytest.mark.parametrize(
    "row",
    [r for r in _rows() if r["function"] in FORMS and FORMS[r["function"]][2] == "rounded"],
    ids=lambda r: r["function"],
)
def test_every_rounded_integer_position(row: dict[str, str]) -> None:
    """Given a lossy integer in any real position, when rounded, then reject it."""
    name = row["function"]
    parameters = tuple(inspect.signature(getattr(g, name)).parameters)
    args = list(_example(row["example"]))
    for i, parameter in enumerate(parameters):
        if parameter not in FORMS[name][0]:
            continue
        bad = args.copy()
        bad[i] = 2**53 + 1
        with pytest.raises((ValueError, OverflowError)):
            getattr(g, name)(*bad)
        for j, p in enumerate(parameters):
            if p in FORMS[name][0]:
                bad[j] = Fraction(str(bad[j]))
        with pytest.raises((ValueError, OverflowError)):
            getattr(g, name)(*bad)
