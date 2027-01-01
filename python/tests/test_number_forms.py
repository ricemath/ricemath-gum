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
