"""Check docs/assistant/: an entry for each function, true examples, a word search that finds them.

Usage: PYTHONPATH=python check_assistant.py PACKAGE [--write | --self-test]
PACKAGE is the Python package. --write puts the results of the examples and the copy into it.
"""

import copy
import importlib
import inspect
import json
import math
import re
import sys
import typing
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
DATA, QUESTIONS = "docs/assistant/functions.json", "docs/assistant/questions.tsv"
FORMS = ("_u", "_propagate", "_f32", "_batch", "_exact")
FIELDS = {  # each field of an entry and its type
    "function": str,
    "summary": str,
    "other_names": list,
    "group": str,
    "whole_task": bool,
    "inputs": list,
    "outputs": list,
    "forms": list,
    "example": dict,
    "source": str,
}
WEIGHTS = (("function", 3.0), ("other_names", 3.0), ("summary", 1.0), ("group", 1.0))
COMMON = frozenset(
    re.findall(
        r"\w+",
        "a an and are at be by can do does for from get give has have how i if in is it me my of"
        " on or per that the this to what when which will with",
    )
)
SUMMARY, FIRST, WORD_START, PHRASE = 100, 3, 4, 20.0
OTHER_NAMES, QUESTION_COUNT = range(2, 9), range(20, 51)
Entry = dict[str, typing.Any]
Function = Callable[..., object]


def words(value: object) -> list[str]:
    """Return the words of a text or of a list of texts in lower case."""
    text = " ".join(map(str, value)) if isinstance(value, list) else str(value)
    return re.findall(r"[a-z0-9]+", text.lower())


def public(package: ModuleType) -> dict[str, Function]:
    """Return the plain public functions of the Python package."""
    every = {n: f for n, f in vars(package).items() if inspect.isfunction(f) and n[0] != "_"}
    bases = {n: next((n.removesuffix(e) for e in FORMS if n.endswith(e)), "") for n in every}
    return {n: f for n, f in every.items() if bases[n] not in every}


def build(kind: object, value: object) -> object:
    """Make the argument: an object of names is a record of the package."""
    if isinstance(value, dict) and isinstance(kind, type):
        return kind(**value)
    if isinstance(value, list) and typing.get_args(kind):
        return [build(typing.get_args(kind)[0], x) for x in value]
    return value


def simple(value: object) -> object:
    """Return a result as JSON data: a record is an object of names."""
    record: typing.Any = getattr(value, "_asdict", None)
    if callable(record):
        fields: dict[str, object] = record()
        return {k: simple(v) for k, v in fields.items()}
    if isinstance(value, list | tuple):
        return [simple(x) for x in value]
    return value if isinstance(value, bool | int | float | str | None) else str(value)


def same(a: object, b: object) -> bool:
    """Compare two results; the last digits of a number may differ on another computer."""
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(map(same, a, b))
    if isinstance(a, float) and isinstance(b, int | float):
        return a == b or math.isclose(a, b, rel_tol=1e-12)
    return a == b


def run(function: Function, entry: Entry) -> object:
    """Call the function with the arguments of the example."""
    kinds = typing.get_type_hints(function)
    arguments = entry["example"]["arguments"]
    return simple(function(**{k: build(kinds.get(k), v) for k, v in arguments.items()}))


def search(entries: list[Entry], question: str) -> list[str]:
    """Return the functions in the order of the word search of the MCP server."""
    asked = [w for w in words(question) if w not in COMMON]
    texts = [{f: words(e[f]) for f, _ in WEIGHTS} for e in entries]

    def hit(word: str, there: list[str]) -> bool:
        return any(w == word or (len(word) >= WORD_START and w.startswith(word)) for w in there)

    often = {w: sum(hit(w, t["function"] + t["summary"]) for t in texts) for w in asked}
    order = []
    for entry, text in zip(entries, texts, strict=True):
        score = 0.0
        for word in asked:
            best = max((weight for f, weight in WEIGHTS if hit(word, text[f])), default=0.0)
            score += best * (1 + math.log(1 + len(entries) / (1 + often[word])))
        phrase = " ".join(text["summary"] + text["other_names"])
        if score and len(asked) > 1 and f" {' '.join(asked)} " in f" {phrase} ":
            score += PHRASE
        order.append((-score, entry["function"]))
    return [name for score, name in sorted(order) if score]


