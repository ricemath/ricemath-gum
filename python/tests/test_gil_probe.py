"""The compiled module says gil_used = false: importing it must not turn the GIL on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

import pytest

from .gil_probe import agree

PROBE = Path(__file__).with_name("gil_probe.py")
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, the GIL state is the same before and after the import."""
    pytest.importorskip("pyrmathgum")
    done = subprocess.run(
        [sys.executable, str(PROBE)],
        capture_output=True,
        text=True,
        check=True,
    )
    state = json.loads(done.stdout.strip().splitlines()[-1])
    assert agree((state["before"], state["after"]), free_threaded=FREE)


def test_agree_with_a_lock() -> None:
    """Given a Python with a lock, a changed pair is wrong and an equal pair is right."""
    assert agree((True, True), free_threaded=False)
    assert not agree((False, True), free_threaded=False)


def test_agree_free_threaded() -> None:
    """Given a free-threaded Python, only the pair (False, False) is right."""
    assert agree((False, False), free_threaded=True)
    assert not agree((True, True), free_threaded=True)
    assert not agree((False, True), free_threaded=True)
