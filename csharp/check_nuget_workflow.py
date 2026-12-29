"""Check .github/workflows/nuget.yml.

The workflow publishes nothing, holds no key and uploads the artifact nuget-package; \
every action is pinned.

Standard library only. Usage: python3 -I csharp/check_nuget_workflow.py FILE | --self-test
Each failure prints FILE:LINE: rule. Exit 0 when the file passes.
"""

import re
import sys
from pathlib import Path

USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PIN_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[^@\s]+)?@[0-9a-f]{40}$")
PUBLISH_RE = re.compile(r"\bnuget\s+push\b")


def _check_uses(lines: list[str], name: str) -> list[str]:
    """Return the errors for each `uses:` line."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        match = USES_RE.match(line)
        if not match:
            continue
        target = match[1]
        foreign = (
            target.startswith(("./", "docker://"))
            or "/.github/workflows/" in target
            or target.lower().startswith("ricemath/")
        )
        if foreign:
            errors.append(
                f"{name}:{number}: uses names a workflow, a local path "
                f"or another repository of the owner: {target}"
            )
        elif not PIN_RE.match(target):
            errors.append(f"{name}:{number}: action is not pinned to a full commit id: {target}")
    return errors


def check(text: str, name: str) -> list[str]:
    """Return the list of failures of the workflow text."""
    lines = text.splitlines()
    errors = _check_uses(lines, name)
    if not re.search(r"^    tags:\s*\['v\*'\]\s*$", text, re.MULTILINE):
        errors.append(f"{name}:1: the push trigger must name tags: ['v*']")
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#"):
            continue
        if PUBLISH_RE.search(line) or re.search(
            r"secrets\.|api[-_]key|environment:", line, re.IGNORECASE
        ):
            errors.append(
                f"{name}:{number}: a publish step, a key or an environment is not allowed"
            )
    if not re.search(r"^\s+name:\s*nuget-package\s*$", text, re.MULTILINE):
        errors.append(f"{name}:1: the workflow must upload the artifact nuget-package")
    if "bash csharp/pack.sh" not in text:
        errors.append(f"{name}:1: the workflow must run bash csharp/pack.sh")
    return errors


def self_test() -> int:
    """Check that each bad variant of the workflow is rejected."""
    good = Path(sys.argv[0]).resolve().parent.parent / ".github" / "workflows" / "nuget.yml"
    text = good.read_text(encoding="utf-8")
    cases = {
        "unpinned": text.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "actions/checkout@v4", 1
        ),
        "foreign workflow": text.replace(
            "      - uses: actions/checkout@",
            "      - uses: ricemath/x/.github/workflows/a.yml@main\n"
            "      - uses: actions/checkout@",
            1,
        ),
        "publish step": text + "      - run: dotnet nuget push x.nupkg\n",
        "key": text + "        env:\n          K: ${{ secrets.NUGET_API_KEY }}\n",
        "no artifact": text.replace("name: nuget-package", "name: other"),
    }
    for label, bad in cases.items():
        if not check(bad, label):
            print(f"self-test: case {label!r} was not rejected", file=sys.stderr)
            return 1
    print("self-test ok")
    return 0


if sys.argv[1:] == ["--self-test"]:
    sys.exit(self_test())
if len(sys.argv) != 2:
    print(__doc__, file=sys.stderr)
    sys.exit(2)
failures = check(Path(sys.argv[1]).read_text(encoding="utf-8"), sys.argv[1])
print("\n".join(failures), file=sys.stderr) if failures else None
sys.exit(1 if failures else 0)
