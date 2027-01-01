"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "blood": (r"Blood", ("blood/",), ("blood",)),
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (
        r"XLL|Excel XLL",
        ("excel-xll/", "xll/"),
        ("excel-xll", "excel_xll", "xll"),
    ),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|no_std|ARM64|Microcontroller|(crate|crates\.io) package)\b"
)
# Steps that need the packages of all languages together.
TOGETHER = re.compile(r"\b(every|each|all) (language )?bindings?\b")
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/", "CHANGELOG.md", "docs/language-coverage.md")
STEP = re.compile(r'^step "([^"]*)"')
SETUP = re.compile(r"\s*(#.*|(export\s+)?[A-Za-z_]\w*=.*|export( \w+)+)?$")
END = re.compile(
    r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)"
)


RUST = "rust"
PAGES = "pages"
PAGE = re.compile(r"(AGENTS\.md|README\.md|docs/.+\.(md|txt))")
PART = re.compile(r"tools/(gate\.d/[^/]+|language_gaps[^/]*|lint/.+)")


def part_language(name: str) -> str | None:
    """Return the language that a file name of a gate part, a gap list or a lint file names."""
    words = set(re.split(r"[^a-z0-9#]+", name.rsplit("/", 1)[-1].lower()))
    found = [lang for lang, (_, _, stems) in LANGUAGES.items() if words & set(stems)]
    return found[0] if len(found) == 1 else None


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file.

    A file of tests/ gives "rust" and a page that no language step reads gives "pages".
    """
    if name.startswith(NEUTRAL):
        return ""
    if name.startswith("tests/"):
        return RUST
    if PART.fullmatch(name):
        return part_language(name)
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = rf"(docs/{stem}\.md|docs/{stem}/.+|tools/{stem}/.+|tools/gen_{stem}\.\w+)"
            if re.fullmatch(own, name):
                return lang
    return PAGES if PAGE.fullmatch(name) else None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if None in owners or not any(owners):
        return None
    langs = {str(x) for x in owners if x}
    langs |= {lang for lang, uses in NEEDS.items() if langs & set(uses)}
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    found = [
        k
        for k, (words, _, _) in LANGUAGES.items()
        if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


def gate_text() -> str:
    """Expose the step titles of sourced parts to the scope selector."""
    text = GATE.read_text()
    loop = re.compile(r"(?m)^for part in tools/gate\.d/.*?^done\n", re.DOTALL)
    parts = []
    for path in sorted((ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh")):
        body = path.read_text()
        # Each part runs in a subshell, as in the full gate. Keep its title visible.
        title = re.search(r'^step "([^"]*)"', body, re.MULTILINE)
        if title:
            parts.append(
                f"{title[0]}\n(\n{body[: title.start()]}{body[title.end() :]}\n)\n"
            )
        else:
            parts.append(f"(\n{body}\n)\n")
    return loop.sub(lambda _: "".join(parts), text)


def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1 and SETUP.match(lines[at - 1]):
        at -= 1
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        return [(title, step), ("", setup)]
    return [(title, body)]


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(
        r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE
    )
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\)).*$", later, re.MULTILINE)
    return bool(use and not (again and again.end() < use.start()))


def folders(body: str) -> set[str]:
    """Return the build folders that the lines name, for example target/wasm."""
    named = set(re.findall(r"\btarget/([\w.-]+)", body)) - {"release", "debug"}
    return named | set(re.findall(r"--target[ =]([\w.-]+)", body))


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = sections(text)
    out = {
        i
        for i, (title, _) in enumerate(parts[:-1])
        if title
        and (
            language(title) not in {None, *langs}
            or (CORE.match(title) and RUST not in langs)
            or TOGETHER.search(title)
        )
    }
    # The setup lines before a step belong to it.
    out |= {i for i, (title, _) in enumerate(parts) if i and not title and i + 1 in out}
    # A step that sets a name or fills a build folder for a later step stays in the gate.
    for i in reversed(range(len(parts))):
        later = "".join(
            body for k, (_, body) in enumerate(parts) if k > i and k not in out
        )
        body = parts[i][1]
        shared = folders(body) & folders(later)
        if i in out and (shared or any(uses(later, name) for name in names(body))):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program,
        *args,
        cwd=ROOT,
        stdin=pipe,
        stdout=pipe,
        stderr=asyncio.subprocess.DEVNULL,
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = gate_text()
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], None),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
            (["blood/xprec_fft/turn.blood"], {"blood"}),
            (["docs/blood.md"], {"blood"}),
            (["php/a.php", "docs/php.md"], {"php"}),
            (["tests/a.rs"], {"rust"}),
            (["tests/a.rs", "perl/a.pm"], {"rust", "perl"}),
            (["src/lib.rs"], None),
            (["capi/a.c", "tests/a.rs"], None),
            (["tools/gate.d/13-number-forms-wasm.sh"], {"wasm", "excel", "sheets"}),
            (["tools/gate.d/77-step-3.sh"], None),
            (["tools/lint/clippy.toml"], None),
            (["tools/lint/baseline.d/php.txt"], {"php"}),
            (["tools/language_gaps.txt"], None),
            (["AGENTS.md", "README.md", "docs/guide.md"], {"pages"}),
            (["docs/guide.md", "perl/a.pm"], {"pages", "perl"}),
            (["AGENTS.md", "src/a.rs"], None),
            (["unknown/file.x"], None),
            (["php/a.php", "unknown/file.x"], None),
        )
        if kept(files) != want
    ]
    titles = [title for title, _ in sections(text) if title]
    blood = [i for i, title in enumerate(titles) if language(title) == "blood"]
    if len(blood) != 1 or any(
        language(title) is not None for title in titles[blood[0] + 1 :]
    ):
        errors.append("Blood: expected one step after the other language steps")
    if language("Blood: native checks") != "blood":
        errors.append("Blood: wrong title owner")
    for lang in LANGUAGES:
        short, left_out = shorten(text, {lang})
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        if any(language(title) == lang for title in left_out):
            errors.append(f"{lang}: its own step is left out")
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    short, left_out = shorten(text, {"php"})
    if any(CORE.match(title) for title in titles if title not in left_out):
        errors.append("php: a core step stays in a change of one language")
    short, left_out = shorten(text, {RUST})
    kept_titles = [t for t in titles if t not in left_out]
    if any(language(t) for t in kept_titles) or not any(
        CORE.match(t) for t in kept_titles
    ):
        errors.append("tests: Rust steps stay and language steps leave")
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(gate_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print(
        "\n".join(
            f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
