# Copyright (c) 2026 Kevin J. Rice
"""Four threads run the replay rows with the same bits as one thread; the GIL state stays off."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest

from .test_threads import call_bits, thread_rows

THREADS = 4


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when 4 threads call them, then each result has the serial bits."""
    rows = thread_rows()
    serial = [call_bits(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        for repetition in range(2):
            results = list(executor.map(call_bits, rows))
            for row, expected, found in zip(rows, serial, results, strict=True):
                if found != expected:
                    pytest.fail(f"{repetition} {row.precision} {row.name}: bits differ")


def test_import_keeps_gil_off() -> None:
    """Given the GIL is off before the import, when pyrmathgum loads, then it is still off."""
    run = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                'before = getattr(sys, "_is_gil_enabled", None)\n'
                "if before is None or before():\n"
                '    print("skip")\n'
                "    raise SystemExit(0)\n"
                "import pyrmathgum\n"
                'print("off" if not sys._is_gil_enabled() else "on")\n'
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if run.returncode != 0 or run.stdout.strip() not in {"skip", "off"}:
        pytest.fail(f"GIL check failed: {run.stdout} {run.stderr}")
