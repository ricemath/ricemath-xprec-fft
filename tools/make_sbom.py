"""Write the parts list (SBOM, CycloneDX 1.6) of a package: each crate that its build uses.

Usage: make_sbom.py PACKAGE [FILE]. With no FILE it prints the list.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
Data = dict[str, object]


def component(package: dict[str, str], kind: str) -> Data:
    """Return the entry of one crate."""
    name, version = package["name"], package["version"]
    purl = f"pkg:cargo/{name}@{version}"
    entry: Data = {"type": kind, "bom-ref": purl, "name": name, "version": version, "purl": purl}
    if package.get("license"):
        entry["licenses"] = [{"expression": package["license"].replace("/", " OR ")}]
    return entry


def parts_list(metadata: dict, package: str) -> Data:
    """Return the list for one package, with the crates of the normal and the build use."""
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n["deps"] for n in metadata["resolve"]["nodes"]}
    first = next(i for i, p in packages.items() if p["name"] == package and p["source"] is None)
    uses: dict[str, list[str]] = {}
    todo = [first]
    while todo:
        here = todo.pop()
        if here not in uses:
            kinds = [(d["pkg"], {k["kind"] for k in d["dep_kinds"]}) for d in nodes[here]]
            uses[here] = sorted(name for name, kind in kinds if kind != {"dev"})
            todo += uses[here]
    parts = {i: component(packages[i], "library") for i in sorted(uses)}
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "version": 1,
        "metadata": {"component": parts[first]},
        "components": [part for i, part in parts.items() if i != first],
        "dependencies": [
            {"ref": parts[i]["bom-ref"], "dependsOn": [parts[n]["bom-ref"] for n in uses[i]]}
            for i in parts
        ],
    }


def main() -> None:
    """Read the crates from cargo and write the list."""
    done = subprocess.run(
        ["/usr/bin/env", "cargo", "metadata", "--locked", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    text = json.dumps(parts_list(json.loads(done.stdout), sys.argv[1]), indent=1) + "\n"
    if len(sys.argv) > len(["tool", "package"]):
        Path(sys.argv[2]).write_text(text, encoding="utf-8")
    else:
        print(text, end="")


if __name__ == "__main__":
    main()
