"""Check the form of each user page (a page with the user-page mark)."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
NEEDED = ("README.md", "docs/pages/functions.md", "docs/pages/under-construction.md")
FOLDERS = {
    "capi": ("docs/c-api.md",),
    "wasm": ("wasm/js/README.md",),
    "python": ("python/README.md",),
    "go": ("go/README.md",),
    "ada": ("ada/README.md", "docs/ada.md"),
    "r": ("r/README.md",),
    "java": ("java/README.md",),
    "csharp": ("csharp/README.md",),
    "fortran": ("fortran/README.md",),
    "cobol": ("cobol/README.md",),
    "perl": ("perl/README.md", "docs/perl.md"),
    "matlab": ("matlab/README.md", "docs/matlab.md"),
    "excel": ("excel/README.md", "docs/excel.md"),
    "excel-xll": ("excel-xll/README.md", "docs/excel-xll.md"),
    "kotlin": ("kotlin/README.md",),
    "php": ("php/README.md",),
    "swift": ("swift/README.md",),
    "vb": ("vb/README.md",),
    "blood": ("blood/README.md",),
}
PREPARING = "<!-- package: in preparation -->"
FUNCTIONS = re.compile(r"^## .*function", re.IGNORECASE | re.MULTILINE)
PARTS = ("**Languages:**", "justanyone.com", "LICENSE-MIT", "LICENSE-APACHE")
BANNED = re.compile(r"factory-progress|\bdev-0\d\d\b|PLAN\.md|/home/")
REGISTRY_STATUS = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+"
    r"(?:nuget(?:\.org)?|maven\s+central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)
INSTALL_COMMANDS = (
    "cargo add ricemath-xprec-fft",
    "pip install pyrmathxprecfft",
    "dotnet add package RiceMath.XprecFft",
    "cpanm Math::RiceMath::XprecFft",
    "npm install @ricemath/xprec-fft",
    "alr with ricemath_xprec_fft",
    "go get ricemath.com/xprec-fft@v0.1.0",
    "implementation 'com.ricemath:ricemath-xprec-fft:0.1.0'",
)


def faults(label: str, text: str) -> list[str]:
    """Return the faults of one page."""
    out = [f"{label}: missing: {part}" for part in (MARK, *PARTS) if part not in text]
    out += [f"{label}: not for a user page: {m}" for m in sorted(set(BANNED.findall(text)))]
    if REGISTRY_STATUS.search(text):
        out.append(f"{label}: says a package is absent from a registry")
    source_positions = [
        text.find(marker)
        for marker in (
            "If the registry does not have this version, build it from the source",
            "### Build from the source",
            "### Build from source",
        )
        if text.find(marker) >= 0
    ]
    source = min(source_positions, default=-1)
    for command in INSTALL_COMMANDS:
        pos = text.find(command)
        if pos >= 0 and (source < 0 or pos > source):
            out.append(f"{label}: install command must come before source build: {command}")
    if not label.startswith("docs/pages/") and "\n## Release notes" not in text:
        out.append(f"{label}: missing: ## Release notes")
    language = not label.startswith("docs/pages/") and label != "README.md"
    if language and PREPARING not in text and not FUNCTIONS.search(text):
        out.append(f"{label}: missing: a Functions section")
    return out


def self_test() -> None:
    """Check the rule for a page that is in preparation."""
    parts = "\n".join((MARK, *PARTS, "## Release notes"))
    plain = faults("kotlin/README.md", parts)
    assert any("Functions section" in line for line in plain), plain
    marked = faults("kotlin/README.md", parts + "\n" + PREPARING)
    assert not marked, marked
    full = faults("kotlin/README.md", parts + "\n## Functions\n")
    assert not full, full
    command_page = faults(
        "csharp/README.md",
        "\n".join(
            (
                MARK,
                *PARTS,
                "## Release notes",
                "## Functions",
                "dotnet add package RiceMath.XprecFft",
                "If the registry does not have this version, build it from the source:",
            )
        ),
    )
    assert not command_page, command_page
    absent = faults(
        "csharp/README.md",
        "\n".join(
            (
                MARK,
                *PARTS,
                "## Release notes",
                "## Functions",
                "The package is not on NuGet yet",
            )
        ),
    )
    assert any("registry" in line for line in absent), absent
    assert any(line.startswith("csharp/README.md:") for line in absent), absent
    late_command = faults(
        "csharp/README.md",
        "\n".join(
            (
                MARK,
                *PARTS,
                "## Release notes",
                "## Functions",
                "If the registry does not have this version, build it from the source:",
                "dotnet add package RiceMath.XprecFft",
            )
        ),
    )
    assert any("install command must come before" in line for line in late_command), late_command
    print("check_pages self-test: ok")


def main() -> None:
    """Check the needed pages and the page of each language folder."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    pages = list(NEEDED)
    out = []
    for folder, names in FOLDERS.items():
        if (ROOT / folder).is_dir():
            here = [name for name in names if (ROOT / name).is_file()]
            pages += here[:1]
            if not here:
                out.append(f"{names[0]}: missing: the page of {folder}/")
    for name in pages:
        path = ROOT / name
        if path.is_file():
            out += faults(name, path.read_text(encoding="utf-8"))
        else:
            out.append(f"{name}: missing")
    if out:
        sys.exit("\n".join(out))
    print(f"user pages: ok, {len(pages)} pages")


main()
