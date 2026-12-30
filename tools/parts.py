"""Join the small files of the tasks: --write, --check, --show FILE, --release, --develop, --fold.

The folder NAME.d/ makes the file NAME.EXT from `_frame.EXT` and the other files, in name order.
.md: the parts go to the line `<!-- parts -->` of the frame, table rows first. .toml: a later
table replaces an earlier one. .json: objects and lists are joined. Other files: the first field
of a line is its key; a later line replaces an earlier one, and `-KEY` removes it.
tools/made.d/NN-WRITER.txt names the files that a generator makes: a line is a path (a folder
ends with /) or `run COMMAND`, which each --write runs. Run tools/gate.sh before --release.
"""

import asyncio
import json
import os
import re
import sys
import tomllib
from collections.abc import Callable, Iterable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "<!-- parts -->"
MADE = ("docs/bibliography/works.bib", "docs/pages/bibliography.md")
NAME = re.compile(r"(\d+-)?[a-z0-9][\w-]*(\.[\w-]+)*\.[a-z]+")
RELEASE = re.compile(r"refs/(tags/|heads/(main$|release/))")


def keyed(texts: list[str]) -> str:
    """Join lines by their first field; only the frame has comment lines."""
    rows: dict[str, str] = {}
    for number, text in enumerate(texts):
        for line in filter(str.strip, text.splitlines()):
            key = line if line[0] == "#" else line.split("\t" if "\t" in line else None)[0]
            if key[0] == "-":
                rows.pop(key[1:], None)
            elif key[0] != "#" or number == 0:
                rows[key] = line
    return "".join(f"{line}\n" for line in rows.values())


def tables(texts: list[str]) -> str:
    """Join TOML tables by name."""
    rows: dict[str, str] = {}
    for text in texts:
        found: dict[str, str] = {}
        for piece in re.split(r"(?m)^(?=\[)", text):
            head = re.match(r'\[+\s*("[^"]*"|[^\].\s]+)', piece)
            key = head[1].strip('"') if head else ""
            found[key] = found.get(key, "") + piece.rstrip("\n") + "\n\n"
        if rows:
            found.pop("", None)
        rows |= found
    return "".join(rows.values()).strip("\n") + "\n"


def page(texts: list[str]) -> str:
    """Put the parts of a page in the place of the mark."""
    body, tight = "", texts[0].partition(MARK)[0].endswith("\n\n")
    for part in sorted(texts[1:], key=lambda text: not text.startswith("|")):
        body += ("" if tight or part.startswith(("- ", "|")) else "\n") + part
        tight = False
    return re.sub(rf"(?m)^{MARK}\n", lambda _: body, texts[0], count=1)


def merged(old: object, new: object) -> object:
    """Join two JSON values."""
    if isinstance(old, dict) and isinstance(new, dict):
        return old | {k: merged(old[k], v) if k in old else v for k, v in new.items()}
    return old + new if isinstance(old, list) and isinstance(new, list) else new


def join(name: str, texts: list[str]) -> str:
    """Return the text of one joined file."""
    if name.endswith(".json"):
        value = json.loads(texts[0])
        for text in texts[1:]:
            value = merged(value, json.loads(text))
        return json.dumps(value, indent=1, ensure_ascii=False) + "\n"
    return {".md": page, ".toml": tables}.get(Path(name).suffix, keyed)(texts)


def plan(names: Iterable[str]) -> dict[str, list[str]]:
    """Return {joined file: [frame, part, ...]} for the paths of a repository."""
    names, out = sorted(names), {}
    for frame in names:
        folder, _, base = frame.rpartition("/")
        if folder.endswith(".d") and base.startswith("_frame."):
            parts = [n for n in names if n.rpartition("/")[0] == folder and n != frame]
            out[folder[:-2] + base[6:]] = [frame, *parts]
    return out


def joined(names: Iterable[str], read: Callable[[str], str]) -> dict[str, str]:
    """Return {joined file: text}; `read` gives the text of a path."""
    return {k: join(k, [read(n) for n in v]) for k, v in plan(names).items()}


def text_of(name: str) -> str:
    """Return the text of a file of this repository."""
    return (ROOT / name).read_text(encoding="utf-8")


def made(*, commands: bool = False) -> list[str]:
    """Return the paths that only a release has in git, or the commands that make them."""
    texts = [p.read_text(encoding="utf-8") for p in sorted((ROOT / "tools/made.d").glob("*.txt"))]
    lines = [x for x in "\n".join(texts).splitlines() if x and x[0] != "#"]
    if commands:
        return [x.removeprefix("run ") for x in lines if x.startswith("run ")]
    return [*plan(here()), *MADE, *(x for x in lines if not x.startswith("run "))]


