#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the platform wheel of `pyrmgum`."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
LIBRARY = {"darwin": "libricemath_gum_capi.dylib", "win32": "ricemath_gum_capi.dll"}.get(
    sys.platform,
    "libricemath_gum_capi.so",
)


class BuildWithLibrary(build_py):
    """Run cargo and copy the C library into the build copy of `pyrmgum/_lib/`."""

    def run(self) -> None:
        """Build the Python files, then the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is not on PATH; it is needed to build the C library"
            raise RuntimeError(msg)
        subprocess.run(
            [cargo, "build", "--release", "--locked", "-p", "ricemath-gum-capi"],
            cwd=ROOT,
            check=True,
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / LIBRARY
        if not source.is_file():
            msg = f"C library not found after cargo build: {source}"
            raise FileNotFoundError(msg)
        folder = Path(self.build_lib) / "pyrmgum" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / LIBRARY)


class PlatformDistribution(Distribution):
    """A distribution with native content, so the wheel gets a platform tag."""

    def has_ext_modules(self) -> bool:
        """Report native content."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: the C library does not use the Python ABI."""

    def finalize_options(self) -> None:
        """Mark the wheel as not pure."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag of the build and drop the Python version and ABI."""
        return "py3", "none", super().get_tag()[2]


setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
