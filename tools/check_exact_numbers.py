# Exact numbers use integer fractions; cited marks data, exact-ok marks limits or tables.
"""Check scoped Rust decimal literals without rounding their decimal values."""

from __future__ import annotations

import sys


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for decimal literals in Rust source text."""
    return []


def self_test() -> None:
    """Prove that rounded decimal text is rejected with a source location."""
    expected = "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "memory.rs") == [expected]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
