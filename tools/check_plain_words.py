"""Check that each function page of the site has a text "In plain words".

The texts are in docs/pages/functions.md and in docs/pages/plain-words/*.md. A file in
tools/plain-words-todo/ lists names whose text comes with a later task. Standard library only.
"""

import json
import re
import sys
import tempfile
from pathlib import Path

LABEL = "**In plain words:**"
COMMENT = "Volume of the tank from the diameter and the height."
FORMS = ("_batch_u", "_batch", "_propagate", "_u")
NAME = re.compile(r"^[A-Za-z_]\w*(?:(?:::|\.)[A-Za-z_]\w*)*$")
PUB = re.compile(
    r'^\s*pub\s+(?:(?:const|async|unsafe)\s+|extern\s+(?:"[^"\n]+"\s+)?)*fn\s+([a-z_][a-z0-9_]*)',
    re.MULTILINE,
)
ALL_PUBLIC = False  # True when the site also has a page for each public function of src/
SHORTEST, LONGEST = 40, 600
WORK_WORDS = re.compile(r"\b(?:TODO|TBD|tests?/|gate\.sh|later task|see above)", re.IGNORECASE)


def same(text: str) -> str:
    """Return the words of a text in one form, to compare two texts."""
    return " ".join(re.findall(r"[a-z0-9]+", text.lower()))


def spec_names(text: str, stem: str) -> list[str]:
    """Return the function names of one spec file."""
    if text.lstrip().startswith("{"):
        data = json.loads(text)
        return [str(n) for n in data.get("functions") or [data.get("name", stem)]]
    hit = re.search(r"^functions:[ \t]*(.*(?:\n[ \t]*-.*|\n[ \t]+\S.*|\n\])*)", text, re.MULTILINE)
    if hit:
        body = re.sub(r"\s#.*", "", hit[1])
        return re.findall(r"[A-Za-z_][\w:.]*", body)
    hit = re.search(r"^name:[ \t]*(.*(?:\n[ \t]+\S.*)*)", text, re.MULTILINE)
    names = re.findall(r"[A-Za-z_][\w:.]*", re.sub(r"\s#.*|^[|>]", "", hit[1])) if hit else []
    hit = re.search(r"^id:[ \t]*[\"']?([\w.:-]+)", text, re.MULTILINE)
    return names or ([hit[1].split(".")[-1]] if hit else [stem])


def page_names(root: Path) -> set[str]:
    """Return the names that have a function page: from spec/, or each public function of src/."""
    files = sorted(p for p in root.glob("spec/**/*") if p.suffix in (".yaml", ".yml"))
    texts = [
        (re.split(r"^---[ \t]*$", p.read_text("utf-8"), flags=re.MULTILINE), p.stem) for p in files
    ]
    names = {
        n for parts, stem in texts for text in parts if text.strip() for n in spec_names(text, stem)
    }
    if ALL_PUBLIC or not names:
        names |= {n for p in root.glob("src/**/*.rs") for n in PUB.findall(p.read_text("utf-8"))}
    return names


def plain_text(body: str) -> str:
    """Return the text In plain words of a section, else its first paragraph of plain text."""
    hit = re.search(re.escape(LABEL) + r"[ \t]*((?:.+(?:\n|$))*)", body)
    if hit:
        return " ".join(hit[1].split())
    for part in re.split(r"\n[ \t]*\n", body.strip()):
        if re.match(r"[A-Z][a-z]*[ ,]", part):
            return " ".join(part.split())
        if not re.fullmatch(r"`[^`]*`", part.strip()):
            break
    return ""


def sections(text: str) -> list[tuple[list[str], str]]:
    """Return (names of the heading, text In plain words) of each function section."""
    out, names, body, fence = [], [], [], False
    for line in [*text.splitlines(), "# end"]:
        if line.lstrip().startswith(("```", "~~~")):
            fence = not fence
        if fence or not re.match(r"#{1,5}[ \t]", line):
            body.append(line)
            continue
        if names:
            out.append((names, plain_text("\n".join(body))))
        head = re.sub(r"\([^()]*\)", "", line.lstrip("#").replace("`", "")).strip()
        names = [n.strip() for n in re.split(r",\s*(?:and\s+)?|\s+and\s+|\s+/\s+", head)]
        names, body = names if all(NAME.match(n) for n in names) else [], []
    return out


def faults(root: Path) -> list[str]:
    """Return each fault as one line."""
    out, have, seen = [], set(), {}
    page = root / "docs/pages/functions.md"
    files = [page, *sorted(root.glob("docs/pages/plain-words/*.md"))]
    docs = "\n".join(p.read_text(encoding="utf-8") for p in sorted(root.glob("src/**/*.rs")))
    docs = same(" ".join(re.findall(r"^\s*///(.*)$", docs, re.MULTILINE)))
    for path in (p for p in files if p.is_file()):
        for names, text in sections(path.read_text(encoding="utf-8")):
            if text:
                have |= {re.split(r"::|\.", n)[-1] for n in names} | set(names)
            if path == page:
                continue
            where, words = f"{path.name}: {names[0]}", same(text)
            if not SHORTEST <= len(text) <= LONGEST:
                limits = f"{SHORTEST} to {LONGEST}"
                out.append(f"{where}: the text has {len(text)} characters, not {limits}")
            elif words in seen:
                out.append(f"{where}: the same text as {seen[words]}")
            elif words in docs:
                out.append(f"{where}: the text is a copy of the source comment")
            if WORK_WORDS.search(text):
                out.append(f"{where}: a word about the work on the library")
            seen.setdefault(words, names[0])
    todo = [n for p in root.glob("tools/plain-words-todo/*.txt") for n in p.read_text().split()]
    names = page_names(root)
    low = {n.lower().replace("_", "") for n in have}
    done = {n for n in names if n in have or n.lower().replace("_", "") in low}
    done |= {n for n in names for f in FORMS if n.endswith(f) and n[: -len(f)] in have}
    out += [f"{n}: no text In plain words" for n in sorted(names - done - set(todo))]
    old = [n for n in todo if n not in names - done]
    return out + [f"{n}: is in the todo list and has a text or no page" for n in old]


def self_test() -> None:
    """Show that a missing, an empty, a copied and a repeated text are faults."""
    good = f"### one\n\n{LABEL} Tells you how much water a round tank holds when it is full.\n"
    cases = {
        "characters": f"### one\n\n{LABEL} Volume.\n",
        "no text In": f"### one\n\n{LABEL}\n",
        "source comment": f"### one\n\n{LABEL} {COMMENT}\n",
        "same text": good + good.replace("one", "two"),
    }
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for name in ("src", "docs/pages/plain-words"):
            (root / name).mkdir(parents=True)
        source = f"/// {COMMENT}\npub fn one() {{}}\n"
        (root / "src/lib.rs").write_text(source)
        page = root / "docs/pages/plain-words/a.md"
        page.write_text(good)
        assert faults(root) == [], faults(root)
        for word, text in cases.items():
            page.write_text(text)
            assert any(word in line for line in faults(root)), word


def main() -> None:
    """Run the self-test, then check this repository."""
    self_test()
    root = Path(__file__).resolve().parent.parent
    found = faults(root)
    if found:
        sys.exit("\n".join(["check_plain_words: faults:", *found]))
    print(f"check_plain_words: ok, {len(page_names(root))} function pages")


if __name__ == "__main__":
    main()
