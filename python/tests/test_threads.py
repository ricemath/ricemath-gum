# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent fixture calls with serial calls, including caller buffers."""

from __future__ import annotations

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_gum as g

from .test_replay import TABLE, Row, call_arguments, load_rows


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
    """Given eight threads, when every row runs four times, then serial bits agree in 20 s."""
    start = monotonic()
    rows, count = load_rows()
    assert rows and len(rows) == count
    assert {(row.name, row.precision) for row in rows} == {
        (name, precision) for name in TABLE for precision in ("f64", "f32")
    }
    serial = [call_bits(row) for row in rows]
    # The C library has no state; each call makes its own detail struct. ctypes releases
    # the lock during native calls and reacquires it for Python callbacks.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for repetition in range(4):
            for row, expected, found in zip(rows, serial, executor.map(call_bits, rows), strict=True):
                assert found == expected, (repetition, row.precision, row.name, row.label)
    assert monotonic() - start < 20, "serial and threaded replay exceeded 20 seconds"
