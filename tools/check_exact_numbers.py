# Exact: integer fractions; cited[-begin/-end]: source; exact-ok[-begin/-end]: limit/table reason.
"""Check scoped Rust decimal literals without rounding their decimal values."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

TOKEN = re.compile(
    r"[A-Za-z_][A-Za-z_0-9]*"
    r"|0(?:x[0-9A-Fa-f_]+|o[0-7_]+|b[01_]+)(?:[A-Za-z][A-Za-z_0-9]*)?"
    r"|[0-9][0-9_]*(?:\.(?!\.|[A-Za-z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9_]+)?(?:[A-Za-z][A-Za-z_0-9]*)?"
    r"|\.\.|[^\s]"
)
NONCODE = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(?P<hashes>\#*)"'
    r'|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"'
    r"|(?:b)?'(?:\\(?:u\{[0-9A-Fa-f_]+\}|x[0-9A-Fa-f]{2}|[^\n])|[^'\\\n])'"
    r"|[A-Za-z_][A-Za-z_0-9]*"
)


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    position = start + 2
    while depth and position < len(text):
        pair = text[position : position + 2]
        if pair in {"/*", "*/"}:
            depth += 1 if pair == "/*" else -1
            position += 2
        else:
            position += 1
    return position


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and literals, retaining newlines and real line comments."""
    masked = list(text)
    comments: dict[int, str] = {}
    position = 0
    line = 1
    while match := NONCODE.search(text, position):
        line += text.count("\n", position, match.start())
        lexeme = match.group()
        end = match.end()
        if lexeme == "/*":
            end = block_end(text, match.start())
        elif match.group("hashes") is not None:
            closing = '"' + match.group("hashes")
            closing_at = text.find(closing, end)
            end = len(text) if closing_at < 0 else closing_at + len(closing)
        elif lexeme.startswith("//"):
            comments[line] = lexeme[2:].strip()
        elif '"' not in lexeme and not lexeme.endswith("'"):
            position = end
            continue
        for index in range(match.start(), end):
            if text[index] != "\n":
                masked[index] = " "
        line += text.count("\n", match.start(), end)
        position = end
    return "".join(masked), comments


def mark_value(comment: str, marker: str) -> str | None:
    """Return a marker's text only when it starts the line comment."""
    prefix = marker + ":"
    return comment[len(prefix) :].strip() if comment.startswith(prefix) else None


def line_marks(comment: str) -> tuple[bool, list[str]]:
    """Check mark reasons and identify marks permitting the current line."""
    errors = []
    permitted = False
    for marker in ("cited", "exact-ok", "cited-begin", "exact-ok-begin"):
        value = mark_value(comment, marker)
        if value is not None:
            if value:
                permitted = True
            else:
                errors.append(f"{marker}: requires text after the colon")
    return permitted, errors


def decimal_literals(code: str) -> list[str]:
    """Find float lexemes, excluding integer suffixes, bases and tuple fields."""
    literals = []
    previous = ""
    for match in TOKEN.finditer(code):
        lexeme = match.group()
        if lexeme[0].isdigit() and previous != "." and not lexeme.startswith(("0x", "0o", "0b")):
            value = lexeme.removesuffix("f32").removesuffix("f64").replace("_", "")
            if re.fullmatch(r"[0-9]+(?:\.[0-9]*)?(?:[eE][+-]?[0-9]+)?", value) and (
                value != lexeme.replace("_", "") or any(char in value for char in ".eE")
            ):
                literals.append(lexeme)
        previous = lexeme
    return literals


def is_exact(literal: str) -> bool:
    """Decide binary rational exactness using decimal text, never a float."""
    value = literal.removesuffix("f32").removesuffix("f64").replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for decimal literals in Rust source text."""
    code, comments = mask_noncode(text)
    errors = []
    active: set[str] = set()
    for line, source in enumerate(code.splitlines(), 1):
        if source.strip() == "#[cfg(test)]":
            break
        comment = comments.get(line, "")
        permitted, mark_errors = line_marks(comment)
        errors.extend(f"{filename}:{line}: {error}" for error in mark_errors)
        for kind in ("cited", "exact-ok"):
            if comment == kind + "-end":
                active.discard(kind)
            if mark_value(comment, kind + "-begin"):
                active.add(kind)
        if permitted or active:
            continue
        errors.extend(
            f"{filename}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in decimal_literals(source)
            if not is_exact(literal)
        )
    return errors


def check_scope(root: Path) -> list[str]:
    """Check each scoped path relative to the repository root."""
    errors = []
    for entry in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = root / entry
        if Path(entry).is_absolute() or ".." in Path(entry).parts or not path.is_file():
            errors.append(f"{entry}: scope path is not a repository file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def self_test() -> None:
    """Exercise all specified Rust forms and diagnostic locations in memory."""
    expected = "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "memory.rs") == [expected]
    for text in passing_cases():
        assert not check_text(text, "memory.rs"), text
    for text in failing_cases():
        assert check_text(text, "memory.rs"), text
    print("check_exact_numbers self-test: ok")


def passing_cases() -> tuple[str, ...]:
    """Return accepted syntax, marks, exclusions and binary rational values."""
    return (
        "1.0 / 3.0",
        "fn f() {\n1.0 / 3.0;\n}",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        '/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        r"""b'0'; 'x'; '\''; '\u{30}'; b"0.1"; br##"0.1"##""",
        '"escaped \\" 0.1"; 0.5',
        "// exact-ok-begin: generated from pi\n0.3\n// exact-ok-end\n0.5",
        "1. + 1e+3 + 0.000_976_562_5 + 0xAB_u32 + 1usize",
    )


def failing_cases() -> tuple[str, ...]:
    """Return rejected literals and invalid or expired permission marks."""
    return (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0", "0.1; // cited:",
        "0.1; // exact-ok:", "// cited-begin:", "// exact-ok-begin:",
        "// cited-begin: Smith 1990\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin: formula\n0.2\n// exact-ok-end\n0.1",
        '"// cited: hidden"; 0.1',
        "/* // cited: hidden */ 0.1",
        '"#[cfg(test)]";\n0.1',
        'r#"// cited-begin: hidden"#;\n0.1',
        "fn f<'a>(x: &'a f64) { 0.1; }",
    )


def main() -> int:
    """Run the self-test or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(Path(__file__).resolve().parent.parent)
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
