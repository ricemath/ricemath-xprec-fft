"""Check that each workflow file is valid YAML with a `jobs` mapping.

Usage: check_workflow_yaml.py DIR | --self-test
"""
import sys
from pathlib import Path

import yaml

HEAD = 'jobs:\n  a:\n    steps:\n      - run: |\n          x=$(python3 -c "import sys\n'
BAD = HEAD + 'print(1)")\n'
GOOD = HEAD + '          print(1)")\n'


def check_text(text: str) -> list[tuple[int, str]]:
    """Return a list of (line, reason) problems for one YAML text."""
    try:
        docs = list(yaml.safe_load_all(text))
    except yaml.YAMLError as err:
        mark = getattr(err, "problem_mark", None)
        line = mark.line + 1 if mark else 0
        return [(line, getattr(err, "problem", None) or str(err))]
    # PyYAML reads the key `on` as True; that is fine.
    doc = docs[0] if docs else None
    if not isinstance(doc, dict) or not isinstance(doc.get("jobs"), dict):
        return [(1, "no `jobs` mapping")]
    return []


def self_test() -> int:
    """Prove on texts in memory that a column 1 program line is refused."""
    bad = check_text(BAD)
    if not bad or bad[0][0] not in (6, 7):
        print("self-test: column 1 program line was not refused at line 6:", bad)
        return 1
    if check_text(GOOD):
        print("self-test: the indented form was refused")
        return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test; return the exit code."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print(__doc__)
        return 2
    failed = False
    files = sorted(p for p in Path(argv[0]).iterdir() if p.suffix in (".yml", ".yaml"))
    for path in files:
        for line, reason in check_text(path.read_text(encoding="utf-8")):
            print(f"{path}:{line}: {reason}")
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
