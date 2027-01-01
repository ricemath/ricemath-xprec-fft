# Exact numbers use integer fractions; cited marks measured values and exact-ok marks limits or tables.
"""Check scoped Rust decimal literals without rounding their decimal values."""


def self_test() -> None:
    """Require the first rounded decimal to be refused."""
    actual = check_text("0.3333333333333333", "case.rs")
    expected = [
        "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark",
    ]
    if actual != expected:
        message = f"self-test failed: {actual!r} != {expected!r}"
        raise AssertionError(message)


if __name__ == "__main__":
    self_test()