def here() -> list[str]:
    """Return the files in the parts folders of this repository."""
    out = []
    for top, folders, files in os.walk(ROOT):
        folders[:] = [f for f in folders if f not in {".git", "target", "node_modules"}]
        if top.endswith(".d"):
            out += [(Path(top) / f).relative_to(ROOT).as_posix() for f in files]
    return out


def write() -> None:
    """Write each joined file that is not up to date."""
    for name, text in joined(here(), text_of).items():
        path = ROOT / name
        if not path.is_file() or text_of(name) != text:
            new = path.with_name(f".{path.name}.{os.getpid()}")
            new.write_text(text, encoding="utf-8")
            new.replace(path)
    for command in made(commands=True):
        run(*command.split())


async def start(words: list[str]) -> tuple[int, str]:
    """Run a program; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    task = await asyncio.create_subprocess_exec(*words, cwd=ROOT, stdout=pipe, stderr=pipe)
    out, err = await task.communicate()
    return task.returncode or 0, (err if task.returncode else out).decode()


def run(*words: str, must: bool = True) -> str:
    """Return the output of a program; a failure stops this tool when it must work."""
    code, text = asyncio.run(start(list(words)))
    if code and must:
        sys.exit(text)
    return "" if code else text


def faults() -> list[str]:
    """Return the faults of the parts."""
    out = []
    for name, files in plan(here()).items():
        suffix = Path(name).suffix
        for part in files:
            text = text_of(part)
            if part != files[0] and not (NAME.fullmatch(Path(part).name) and part.endswith(suffix)):
                out.append(f"{part}: the name must be WRITER{suffix}")
            if not text.endswith("\n") or re.search(r"(?m)^(<{7}|={7}$|>{7})", text):
                out.append(f"{part}: empty, no last line end, or a merge conflict")
        if suffix == ".md" and text_of(files[0]).splitlines().count(MARK) != 1:
            out.append(f"{files[0]}: needs one line {MARK}")
        if suffix == ".toml" and not out:
            tomllib.loads(join(name, [text_of(n) for n in files]))
    steps = [p.name for p in (ROOT / "tools/gate.d").glob("*")]
    bad = [n for n in steps if not re.fullmatch(r"\d\d-[a-z0-9-]+\.sh", n)]
    out += [f"tools/gate.d/{n}: the name must be NN-WRITER.sh" for n in bad]
    return out + (in_git() if (ROOT / ".git").exists() else [])


def in_git() -> list[str]:
    """Return the joined files that are in git; in a release, those that are not or are old."""
    names, ref = made(), os.environ.get("GITHUB_REF", "")
    held = run("git", "ls-files", "--", *names).split()
    if os.environ.get("RICEMATH_RELEASE") or RELEASE.match(ref):
        there = [n for n in names if (ROOT / n).exists()]
        lost = [
            n for n in there if n not in held and not (n[-1] == "/" and run("git", "ls-files", n))
        ]
        old = [n for n in held if run("git", "show", f":{n}") != text_of(n)]
        bad = old + (lost if held or "/tags/" in ref else [])
        return [f"{n}: run python3 -I tools/parts.py --release" for n in bad]
    seen = run("git", "check-ignore", "--no-index", "--", *names, must=False).split()
    out = [f"{n}: no task commits it: git rm --cached {n}" for n in held]
    return out + [f"{n}: add the line /{n} to .gitignore" for n in names if n not in seen]


def release() -> None:
    """Write the joined files and add them to git: only for a release branch."""
    write()
    if (ROOT / "docs/bibliography/functions.toml").is_file():
        run(sys.executable, "-I", "tools/bibliography.py", "--write")
    names = [n for n in made() if n not in MADE or (ROOT / n).is_file()]
    run("git", "add", "-f", "--", *names)


def fold(folder: str) -> None:
    """Move the parts of a folder into its frame: only for one task alone, after a release."""
    frame, *parts = next(v for v in plan(here()).values() if Path(v[0]).parent == Path(folder))
    first = text_of(frame).replace(MARK, f"{MARK}\n{MARK}")
    text = join(frame, [first, *map(text_of, parts)])
    (ROOT / frame).write_text(text, encoding="utf-8")
    for part in parts:
        (ROOT / part).unlink()


def main(word: str = "", name: str = "") -> None:
    """Run one command."""
    if word == "--check":
        bad = faults()
        if bad:
            sys.exit("\n".join(bad))
        print(f"parts: ok, {len(plan(here()))} joined files")
    elif word == "--show":
        print(joined(here(), text_of)[name], end="")
    elif word == "--develop":
        run("git", "rm", "-q", "--cached", "-r", "--ignore-unmatch", "--", *made())
    elif word == "--fold":
        fold(name)
    elif word in {"--write", "--release"}:
        {"--write": write, "--release": release}[word]()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(*sys.argv[1:])
