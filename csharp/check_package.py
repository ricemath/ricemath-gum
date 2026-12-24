"""Check a RiceMath.Gum .nupkg: metadata, version, no dependency, native files, XML documentation.

Standard library only. Usage: python3 -I csharp/check_package.py NUPKG VERSION [RID ...]
Each RID must have a file under runtimes/<rid>/native/. Exit 0 when the package passes.
"""

import re
import sys
import zipfile


def main(argv: list[str]) -> int:
    """Check the package named in argv and return the exit code."""
    if len(argv) < 3:
        print("usage: check_package.py NUPKG VERSION [RID ...]", file=sys.stderr)
        return 2
    path, version, rids = argv[1], argv[2], argv[3:]
    errors: list[str] = []
    with zipfile.ZipFile(path) as package:
        names = package.namelist()
        nuspec = package.read("RiceMath.Gum.nuspec").decode("utf-8-sig")
    required = [
        "<id>RiceMath.Gum</id>",
        f"<version>{version}</version>",
        '<license type="expression">MIT OR Apache-2.0</license>',
        "<readme>README.md</readme>",
        '<repository type="git" url="https://github.com/ricemath/ricemath-gum"',
        "<projectUrl>https://ricemath.com/</projectUrl>",
    ]
    errors += [f"nuspec lacks {text}" for text in required if text not in nuspec]
    if re.search(r"<dependency\s", nuspec):
        errors.append("the package has a dependency")
    if "README.md" not in names:
        errors.append("README.md is not in the package")
    if "lib/net10.0/RiceMath.Gum.xml" not in names:
        errors.append("the XML documentation is not in the package")
    native = [n for n in names if re.fullmatch(r"runtimes/[a-z0-9-]+/native/[^/]+", n)]
    if not native:
        errors.append("no native library in the package")
    for rid in rids:
        if not any(n.startswith(f"runtimes/{rid}/native/") for n in native):
            errors.append(f"no native library for {rid}")
    for error in errors:
        print(f"{path}: {error}", file=sys.stderr)
    return 1 if errors else 0


sys.exit(main(sys.argv))
