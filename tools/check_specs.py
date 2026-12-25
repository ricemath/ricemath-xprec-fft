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
    "name",
    "module",
    "status",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
LIST_KEYS = {"citations", "validation"}


class SpecError(ValueError):
    """A spec line that the reader cannot parse."""


def parse(text: str) -> dict:
    """Read one spec file into a dict."""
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
            raise SpecError(line)
    return out


def public_functions() -> tuple[set, set]:
    """Return the names of `pub fn` and of every `fn` in the five modules."""
    public, every = set(), set()
    for module in MODULES:
        for line in (ROOT / "src" / f"{module}.rs").read_text().splitlines():
            found = re.match(r"^\s*(pub )?(const )?fn (\w+)", line)
            if found:
                every.add(found.group(3))
                if found.group(1):
                    public.add(found.group(3))
    return public, every


def check_keys(name: str, spec: dict) -> list:
    """Return the faults of the keys and the citations of one spec."""
    faults = [f"{name}: key {key} is missing" for key in KEYS if spec.get(key) in ("", [], None)]
    if spec.get("status") != "implemented":
        faults.append(f"{name}: status must be implemented")
    faults.extend(
        f"{name}: bad citation {cite}"
        for cite in spec.get("citations", [])
        if not {"source", "locator", "read"} <= set(cite) <= {"source", "locator", "read", "work"}
        or cite["read"] not in ("direct", "none")
    )
    fixture = spec.get("fixture")
    if isinstance(fixture, dict) and not (ROOT / fixture.get("file", "-")).is_file():
        faults.append(f"{name}: fixture file does not exist")
    return faults


def check_validation(name: str, item: dict) -> list:
    """Return the faults of one validation item."""
    if set(item) != {"route", "what", "test"} or item["route"] not in "OSXP":
        return [f"{name}: bad validation item {item}"]
    test_file = ROOT / item["test"].split("::")[0]
    if not test_file.is_file():
        return [f"{name}: test file {item['test']} does not exist"]
    if "::" in item["test"]:
        test_name = item["test"].split("::")[1]
        if f"fn {test_name}(" not in test_file.read_text():
            return [f"{name}: test {item['test']} does not exist"]
    return []


def check() -> list:
    """Return the list of faults."""
    faults = []
    public, every = public_functions()
    named: set = set()
    files = sorted((ROOT / "spec").glob("*.yaml"))
    if not files:
        faults.append("no spec file in spec/")
    for path in files:
        try:
            spec = parse(path.read_text())
        except SpecError as error:
            faults.append(f"{path.name}: cannot read line {error}")
            continue
        faults.extend(check_keys(path.name, spec))
        named.update(spec.get("functions", []))
        faults.extend(
            f"{path.name}: function {fn} does not exist"
            for fn in spec.get("functions", [])
            if fn not in every
        )
        for item in spec.get("validation", []):
            faults.extend(check_validation(path.name, item))
    faults.extend(f"pub fn {fn} is in no spec" for fn in sorted(public - named))
    return faults


def main() -> int:
    """Run the check and return the exit code."""
    faults = check()
    for fault in faults:
        print(f"check_specs: {fault}")
    if faults:
        return 1
    print("check_specs: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
