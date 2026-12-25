#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Install the pyrmathgum source package in a new virtual environment with no built C library and
# run the fixture replay on it.
#
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
#
# The C exports are in the pyo3 module file; the install holds no pyrmathgum/_lib/ folder.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <folder with the .tar.gz> <results file>" >&2
  exit 2
fi
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SDIST_DIR="$(cd "$1" && pwd)"
RESULTS="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
[ -f "$RESULTS" ] || { echo "results file not found: $RESULTS" >&2; exit 2; }

shopt -s nullglob
ARCHIVES=("$SDIST_DIR"/*.tar.gz)
if [ "${#ARCHIVES[@]}" -ne 1 ]; then
  echo "expected exactly one .tar.gz in $SDIST_DIR" >&2
  exit 1
fi
ARCHIVE="${ARCHIVES[0]}"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
unset RICEMATH_GUM_LIB PYTHONPATH RICEMATH_GUM_PYO3_DIR
export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR="$WORK/target"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"

python3 -m venv --system-site-packages "$WORK/venv"
if [ -x "$WORK/venv/Scripts/python.exe" ]; then PY="$WORK/venv/Scripts/python.exe"; else PY="$WORK/venv/bin/python"; fi

if "$PY" -c 'import maturin' >/dev/null 2>&1; then
  "$PY" -m pip install -q --no-deps --no-build-isolation "$ARCHIVE"
else
  # maturin is a program only: unpack the archive, build the wheel in it and install that wheel.
  mkdir -p "$WORK/src"
  tar xzf "$ARCHIVE" -C "$WORK/src"
  SRC=("$WORK"/src/*/)
  OFFLINE=()
  if [ "$CARGO_NET_OFFLINE" != "false" ]; then OFFLINE=(--offline); fi
  (cd "${SRC[0]}" && maturin build --release --locked "${OFFLINE[@]}" --out "$WORK/wheels")
  "$PY" -m pip install -q --no-deps --no-index "$WORK"/wheels/*.whl
fi

SITE="$("$PY" -I -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [ -e "$SITE/pyrmathgum/_lib" ]; then
  echo "the install holds pyrmathgum/_lib/: the source package must not carry a built C library" >&2
  exit 1
fi

cd "$WORK"
"$PY" -I - "$SITE" <<'PYTHON'
import sys

import pyrmathgum
from pyrmathgum import _native

site = sys.argv[1]
module = _native.module_file()
if module is None or not str(module).startswith(site):
    sys.exit(f"the pyo3 module file is not in the install: {module}")
if _native.LOADED_FROM != str(module):
    sys.exit(f"the ctypes layer loaded {_native.LOADED_FROM!r}, not the module file {module}")
if not str(pyrmathgum.__file__).startswith(site):
    sys.exit(f"pyrmathgum is not from the install: {pyrmathgum.__file__}")
PYTHON

"$PY" -m pip install -q pytest >/dev/null 2>&1 || true
RICEMATH_GUM_RESULTS="$RESULTS" "$PY" -m pytest -q -p no:cacheprovider --import-mode=importlib \
  --rootdir="$ROOT/python" "$ROOT/python/tests/test_replay.py"
echo "sdist install check: ok"