def check_entry(entry: Entry, functions: dict[str, Function], groups: set[str]) -> list[str]:
    """Check one entry against the function of the package."""
    name = entry.get("function", "?")
    wrong = [f for f, kind in FIELDS.items() if not isinstance(entry.get(f), kind)]
    if wrong or name not in functions:
        return [f"{name}: {'field ' + ', '.join(wrong) if wrong else 'the package lacks it'}"]
    out = []
    if not 0 < len(entry["summary"]) <= SUMMARY or entry["summary"].startswith("Compute"):
        out.append(
            f"{name}: the summary has 1 to {SUMMARY} characters and starts with the quantity"
        )
    if len(entry["other_names"]) not in OTHER_NAMES:
        out.append(f"{name}: 2 to 8 other names")
    if entry["group"] not in groups:
        out.append(f"{name}: no group {entry['group']}")
    want = list(inspect.signature(functions[name]).parameters)
    if [x.get("name") for x in entry["inputs"]] != want:
        out.append(f"{name}: the inputs are {want}")
    parts = entry["inputs"] + entry["outputs"]
    if not entry["outputs"] or any({"name", "unit", "meaning"} - x.keys() for x in parts):
        out.append(f"{name}: each input and output has name, unit and meaning")
    result = run(functions[name], entry)
    if not same(result, entry["example"].get("result")):
        out.append(f"{name}: the example gives {result}")
    return out


def check(data: Entry, questions: list[list[str]], functions: dict[str, Function]) -> list[str]:
    """Return all faults of the entries and of the questions."""
    entries = data["functions"]
    names = [e.get("function", "?") for e in entries]
    out = (
        [] if names == sorted(set(names)) else ["the entries are not sorted, or one is there twice"]
    )
    out += [f"{n}: no entry" for n in sorted(functions.keys() - set(names))]
    groups = {g["id"] for g in data["groups"]}
    out += [x for e in entries for x in check_entry(e, functions, groups)]
    if len(questions) not in QUESTION_COUNT:
        out.append(f"{len(questions)} questions, not 20 to 50")
    for question, name in questions:
        found = search(entries, question)[:FIRST]
        if name not in found:
            out.append(f"question {question!r}: {name} is not in {found}")
        if name in question:
            out.append(f"question {question!r} has the name of the function")
    return out


def self_test(data: Entry, questions: list[list[str]], functions: dict[str, Function]) -> list[str]:
    """Break one thing at a time; the check must name it."""
    first = data["functions"][0]["function"]
    lost, wrong = copy.deepcopy(data), copy.deepcopy(data)
    del lost["functions"][0]
    wrong["functions"][0]["example"]["result"] = "x"
    cases = [(f"{first}: no entry", lost, questions), (f"{first}: the example", wrong, questions)]
    cases.append(("question 'zzz'", data, [["zzz", first]]))
    return [
        f"self-test: not found: {t}"
        for t, d, q in cases
        if t not in "\n".join(check(d, q, functions))
    ]


def main() -> None:
    """Run the check that the arguments name."""
    package = importlib.import_module(sys.argv[1])
    functions, mode = public(package), sys.argv[2] if sys.argv[2:] else ""
    source, target = ROOT / DATA, ROOT / "python" / sys.argv[1] / "assistant.json"
    data = json.loads(source.read_text(encoding="utf-8"))
    lines = (ROOT / QUESTIONS).read_text(encoding="utf-8").splitlines()
    questions = [x.split("\t") for x in lines if x]
    if mode == "--write":
        for entry in data["functions"]:
            entry["example"]["result"] = run(functions[entry["function"]], entry)
        text = json.dumps(data, indent=1, ensure_ascii=False) + "\n"
        source.write_text(text, encoding="utf-8")
        target.write_text(text, encoding="utf-8")
    errors = (self_test if mode == "--self-test" else check)(data, questions, functions)
    if not target.is_file() or target.read_bytes() != source.read_bytes():
        errors.append(f"{target.name} in the package differs from {DATA}: run --write")
    if errors:
        sys.exit("\n".join(errors))
    print(f"assistant: good, {len(functions)} functions, {len(questions)} questions")


if __name__ == "__main__":
    main()
