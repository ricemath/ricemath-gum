# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent fixture calls with serial calls, including caller buffers."""

from __future__ import annotations

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pytest
import ricemath_gum as g

from .test_replay import TABLE, Row, call_arguments, load_rows

MAX_SECONDS = 20


def reference_size(row: Row) -> int:
    """Prefer short arrays and small Monte Carlo trial buffers in each call category."""
    trials = int(row.arguments[3]) if row.name.startswith("monte_carlo_") else 0
    return len(row.arguments) + trials


def call_bits(row: Row) -> tuple:
    """Capture all result bits, numeric buffers and call-local error details."""
    args, _, _ = call_arguments(row)
    function = TABLE[row.name][row.precision == "f32"]
    try:
        result = function(*args)
    except g.GumError as error:
        return (type(error), error.status, error.name, error.kind, error.reason)
    values = result if isinstance(result, tuple) else (result,)
    buffers = [arg for arg in args if isinstance(arg, list)]
    numeric = [buffer for buffer in buffers if all(isinstance(x, (int, float)) for x in buffer)]
    return tuple(
        tuple(struct.pack("<d", float(value)) for value in group) for group in [values, *numeric]
    )


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every function runs four times, then serial bits agree in 20 s."""
    start = monotonic()
    rows, count = load_rows()
    if not rows or len(rows) != count:
        pytest.fail("missing or incomplete native rows")
    # Cover each function/precision with small reference inputs. Native Monte Carlo
    # success records require up to 400,000 trials, so use their error records here;
    # test_replay.py separately checks every R record, including those long runs.
    selected: dict[tuple, Row] = {}
    for row in rows:
        if row.name.startswith("monte_carlo_") and not row.status:
            continue
        key = (row.name, row.precision, bool(row.status))
        previous = selected.get(key)
        if previous is None or reference_size(row) < reference_size(previous):
            selected[key] = row
    rows = list(selected.values())
    # Small constant-input Monte Carlo cases also exercise successful native calls
    # without replaying the long statistical fixtures in the thread timing budget.
    for precision in ("f64", "f32"):
        for name, arguments in (
            ("monte_carlo_fixed", (0, 0.5, 1, 4, 1, 0, 1.0, 0.0, 0.0)),
            ("monte_carlo_fixed_correlated", (0, 0.5, 1, 4, 1, 1.0, 0.0)),
            ("monte_carlo_adaptive", (0, 0.5, 1, 20000, 1, 1, 0, 1.0, 0.0, 0.0)),
        ):
            rows.append(Row(precision, name, "thread-constant", arguments, (), 0, "-"))
    # Native R records omit budgets because their fixture models are outside the ABI set.
    # Add an identity-model budget in each precision without changing any fixture.
    rows += [
        Row(
            precision,
            "uncertainty_budget",
            "thread-identity",
            (0, 0.95, 1, 1.0, 1, 0.1, 1, 10.0),
            (),
            0,
            "-",
        )
        for precision in ("f64", "f32")
    ]
    if {(row.name, row.precision) for row in rows} != {
        (name, precision) for name in TABLE for precision in ("f64", "f32")
    }:
        pytest.fail("native rows do not cover every function and precision")
    serial = [call_bits(row) for row in rows]
    for row, result in zip(rows, serial, strict=True):
        if row.label.startswith("thread-") and isinstance(result[0], type):
            pytest.fail(f"{row.name}: supplemental valid call raised {result}")
    # The C library has no state; each call makes its own detail struct. ctypes releases
    # the lock during native calls and reacquires it for Python callbacks.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for repetition in range(4):
            results = executor.map(call_bits, rows)
            for row, expected, found in zip(rows, serial, results, strict=True):
                if found != expected:
                    pytest.fail(f"{repetition} {row.precision} {row.name} {row.label}: bits differ")
    if monotonic() - start >= MAX_SECONDS:
        pytest.fail("serial and threaded replay exceeded 20 seconds")
