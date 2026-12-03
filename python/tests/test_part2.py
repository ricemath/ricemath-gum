# Copyright (c) 2026 Kevin J. Rice
"""Checks of the second Python binding group."""

import pytest
import ricemath_gum as g


def test_part2_is_exported() -> None:
    """Given the package, when imported, then the second group is public."""
    if not callable(getattr(g, "type_a_evaluation", None)):
        pytest.fail("type_a_evaluation is missing")
