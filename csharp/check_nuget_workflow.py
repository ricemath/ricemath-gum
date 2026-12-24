"""Check .github/workflows/nuget.yml.

Only a v* tag publishes, from environment nuget; every action is pinned.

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


def _check_push(lines: list[str], name: str) -> list[str]:
    """Return the errors for a nuget push outside the publish job."""
    errors: list[str] = []
    in_publish = False
    for number, line in enumerate(lines, 1):
        if re.match(r"^  [A-Za-z0-9_-]+:\s*$", line):
            in_publish = line.strip() == "publish:"
        if PUBLISH_RE.search(line) and not in_publish and not line.lstrip().startswith("#"):
            errors.append(f"{name}:{number}: nuget push outside the publish job")
    return errors


def _check_publish_body(body: str, name: str) -> list[str]:
    """Return the errors for the body of the publish job."""
    errors: list[str] = []
    if "github.ref_type == 'tag'" not in body or "startsWith(github.ref_name, 'v')" not in body:
        errors.append(f"{name}:1: the publish job must run only for a v* tag")
    if not re.search(r"^    environment:\s*nuget\s*$", body, re.MULTILINE):
        errors.append(f"{name}:1: the publish job must use environment nuget")
    if "NUGET_API_KEY" not in body or "is not set" not in body:
        errors.append(
            f"{name}:1: the publish job must stop with a message when the secret is not set"
        )
    if "already on NuGet" not in body:
        errors.append(
            f"{name}:1: the publish job must do nothing when the version is already on NuGet"
        )
    return errors


def check(text: str, name: str) -> list[str]:
    """Return the list of failures of the workflow text."""
    lines = text.splitlines()
    errors = _check_uses(lines, name)
    if not re.search(r"^    tags:\s*\['v\*'\]\s*$", text, re.MULTILINE):
        errors.append(f"{name}:1: the push trigger must be tags: ['v*'] only")
    if re.search(r"^    branches:", text, re.MULTILINE):
        errors.append(f"{name}:1: no branch trigger is allowed")
    errors += _check_push(lines, name)
    publish = re.search(
        r"^  publish:\n(.*?)(?=^  [A-Za-z0-9_-]+:\s*$|\Z)", text, re.MULTILINE | re.DOTALL
    )
    if not publish:
        errors.append(f"{name}:1: no publish job")
    else:
        errors += _check_publish_body(publish[1], name)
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
        "no tag guard": text.replace("github.ref_type == 'tag'", "true"),
        "no environment": text.replace("environment: nuget", "environment: other"),
        "branch trigger": text.replace(
            "    tags: ['v*']", "    tags: ['v*']\n    branches: [main]"
        ),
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
