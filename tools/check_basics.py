"""Check the small rules of the repository: files, one version, workflows, links, words, package.

Standard library only, no network. Usage: check_basics.py [--self-test]
"""

import json
import re
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NEEDED = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "CITATION.cff", ".zenodo.json", "deny.toml")
JUNK = re.compile(
    r"(^|/)octave-workspace$|\.egg-info/|(^|/)commit[-_]msg|\.(probe|orig|rej|swp|pyc|class|o|so|dll)$"
    r"|(^|/)(gate-logs|gate-output|mutants\.out)/|(^|/)[\w-]*gate[\w-]*\.(log|out)$",
    re.IGNORECASE,
)
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*[\"']?([^\s\"'#]+)", re.MULTILINE)
PINNED = re.compile(r"@[0-9a-f]{40}$|@sha256:[0-9a-f]{64}$")
RETIRED = re.compile(r"^[^#\n]*\b(macos-1[1-4])\b", re.MULTILINE)
LINK = re.compile(r"\[[^\]\n]*\]\(([^)\s]+)\)")
MARK = "<!-- user-page -->"
CODE = re.compile(r"^```.*?^```|`[^`\n]+`", re.MULTILINE | re.DOTALL)
VERSIONS = {  # the version line of each package file
    "*/Cargo.toml": r'^version\s*=\s*"([^"]+)"',
    "python/pyo3/Cargo.toml": r'^version\s*=\s*"([^"]+)"',
    "python/pyproject.toml": r'^version\s*=\s*"([^"]+)"',
    "ada/alire.toml": r'^version\s*=\s*"([^"]+)"',
    "fortran/fpm.toml": r'^version\s*=\s*"([^"]+)"',
    "wasm/js/package.json": r'^\s*"version"\s*:\s*"([^"]+)"',
    "java/pom.xml": r"\A.*?<artifactId>ricemath[^<]*</artifactId>\s*<version>([^<]+)<",
    "csharp/src/*.csproj": r"<Version>([^<]+)<",
    "r/DESCRIPTION": r"^Version:\s*(\S+)",
    "CITATION.cff": r"^version:\s*[\"']?([\w.+-]+)",
    ".zenodo.json": r'^\s*"version"\s*:\s*"([^"]+)"',
}


def read(root: Path, name: str) -> str:
    """Return the text of a file, or an empty text."""
    path = root / name
    return path.read_text(encoding="utf-8", errors="replace") if path.is_file() else ""


def package(root: Path) -> dict[str, str]:
    """Return the package table of the root Cargo.toml."""
    return tomllib.loads(read(root, "Cargo.toml"))["package"]


def tracked(root: Path) -> list[str]:
    """Return the files of the repository, or all files of a tree without git."""
    if not (root / ".git").exists():
        return [str(p.relative_to(root)) for p in root.rglob("*") if p.is_file()]
    done = subprocess.run(
        ["/usr/bin/env", "git", "ls-files", "-z"],
        cwd=root,
        capture_output=True,
        text=True,
        check=True,
    )
    return done.stdout.split("\0")


def files(root: Path) -> list[str]:
    """Check the needed files, the line ends, the Rust version and left-over files."""
    out = [f"{name}: missing" for name in NEEDED if not (root / name).is_file()]
    if not read(root, ".gitattributes").startswith("* text=auto eol=lf\n"):
        out.append(".gitattributes: the first line is not `* text=auto eol=lf`")
    if not re.search(r'channel\s*=\s*"\d+\.\d+\.\d+"', read(root, "rust-toolchain.toml")):
        out.append("rust-toolchain.toml: the channel is not one exact version")
    return out + [f"{name}: left-over file" for name in tracked(root) if JUNK.search(name)]


def versions(root: Path) -> list[str]:
    """Check that each package and the change log have the version of the crate."""
    want, out = package(root)["version"], []
    for pattern, line in VERSIONS.items():
        for path in sorted(root.glob(pattern)):
            found = re.search(line, path.read_text(encoding="utf-8"), re.MULTILINE | re.DOTALL)
            if found and found[1][0] != "$" and found[1] != want:
                out.append(f"{path.relative_to(root)}: version {found[1]}, the crate has {want}")
    log = read(root, "CHANGELOG.md") or read(root, "CHANGELOG.d/_frame.md")
    if not re.search(rf"^#+ .*{re.escape(want)}\b", log, re.MULTILINE):
        out.append(f"CHANGELOG.md: no section for {want}")
    return out


