# Copyright (c) 2026 Kevin J. Rice
"""Exercise type dispatch through the existing public names."""

from fractions import Fraction

import pyrmathgum as g
import pytest


def test_exact_result() -> None:
    """Given rational inputs, when an exact form runs, then it returns a Fraction."""
    result = g.guard_band_simple(Fraction(1, 3), 2)
    assert isinstance(result, Fraction)
    assert result == Fraction(2, 3)


def test_rounded_integer_loss() -> None:
    """Given 2**53 + 1, when a rounded form runs, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        g.normal_cdf(2**53 + 1)


def _rows() -> list[dict[str, str]]:
    import csv
    from pathlib import Path

    with (Path(__file__).resolve().parents[2] / "docs/number-forms.tsv").open() as source:
        return list(csv.DictReader(source, delimiter="\t"))


def _example(text: str) -> tuple:
    import ast
    import re

    text = re.sub(r"_(?:f64|f32)", "", text).replace("&mut ", "").replace("&", "")
    text = re.sub(
        r"\[([^][]+);\s*(\d+)\]", lambda m: "[" + ",".join([m[1]] * int(m[2])) + "]", text
    )
    return ast.literal_eval("(" + text + ",)")


def test_index_coverage() -> None:
    """Given each indexed form, when coverage runs, then a binding or page reason exists."""
    from pathlib import Path

    from pyrmathgum._number_forms import FORMS

    page = (Path(__file__).resolve().parents[1] / "README.md").read_text()
    for row in _rows():
        name = row["function"]
        if row["f64"] == "-" or name == "score_class":
            continue
        if name not in FORMS:
            assert f"`{name}`" in page
            continue
        assert callable(getattr(g, name))
        assert row["f32"] == "-" or callable(getattr(g, name + "_f32"))
        if row["ratio"] != "-" and FORMS[name][2] == "-":
            assert f"`{name}`" in page


@pytest.mark.parametrize(
    "row",
    [r for r in _rows() if r["example"] and r["function"] != "decision"],
    ids=lambda r: r["function"],
)
def test_index_examples(row: dict[str, str]) -> None:
    """Given an indexed example, when forms run, then they agree with the plain backend."""
    import copy
    import struct

    from pyrmathgum import _conformity, _functions
    from pyrmathgum._number_forms import FORMS

    name = row["function"]
    if name not in FORMS:
        return
    args = _example(row["example"])
    plain = {**_functions.FUNCTIONS, **_conformity.FUNCTIONS}[name]
    result = getattr(g, name)(*copy.deepcopy(args))
    expected = plain(*copy.deepcopy(args))
    assert result == expected
    assert getattr(g, name + "_f32")(*copy.deepcopy(args)) == pytest.approx(
        expected, rel=2e-5, abs=2e-6
    )
    scalar, arrays, mode, _ = FORMS[name]
    if mode == "-":
        return
    import inspect

    parameters = tuple(inspect.signature(plain).parameters)
    ratios = tuple(
        Fraction(str(v)) if p in scalar else v for p, v in zip(parameters, args, strict=True)
    )
    actual = getattr(g, name)(*ratios)
    assert actual == pytest.approx(expected)
    if mode == "exact":
        assert isinstance(actual, Fraction)
    else:
        # A rounded rational conversion must reach the same floating backend value.
        def bits(value: float) -> bytes:
            return struct.pack("d", value)

        if isinstance(actual, tuple):
            assert tuple(map(bits, actual)) == tuple(map(bits, expected))
        else:
            assert bits(actual) == bits(expected)
    numpy = pytest.importorskip("numpy")
    narrow = tuple(
        numpy.float32(v) if p in scalar else v for p, v in zip(parameters, args, strict=True)
    )
    assert getattr(g, name)(*narrow) == getattr(g, name + "_f32")(*args)
    integers = tuple(int(v) if p in scalar else v for p, v in zip(parameters, args, strict=True))
    # Integers can put a probability or uncertainty outside its domain; errors must agree.
    try:
        integer_expected = plain(*integers)
    except g.GumError as error:
        with pytest.raises(type(error)):
            getattr(g, name)(*integers)
    else:
        assert getattr(g, name)(*integers) == pytest.approx(integer_expected)


def test_mixed_inputs_and_boundaries() -> None:
    """Given boundary types, when dispatched, then no integer bits are silently lost."""
    assert g.guard_band_simple(2**53 + 1, 1) == Fraction(2**53 + 1)
    assert g.guard_band_simple(2, 0.5) == 1.0
    assert g.guard_band_simple(Fraction(1, 3), 3.0) == 1.0
    with pytest.raises(ValueError, match="representable"):
        g.guard_band_simple(2**53 + 1, 1.0)
    with pytest.raises(ZeroDivisionError):
        g.guard_band_simple(Fraction(1, 0), 1)
    with pytest.raises(TypeError, match="bool"):
        g.normal_cdf(True)
    with pytest.raises(TypeError, match="bool"):
        g.combined_standard_uncertainty([True], [1.0])
    with pytest.raises((ValueError, ArithmeticError)):
        g.type_b_rectangular_f32(1e40)


def test_numpy_not_imported() -> None:
    """Given no numpy import, when the package runs, then numpy remains unloaded."""
    import subprocess
    import sys

    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; import pyrmathgum as g; g.normal_cdf(0.0); assert 'numpy' not in sys.modules",
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr
