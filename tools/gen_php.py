"""Make php/src/declarations.h from the C header of the C library."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_xprec_fft.h"
OUTPUT = ROOT / "php/src/declarations.h"
ENUM = re.compile(r"enum\s*\{.*?\};", re.DOTALL)
STRUCT = re.compile(r"typedef\s+struct\s*\{.*?\}\s*(\w+)\s*;", re.DOTALL)
FUNCTION = re.compile(r"int32_t\s+(rm_xprecfft_\w+)\s*\(.*?\)\s*;", re.DOTALL)


def squeeze(text: str) -> str:
    """Return the text with each run of white space made one space."""
    return " ".join(text.split())


def without_noise(text: str) -> str:
    """Return the header text without comments and preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [line for line in text.splitlines() if not line.lstrip().startswith("#")]
    return "\n".join(lines)


def declarations(header: str) -> str:
    """Return the declarations for FFI::cdef: the enum, each type once, each function once."""
    text = without_noise(header)
    parts = [squeeze(match.group(0)) for match in ENUM.finditer(text)]
    seen: set[str] = set()
    for match in STRUCT.finditer(text):
        if match.group(1) not in seen:
            seen.add(match.group(1))
            parts.append(match.group(0).strip())
    names: set[str] = set()
    for match in FUNCTION.finditer(text):
        if match.group(1) not in names:
            names.add(match.group(1))
            parts.append(squeeze(match.group(0)))
    return "\n".join(parts) + "\n"


def main(argv: list[str]) -> int:
    """Write the file, or with --check compare it. Return the exit code."""
    wanted = declarations(HEADER.read_text(encoding="utf-8"))
    if "--check" in argv:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.exists() else ""
        if current != wanted:
            message = "php/src/declarations.h is out of date: run python3 tools/gen_php.py\n"
            sys.stderr.write(message)
            return 1
        return 0
    OUTPUT.write_text(wanted, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
