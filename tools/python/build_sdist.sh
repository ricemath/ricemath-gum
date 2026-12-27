#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Build the pyrmathgum source package into OUT_FOLDER.
#
# maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the root crate, and it stops when a copy
# of one of them is already in python/ ("File .../LICENSE-MIT was already added"). So the copies in
# python/ are moved out for the build and put back on exit, also after a failure.
#
# Usage: tools/python/build_sdist.sh OUT_FOLDER
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 OUT_FOLDER" >&2
  exit 2
fi
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"
FILES=(LICENSE-MIT LICENSE-APACHE NOTICE)
STASH="$(mktemp -d "${TMPDIR:-/tmp}/build-sdist.XXXXXX")"

restore() {
  for f in "${FILES[@]}"; do
    if [ -f "$STASH/$f" ]; then
      mv -f "$STASH/$f" "$ROOT/python/$f"
    fi
  done
  rm -rf "$STASH"
}
trap restore EXIT

for f in "${FILES[@]}"; do
  if [ -e "$ROOT/python/$f" ]; then
    mv -f "$ROOT/python/$f" "$STASH/$f"
  fi
done

(cd "$ROOT/python" && PYTHONDONTWRITEBYTECODE=1 maturin sdist --out "$OUT")
