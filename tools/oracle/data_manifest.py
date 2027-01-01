"""Generate and verify integrity digests for independently generated tests/data tables.

Run --write after generating data. The manifest covers data and the named generators;
it is an integrity snapshot, not a claim that a generator was rerun or an oracle is correct.
"""

import argparse
import hashlib
import runpy
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = "MANIFEST.sha256"


def entries(root: Path) -> dict[str, str]:
    """Hash each table and its header-named oracle source, without evaluating the crate."""
    paths = set(root.joinpath("tests/data").glob("*.tsv"))
    for path in tuple(paths):
        header = path.read_text(encoding="utf-8").splitlines()[0]
        generator = "gen_" + path.stem.removesuffix("_f32") + ".py"
        source = root / "tools/oracle" / generator
        if generator not in header or not source.is_file():
            message = f"{path.name}: missing generator provenance {generator}"
            raise ValueError(message)
        paths.add(source)
    paths.add(root / "tools/oracle/data_manifest.py")
    return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(paths)}


def write(root: Path) -> None:
    """Write only the digest; never change a table or a tolerance."""
    rows = entries(root)
    text = "# generator: tools/oracle/data_manifest.py; SHA-256 data and generator snapshot\n"
    text += "".join(f"{digest}  {name}\n" for name, digest in rows.items())
    (root / "tests/data" / MANIFEST).write_text(text, encoding="utf-8")


def check(root: Path) -> list[str]:
    """Return precise integrity failures, including omitted or stale manifest entries."""
    manifest = root / "tests/data" / MANIFEST
    if not manifest.is_file():
        return [f"tests/data/{MANIFEST}: missing; run tools/oracle/data_manifest.py --write"]
    recorded = {}
    for line in manifest.read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line.strip():
            continue
        digest, name = line.split(None, 1)
        if name in recorded:
            return [f"{name}: duplicate manifest entry"]
        recorded[name] = digest
    actual = entries(root)
    return [f"{name}: SHA-256 differs or file is unlisted/missing"
            for name in sorted(recorded.keys() | actual.keys())
            if recorded.get(name) != actual.get(name)]


def self_test() -> None:
    """Exercise a valid snapshot, a one-byte edit, an omitted table, and a source edit."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        data = root / "tests/data"
        oracle = root / "tools/oracle"
        data.mkdir(parents=True)
        oracle.mkdir(parents=True)
        (oracle / "data_manifest.py").write_text("# digest generator\n")
        source = oracle / "gen_example.py"
        source.write_text("# independent oracle\n")
        table = data / "example.tsv"
        original = "# gen_example.py\nfunction\tvalue\nexample\t1\n"
        table.write_text(original)
        write(root)
        assert not check(root)
        table.write_text(original.replace("1", "2"))
        assert any("tests/data/example.tsv" in e for e in check(root))
        table.write_text(original)
        (data / "example_f32.tsv").write_text(original)
        assert any("example_f32.tsv" in e for e in check(root))
        write(root)
        source.write_text("# altered oracle\n")
        assert any("tools/oracle/gen_example.py" in e for e in check(root))
    print("data manifest self-test: edited data, unlisted data and edited source rejected")


def main() -> None:
    """Run an explicit generation, integrity check, or isolated regression."""
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--write", action="store_true")
    group.add_argument("--check", action="store_true")
    group.add_argument("--self-test", action="store_true")
    group.add_argument("--generate", action="store_true")
    parser.add_argument("--date", help="required with --generate; generator header date")
    args = parser.parse_args()
    if args.self_test:
        self_test()
    elif args.generate:
        if not args.date:
            parser.error("--generate requires --date")
        generators = sorted(name for name in entries(ROOT)
                            if name.startswith("tools/oracle/gen_"))
        previous = sys.argv
        try:
            for generator in generators:
                sys.argv = [generator, "--date", args.date]
                runpy.run_path(str(ROOT / generator), run_name="__main__")
        finally:
            sys.argv = previous
        write(ROOT)
        print("data tables regenerated and manifest written")
    elif args.write:
        write(ROOT)
        print("data manifest written")
    else:
        errors = check(ROOT)
        if errors:
            raise SystemExit("\n".join(errors))
        print("data manifest: all tables and generators match")


if __name__ == "__main__":
    main()
