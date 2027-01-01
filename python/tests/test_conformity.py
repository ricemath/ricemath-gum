# Copyright (c) 2026 Kevin J. Rice
"""Replay the common reference files through the Python functions and test invalid input."""

from __future__ import annotations

import functools
from pathlib import Path
from typing import TYPE_CHECKING, Any

import pyrmathgum as g
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"


_EXPECTED_ROWS = 60
_EXPECTED_SINGLE_ROWS = 20
_RELATIVE_ERROR_BOUND = 1e-14
_ABSOLUTE_ERROR_FLOOR = 1e-30
_SMALL_ERROR_BOUND = 1e-29
_EXPECTED_SCORE = 400
_EXPECTED_DOF = 24


def _check(condition: object) -> None:
    """Fail when a binding contract does not hold."""
    if not condition:
        msg = "binding contract failed"
        raise AssertionError(msg)


def nums(text: str) -> list[float]:
    """Parse a list of numbers; a dash is the empty list."""
    return [] if text == "-" else [float(v) for v in text.replace(" ", ",").split(",")]


def run(name: str, a: list[float]) -> list[Any]:
    """Call one conformity function; the decision gives its letter first."""
    f = getattr(g, name)
    if name == "decision":
        rule = ("simple", "guard_band", "min_probability")[int(a[4])]
        verdict, p = f(a[0], a[1], a[2], a[3], rule, a[5])
        return ["A" if verdict == "accept" else "R", p]
    r = f(*a)
    return list(r) if isinstance(r, tuple) else [r]


def test_conformity_rows() -> None:
    """Each row agrees within the tolerance of the Rust test; error rows raise."""
    values = errors = 0
    for line in (DATA / "conformity.tsv").read_text().splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        a = nums(f[1])
        if f[2] != "-":
            errors += 1
            with pytest.raises(g.NoValueError if f[2] == "NoValue" else g.InvalidInputError):
                run(f[0], a)
            continue
        values += 1
        got = run(f[0], a)
        want = f[3].split(",")
        if f[0] == "decision":
            _check(got[0] == want[0])
            got, want = got[1:], want[1:]
        tol = float(f[6])
        for x, w in zip(got, want, strict=True):
            expected = float(w)
            bound = tol * abs(expected) if f[5] == "rel" else tol
            _check(x == expected or abs(x - expected) <= bound)
    _check(values >= _EXPECTED_ROWS)
    _check(errors >= _EXPECTED_SINGLE_ROWS)


def _plan(
    fn: Callable[..., object],
    f: list[str],
    p: list[float],
    q: list[float],
    i: int,
) -> tuple[Any, ...]:
    """Give the function and the arguments of one comparison row."""
    if f[0] == "score_class":
        return fn, p[0], f[1]
    if f[0] == "degree_of_equivalence_to_weighted_mean":
        return fn, p, q, i
    return (fn, p, q) if f[0].startswith("cons") else (fn, *p)


def test_comparison_rows() -> None:
    """Each comparison row agrees within 1e-12 relative; error rows raise."""
    ok = errs = 0
    rows = [r for r in (DATA / "comparison.tsv").read_text().splitlines() if not r.startswith("#")]
    for line in rows[1:]:
        f = line.split("\t")
        p, q, i = nums(f[2]), nums(f[3]), int(f[4])
        call = functools.partial(*_plan(getattr(g, f[0]), f, p, q, i))
        if f[5] != "-":
            errs += 1
            with pytest.raises(g.NoValueError if f[5] == "NoValue" else g.InvalidInputError):
                call()
            continue
        ok += 1
        r = call()
        got = (
            [float(["satisfactory", "questionable", "unsatisfactory"].index(r))]
            if f[0] == "score_class"
            else (list(r) if isinstance(r, tuple) else [r])
        )
        want = nums(f[6])
        for x, w in zip(got, want, strict=True):
            if w == 0.0:
                _check(abs(float(x)) <= _RELATIVE_ERROR_BOUND)
            elif f[0] == "consistency_chi_square" and x < _ABSOLUTE_ERROR_FLOOR:
                _check(w < _SMALL_ERROR_BOUND)
            _check(abs(float(x) - w) <= 1e-12 * abs(w))
    _check(ok > _EXPECTED_SCORE)
    _check(errs >= _EXPECTED_DOF)


def test_absent_limit_and_invalid_input() -> None:
    """None is an absent limit; a bad rule or negative uncertainty is invalid input."""
    a = g.conformity_probability(0.0, 1.0, float("inf"), None, 2.0)
    _check(a == g.conformity_probability(0.0, 1.0, float("inf"), float("-inf"), 2.0))
    with pytest.raises(g.InvalidInputError):
        g.guard_band_simple(-1.0, 1.0)
    with pytest.raises(ValueError, match="rule"):
        g.decision(0.0, 0.5, -2.0, 2.0, "nope")
    _check(
        g.conformity_probability_f32(0.0, 1.0, float("inf"), -2.0, 2.0)
        == pytest.approx(
            0.9545,
            abs=1e-5,
        )
    )
