# Copyright (c) 2026 Kevin J. Rice
"""Check the source package build (standard library only).

Usage:
  python3 -I tools/python/check_sdist.py build    (build with the licence copies in python/)
  python3 -I tools/python/check_sdist.py workflows  (no workflow file runs maturin sdist directly)

Exit 0 when the check passes.
"""

import filecmp
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
BUILD = ROOT / "tools" / "python" / "build_sdist.sh"
DIRECT_SDIST = re.compile(r"\bmaturin\s+sdist\b")


def check_build() -> None:
    """Build with the copies present, then check the archive and that the copies are back."""
    before = {name: (ROOT / "python" / name).exists() for name in LICENCES}
    for name in LICENCES:
        shutil.copyfile(ROOT / name, ROOT / "python" / name)
    try:
        # Literal arguments only: the script runs from target/ with a fixed output folder.
        out = ROOT / "target" / "sdist-check"
        shutil.rmtree(out, ignore_errors=True)
        out.parent.mkdir(parents=True, exist_ok=True)
        result = subprocess.run(
            ["/usr/bin/env", "bash", "../tools/python/build_sdist.sh", "sdist-check"],
            cwd=ROOT / "target",
            capture_output=True,
            text=True,
            check=False,
        )
        if result.returncode != 0:
            sys.exit(
                f"build_sdist.sh failed with the copies present:\n{result.stdout}{result.stderr}"
            )
        archives = sorted(out.glob("*.tar.gz"))
        if len(archives) != 1:
            sys.exit(f"expected one source package in {out}: {archives}")
        check_archive(archives[0])
        for name in LICENCES:
            copy = ROOT / "python" / name
            if not copy.is_file() or not filecmp.cmp(copy, ROOT / name, shallow=False):
                sys.exit(f"python/{name} is not back after the build")
        shutil.rmtree(out)
    finally:
        for name in LICENCES:
            if not before[name]:
                (ROOT / "python" / name).unlink(missing_ok=True)
    print("sdist: build with licence copies in python/ passed; copies restored")


def check_archive(archive: pathlib.Path) -> None:
    """Each licence file appears exactly once at the root of the source package."""
    with tarfile.open(archive) as tar:
        roots = [name.split("/", 1)[1] for name in tar.getnames() if name.count("/") == 1]
    for name in LICENCES:
        count = roots.count(name)
        if count != 1:
            sys.exit(f"source package has {count} copies of {name} at its root, expected 1")


def check_workflows() -> None:
    """No workflow file runs maturin sdist itself; the script does it."""
    folder = ROOT / ".github" / "workflows"
    bad = []
    for path in sorted(folder.glob("*.yml")):
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if DIRECT_SDIST.search(line):
                bad.append(f"{path.relative_to(ROOT)}:{number}")
    if bad:
        sys.exit(f"workflow runs maturin sdist directly (use tools/python/build_sdist.sh): {bad}")
    print("sdist: no workflow runs maturin sdist directly")


if __name__ == "__main__":
    if len(sys.argv) != 2 or sys.argv[1] not in ("build", "workflows"):
        sys.exit(__doc__)
    if sys.argv[1] == "build":
        check_build()
    else:
        check_workflows()
