# Copyright (c) 2026 Kevin J. Rice
"""Copy the C library of ricemath-gum-capi into python/pyrmgum/_lib/ for the maturin wheel.

Usage: python3 tools/python/stage_lib.py [--build] [cargo arguments ...]

With --build, run `cargo build --release --locked -p ricemath-gum-capi` first (extra arguments go
to cargo). The library is read from target/<CARGO_BUILD_TARGET>/release or target/release.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LIBRARY = {"darwin": "libricemath_gum_capi.dylib", "win32": "ricemath_gum_capi.dll"}.get(
    sys.platform,
    "libricemath_gum_capi.so",
)


def main(arguments: list[str]) -> None:
    """Build (optional) and copy the C library."""
    if arguments[:1] == ["--build"]:
        command = ["cargo", "build", "--release", "--locked", "-p", "ricemath-gum-capi"]
        manifest = ["--manifest-path", str(ROOT / "Cargo.toml")]
        subprocess.run([*command, *manifest, *arguments[1:]], check=True)  # noqa: S603
    triple = os.environ.get("CARGO_BUILD_TARGET")
    release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
    source = release / LIBRARY
    if not source.is_file():
        sys.exit(f"C library not found: {source}")
    folder = ROOT / "python" / "pyrmgum" / "_lib"
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    shutil.copy2(source, folder / LIBRARY)


if __name__ == "__main__":
    main(sys.argv[1:])