def workflows(root: Path) -> list[str]:
    """Check the full commit id of each action, and that no job needs a retired computer."""
    out = []
    for path in sorted((root / ".github/workflows").glob("*.y*ml")):
        text = path.read_text(encoding="utf-8")
        uses = [x for x in USES.findall(text) if not x.startswith("./")]
        out += [f"{path.name}: no full commit id: {x}" for x in uses if not PINNED.search(x)]
        out += [f"{path.name}: retired runner: {x}" for x in sorted(set(RETIRED.findall(text)))]
    return out


def user_pages(root: Path) -> dict[str, str]:
    """Return the pages that a user reads, without the blocks of code."""
    paths = [root / "README.md", *root.glob("docs/*.md"), *root.glob("*/README.md")]
    paths += [
        root / "wasm/js/README.md",
        *root.glob("docs/pages/*.md"),
        *root.glob("docs/guide/*.md"),
    ]
    pages = {
        str(p.relative_to(root)): CODE.sub("", read(root, str(p.relative_to(root)))) for p in paths
    }
    return {name: text for name, text in pages.items() if name == "README.md" or MARK in text}


def links(root: Path) -> list[str]:
    """Check that a link into this repository names a file that exists."""
    own, out = f"https://github.com/ricemath/{package(root)['name']}/blob/main/", []
    for name, text in user_pages(root).items():
        for link in sorted(set(LINK.findall(text))):
            target = link.partition("#")[0]
            if target.startswith(own):
                path = root / target.removeprefix(own)
            elif not target or ":" in target:
                continue
            else:
                path = (root / name).parent / target
            if not path.exists():
                out.append(f"{name}: broken link: {link}")
    return out


def words(root: Path) -> list[str]:
    """Check that no user page names a task, a branch of the work or a home folder."""
    task = package(root)["name"].removeprefix("ricemath-").replace("-", "").upper()
    bad = re.compile(
        rf"(?<![\w-]){task}(?:-[A-Z0-9]+){{3,}}|\bdev-\d{{3}}\b|/hom[e]/\w+|\bPLAN\.md\b"
    )
    pages = {n: t for n, t in user_pages(root).items() if n != "cobol/README.md"}
    return [
        f"{n}: not for a user: {x}" for n, t in pages.items() for x in sorted(set(bad.findall(t)))
    ]


def packed(root: Path) -> list[str]:
    """Check that the crate file holds each test, example and bench that Cargo.toml names."""
    folders = {"test": "tests", "example": "examples", "bench": "benches"}
    cargo = tomllib.loads(read(root, "Cargo.toml"))
    named = [
        x.get("path", f"{d}/{x['name']}.rs") for k, d in folders.items() for x in cargo.get(k, [])
    ]
    if not named:
        return []
    done = subprocess.run(
        ["/usr/bin/env", "cargo", "package", "--list", "--allow-dirty", "--offline"],
        cwd=root,
        capture_output=True,
        text=True,
        check=True,
    )
    return [
        f"{x}: Cargo.toml names it, the package lacks it"
        for x in named
        if x not in done.stdout.split()
    ]


CHECKS: tuple[Callable[[Path], list[str]], ...] = (files, versions, workflows, links, words, packed)


def self_test() -> list[str]:
    """Return the rules that do not find their fault in a small bad tree."""
    bad = {
        "Cargo.toml": '[package]\nname = "ricemath-demo"\nversion = "1.0.0"\n',
        "python/pyproject.toml": 'version = "0.9.0"\n',
        "README.md": "[a](docs/none.md) DEMO-ADD-ONE-MORE\n",
        "docs/commit-msg.txt": "x\n",
        ".github/workflows/a.yml": "runs-on: macos-13\n  - uses: actions/checkout@v4\n",
        ".zenodo.json": json.dumps({"version": "1.0.0"}),
    }
    want = (
        "NOTICE: missing",
        ".gitattributes",
        "rust-toolchain",
        "left-over",
        "version 0.9.0",
        "no section for 1.0.0",
        "full commit id",
        "retired runner",
        "broken link",
        "DEMO-ADD-ONE",
    )
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for name, text in bad.items():
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text(text, encoding="utf-8")
        found = "\n".join(x for check in CHECKS for x in check(root))
    return [f"self-test: not found: {x}" for x in want if x not in found]


def main() -> None:
    """Run the checks, or the self-test."""
    test = sys.argv[1:] == ["--self-test"]
    errors = self_test() if test else [x for check in CHECKS for x in check(ROOT)]
    if errors:
        sys.exit("\n".join(errors))
    print("basics: the self-test is good" if test else "basics: ok")


if __name__ == "__main__":
    main()
