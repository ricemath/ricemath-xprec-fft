# Use integer fractions; cited: marks measured values; exact-ok: marks limits or constant tables.
"""Check scoped Rust decimal literals without rounding their decimal values."""

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCOPE = ROOT / "tools" / "exact_scope.txt"
# Match quoted tokens before their contents can be treated as code or marks.
QUOTED = re.compile(
    r'/\*|//[^\n]*|(?:br|cr|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"'
    r"|b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[\s\S])|[^'\\\n])'"
)
TOKENS = re.compile(
    r"0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?(?:[eE][+-]?[0-9_]+)?"
    r"(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?"
    r"|[a-zA-Z_][a-zA-Z_0-9]*|\.\.(?:=|\.)?|[^\s]"
)
MARKS = ("cited:", "cited-begin:", "exact-ok:", "exact-ok-begin:")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth, position = 1, start + 2
    while depth and position < len(text):
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
        elif pair == "*/":
            depth -= 1
        else:
            position += 1
            continue
        position += 2
    return position


def mask_rust(text: str) -> tuple[str, dict[int, str]]:
    """Blank quoted tokens and comments but retain newlines and line comments."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    position = 0
    while match := QUOTED.search(text, position):
        start, end = match.span()
        if match[0] == "/*":
            end = block_end(text, start)
        elif match[0].startswith("//"):
            comments[text.count("\n", 0, start) + 1] = match[0][2:].strip()
        pieces.append(text[position:start])
        pieces.append(re.sub(r"[^\n]", " ", text[start:end]))
        position = end
    pieces.append(text[position:])
    return "".join(pieces), comments


def is_exact(literal: str) -> bool:
    """Test whether the decimal value has only a power of two as denominator."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def decimals(line: str) -> list[str]:
    """Find float tokens, excluding base integers, tuple fields, and integer methods."""
    found: list[str] = []
    previous = ""
    for match in TOKENS.finditer(line):
        token = match[0]
        if (
            token[0].isdigit()
            and not token.startswith(("0x", "0o", "0b"))
            and previous != "."
            and not re.search(r"[iu](?:8|16|32|64|128|size)$", token)
            and ("." in token or "e" in token.lower() or token.endswith(("f32", "f64")))
        ):
            found.append(token)
        previous = token
    return found


def mark_errors(comment: str, location: str) -> list[str]:
    """Reject a recognized mark whose source or reason is empty."""
    for mark in MARKS:
        if comment.startswith(mark) and not comment[len(mark) :].strip():
            return [f"{location}: mark {mark} needs text"]
    return []


def update_regions(comment: str, regions: set[str]) -> None:
    """Track the two distinct kinds of marked region."""
    for name in ("cited", "exact-ok"):
        if comment.startswith(f"{name}-begin:"):
            regions.add(name)
        elif comment == f"{name}-end":
            regions.discard(name)


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal tokens before test code."""
    code, comments = mask_rust(text)
    errors: list[str] = []
    regions: set[str] = set()
    for number, line in enumerate(code.splitlines(), 1):
        if line.strip() == "#[cfg(test)]":
            break
        location = f"{filename}:{number}"
        comment = comments.get(number, "")
        errors.extend(mark_errors(comment, location))
        update_regions(comment, regions)
        if regions or comment.startswith(("cited:", "exact-ok:")):
            continue
        errors.extend(
            f"{location}: literal {literal} is not exact; use a fraction or mark"
            for literal in decimals(line)
            if not is_exact(literal)
        )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List each required accepted form and lexical edge cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        '/* 0.1 /* nested 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; b'x'; '\\n'; '\\x30'; '\\u{0030}'; '" + '"' + "';",
        'br##"0.1 // cited:"##; c"0.1"; "escaped \\" 0.1";',
        "0xff_f64 + 0x1e3 + 0o7u8 + 0b1_u32 + 123usize;",
        "1..=2; 1...2; 1.foo(); 1.; 2_f64; 0.125_f32; 125e-3;",
        "// cited-begin: x\n// exact-ok-begin: y\n// cited-end\n0.1\n// exact-ok-end",
        '"#[cfg(test)]"; /* #[cfg(test)] */ 0.5;',
        "// cited-begin: x\n0.1\n// cited-end\n0.5",
    )


def failing_cases() -> tuple[str, ...]:
    """List every required refused literal and mark, with lexical edge cases."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: Smith 1990\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.1",
        '"// cited: x"; 0.1',
        "/* // cited: x */ 0.1",
        'r#"// cited: x"#; 0.1',
        "// #[cfg(test)]\n0.1",
        "/*\n#[cfg(test)]\n*/\n0.1",
        "fn f<'a>(x: &'a f64) { let y = 0.1; }",
    )


def self_test() -> None:
    """Check all specified forms in memory, including exact diagnostic locations."""
    for text in passing_cases():
        errors = check_text(text, "case.rs")
        if errors:
            message = f"self-test accepted case failed: {text!r}: {errors!r}"
            raise AssertionError(message)
    for text in failing_cases():
        if not check_text(text, "case.rs"):
            message = f"self-test refused case passed: {text!r}"
            raise AssertionError(message)
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("fn f() {\n0.3333333333333333\n}", "case.rs") != [expected]:
        message = "self-test diagnostic does not name the file, line, and literal"
        raise AssertionError(message)
    print("check_exact_numbers self-test: ok")


def check_scope() -> list[str]:
    """Read the explicit file scope and report errors, including missing paths."""
    errors: list[str] = []
    for name in SCOPE.read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = ROOT / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or check each file named by the scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="test text in memory")
    if parser.parse_args().self_test:
        self_test()
        return 0
    try:
        errors = check_scope()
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
