"""Checks spec/*.yaml against the public functions of the crate (Python standard library only).

Run with `python3 -I tools/check_specs.py` from any folder. It fails (exit 1) when a `pub fn` that
a user can call is in no spec, when a spec names a function that does not exist, when a key is
missing, or when a `test` file does not exist.

The spec files use a small subset of YAML: `key: value` at column 0, where the value is a JSON
text, a bare word, a block text after `|` (indented lines), or a list of `  - <JSON>` lines.
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULES = ["double", "fourier", "products", "turn", "unfold"]
KEYS = [
    "name", "module", "status", "functions", "signatures", "summary", "fixture",
    "formula", "range_note", "citations", "validation", "types",
]
LIST_KEYS = {"citations", "validation"}


def parse(text: str) -> dict:
    """Reads one spec file into a dict."""
    out: dict = {}
    key = None
    for line in text.splitlines():
        match = re.match(r"^([a-z_]+):[ ]?(.*)$", line)
        if match:
            key, rest = match.group(1), match.group(2).strip()
            if rest == "|":
                out[key] = ""
            elif rest == "" and key in LIST_KEYS:
                out[key] = []
            elif rest.startswith(("{", "[", '"')):
                out[key] = json.loads(rest)
            else:
                out[key] = rest
        elif key is not None and line.startswith("  - ") and isinstance(out.get(key), list):
            out[key].append(json.loads(line[4:]))
        elif key is not None and isinstance(out.get(key), str) and line.startswith("  "):
            out[key] += line[2:] + "\n"
        elif line.strip():
            raise ValueError(f"cannot read line: {line!r}")
    return out


def public_functions() -> tuple[set, set]:
    """The names of `pub fn` and of every `fn` in the five modules."""
    public, every = set(), set()
    for module in MODULES:
        for line in (ROOT / "src" / f"{module}.rs").read_text().splitlines():
            found = re.match(r"^\s*(pub )?(const )?fn (\w+)", line)
            if found:
                every.add(found.group(3))
                if found.group(1):
                    public.add(found.group(3))
    return public, every


def check() -> list:
    """Gives the list of faults."""
    faults = []
    public, every = public_functions()
    named: set = set()
    files = sorted((ROOT / "spec").glob("*.yaml"))
    if not files:
        faults.append("no spec file in spec/")
    for path in files:
        try:
            spec = parse(path.read_text())
        except ValueError as error:
            faults.append(f"{path.name}: {error}")
            continue
        for key in KEYS:
            if key not in spec or spec[key] in ("", [], None):
                faults.append(f"{path.name}: key {key} is missing")
        if spec.get("status") != "implemented":
            faults.append(f"{path.name}: status must be implemented")
        for fn in spec.get("functions", []):
            named.add(fn)
            if fn not in every:
                faults.append(f"{path.name}: function {fn} does not exist")
        for cite in spec.get("citations", []):
            if set(cite) != {"source", "locator", "read"} or cite["read"] not in ("direct", "none"):
                faults.append(f"{path.name}: bad citation {cite}")
        fixture = spec.get("fixture")
        if isinstance(fixture, dict) and not (ROOT / fixture.get("file", "-")).is_file():
            faults.append(f"{path.name}: fixture file does not exist")
        for check_item in spec.get("validation", []):
            if set(check_item) != {"route", "what", "test"} or check_item["route"] not in "OSXP":
                faults.append(f"{path.name}: bad validation item {check_item}")
                continue
            test_file = ROOT / check_item["test"].split("::")[0]
            if not test_file.is_file():
                faults.append(f"{path.name}: test file {check_item['test']} does not exist")
            elif "::" in check_item["test"]:
                name = check_item["test"].split("::")[1]
                if f"fn {name}(" not in test_file.read_text():
                    faults.append(f"{path.name}: test {check_item['test']} does not exist")
    for fn in sorted(public - named):
        faults.append(f"pub fn {fn} is in no spec")
    return faults


def main() -> int:
    """Runs the check."""
    faults = check()
    for fault in faults:
        print(f"check_specs: {fault}")
    if faults:
        return 1
    print("check_specs: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
