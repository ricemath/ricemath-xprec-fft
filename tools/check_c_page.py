"""Compile and run each complete C program in docs/c-api.md; compare its output.

Usage: check_c_page.py LIBRARY_DIR
A complete program is a `c` block with `int main`. The next `text` block after it
is the expected output. The check fails when the page has no complete program.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"```c\n(.*?)```\s*Output:\s*```text\n(.*?)```", re.DOTALL)


def programs(text: str) -> list[tuple[str, str]]:
    """Return each complete program with its stated output."""
    return [(code, out) for code, out in BLOCK.findall(text) if "int main" in code]


def run(code: str, library: Path, work: Path, index: int) -> str:
    """Compile a program as C99 with strict flags, link it and return its output."""
    source, binary = work / f"page{index}.c", work / f"page{index}"
    source.write_text(code, encoding="utf-8")
    include, archive = str(ROOT / "capi/include"), str(library / "libricemath_xprec_fft_capi.a")
    subprocess.run(
        [
            "/usr/bin/env",
            "cc",
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
            include,
        ]
        + [str(source), archive, "-ldl", "-lpthread", "-lm", "-o", str(binary)],
        check=True,
    )
    done = subprocess.run(["/usr/bin/env", str(binary)], capture_output=True, text=True, check=True)
    return done.stdout


def main() -> None:
    """Check every program of the page."""
    found = programs((ROOT / "docs/c-api.md").read_text(encoding="utf-8"))
    if not found:
        sys.exit("docs/c-api.md has no complete C program")
    with tempfile.TemporaryDirectory() as work:
        for index, (code, out) in enumerate(found):
            got = run(code, Path(sys.argv[1]), Path(work), index)
            if got != out:
                sys.exit(f"program {index}: the output is {got!r}, the page says {out!r}")
    print(f"c page: good, {len(found)} programs")


if __name__ == "__main__":
    main()
