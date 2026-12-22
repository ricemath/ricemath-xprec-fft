"""Check the fixtures against their MANIFEST: python3 -I tools/check_fixtures.py.

A hand edit of a fixture, or a change of the generator without a new run, changes a sha256 and
fails this check. Standard library only.
"""

import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIX = ROOT / "tests" / "fixtures"


def main() -> int:
    """Compare each file with its MANIFEST line; return the exit code."""
    errors = []
    listed = {FIX / "MANIFEST"}
    for line in (FIX / "MANIFEST").read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        digest, count, name = line.split(None, 2)
        path = ROOT / name
        listed.add(path)
        data = path.read_bytes() if path.is_file() else b""
        if hashlib.sha256(data).hexdigest() != digest:
            errors.append(f"{name}: differs from the MANIFEST")
        if path.parent == FIX and len(data.decode().splitlines()) - 2 != int(count):
            errors.append(f"{name}: the number of rows differs from the MANIFEST")
    errors += [f"{p}: not in the MANIFEST" for p in sorted(FIX.iterdir()) if p not in listed]
    needed = {FIX / "values.tsv", ROOT / "tools" / "oracle" / "gen_fixtures.py"}
    errors += [f"{p}: the MANIFEST has no line for it" for p in sorted(needed - listed)]
    print("\n".join(errors) or "fixtures: OK")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
