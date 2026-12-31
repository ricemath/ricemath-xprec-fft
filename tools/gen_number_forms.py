"""Write the number forms of each public function: `name_f32` and `name_ratio`, and their list.

usage, always with `python3 -I tools/gen_number_forms.py`:
  --write MODULE...     write the files of these modules (`sizes` is src/sizes.rs)
  --check [--complete]  compare the files with the code (complete: each module has a list)
  --join                write docs/number-forms.tsv from the lists of the modules

A person edits only docs/number-forms/MODULE.tsv, and there only these columns:
  formula  the exact formula, when the function has only + - * / and whole powers and no cases:
           `8 * size / (rate * use)`. `name_ratio` then gives a `Fraction`. Without a formula it
           gives the `f64` result of the plain function.
  example  arguments of the plain function that give a result: `4e12, 1e9, 0.8`, `&[1.0, 2.0], 3`,
           `&mut [0.0; 3]`, `()` for no argument. The generated tests use them.
  reason   why a form is missing, for example `uncertain: the result is a whole number`.
           To switch a form off, write `-` in its column and a reason.
A line `# expect: clippy::similar_names` below the first line puts this lint exception in the file.
A cell with `?` needs a person. The tool writes src/generated/MODULE.rs and the other columns.
"""

from __future__ import annotations

import ast
import re
import sys
from fractions import Fraction
from functools import cache
from operator import add, mul, sub, truediv
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = [
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
]
HEAD = "\t".join(COLUMNS) + "\n"
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)(<[^(]*>)?\(", re.MULTILINE)
WHOLE = {"u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize"}
KNOWN = {"Result", "Option", "Error", "Some", "None", "Self"}
METHODS = {ast.Add: "add", ast.Sub: "sub", ast.Mult: "mul", ast.Div: "div"}
EXACT = {ast.Add: add, ast.Sub: sub, ast.Mult: mul, ast.Div: truediv}
BIG = "9_007_199_254_740_993_i64"
LIMIT = 2**63
WIDTH = 100


class Param(NamedTuple):
    """One parameter: its name, its type with `f64` for a generic number, and its kind."""

    name: str
    type: str
    kind: str


class Function(NamedTuple):
    """One public function of a module."""

    name: str
    params: list[Param]
    result: str
    generic: bool
    docs: str

    def reals(self) -> list[Param]:
        """Return the parameters that take a real number."""
        return [p for p in self.params if p.kind in ("real", "list")]


def split_top(text: str) -> list[str]:
    """Split at the commas that are outside of all brackets."""
    parts, depth = [""], 0
    for ch in text.replace("->", "\0"):
        depth += (ch in "<[({") - (ch in ">])}")
        if ch == "," and depth == 0:
            parts.append("")
        else:
            parts[-1] += ch
    return [p.strip().replace("\0", "->") for p in parts if p.strip()]


def closing(text: str, start: int) -> int:
    """Return the place after the bracket that closes the bracket before `start`."""
    depth = 1
    while depth and start < len(text):
        depth += (text[start] in "([{") - (text[start] in ")]}")
        start += 1
    return start


def kind_of(type_: str) -> str:
    """Return how a form handles a parameter of this type."""
    if type_ == "f64":
        return "real"
    if type_ == "&[f64]":
        return "list"
    if type_ == "&mut [f64]":
        return "out"
    if type_ in WHOLE:
        return "whole"
    return "other" if re.search(r"\bf64\b|\bFn", type_) else "same"


@cache
def names_of(root: Path) -> set[str]:
    """Return each word and each `fn NAME` in src/, without comments and generated files."""
    files = [p for p in root.rglob("*.rs") if p.parent.name != "generated"]
    code = "\n".join(re.sub(r"//[^\n]*", "", p.read_text(encoding="utf-8")) for p in files)
    return set(re.findall(r"\w+", code)) | set(re.findall(r"\bfn \w+", code))


def read_module(module: str) -> list[Function]:
    """Return the public functions of a module, without the forms of a function."""
    names = names_of(ROOT / "src")
    text = (ROOT / f"src/{module}.rs").read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    found = []
    for m in FUNCTION.finditer(text):
        if FORM.search(m[1]) and "fn " + FORM.sub("", m[1]) in names:
            continue
        end = closing(text, m.end())
        result = re.match(r"\s*(?:->\s*(.*?))?\s*(?:where\b.*?)?\{", text[end:], re.DOTALL)
        number = re.search(r"\b([A-Z]\w*)\s*:\s*[\w:]*(?:Float|Real|Scalar)\b", m[2] or "")
        params = []
        for part in split_top(text[m.end() : end - 1]):
            name, type_ = (" ".join(x.split()) for x in part.split(":", 1))
            type_ = re.sub(rf"\b{number[1]}\b", "f64", type_) if number else type_
            params.append(Param(name.removeprefix("mut "), type_, kind_of(type_)))
        out = " ".join((result[1] or "()").split()) if result else "()"
        out = re.sub(rf"\b{number[1]}\b", "f64", out) if number else out
        docs = text[: m.start()].rsplit("\n\n", 1)[-1]
        found.append(Function(m[1], params, out, bool(number), docs))
    return found


def number(text: str) -> Fraction | None:
    """Return the exact value of a decimal text or of a calculation with decimal texts."""

    def value(node: ast.expr) -> Fraction:
        if isinstance(node, ast.BinOp) and type(node.op) in EXACT:
            return EXACT[type(node.op)](value(node.left), value(node.right))
        return Fraction(ast.get_source_segment(plain, node) or "")

    plain = re.sub(r"_|f64", "", text).strip()
    try:
        return value(ast.parse(plain, mode="eval").body)
    except (SyntaxError, ValueError):
        return None


def items_of(text: str) -> list[str]:
    """Return the numbers of a list: `&[1.0, 2.0]` or `&[1.0; 10]`."""
    inner = text.strip("&[] ")
    if ";" in inner:
        item, count = inner.split(";")
        return [item] * int(count)
    return split_top(inner)


def example_of(f: Function, text: str) -> list[str] | None:
    """Return the arguments of an example, or None when they do not fit the parameters."""
    args = [] if text == "()" else split_top(text)
    if len(args) != len(f.params) or not text:
        return None
    for p, arg in zip(f.params, args, strict=True):
        items = items_of(arg) if p.kind == "list" else [arg]
        if p.kind in ("real", "list") and any(number(x) is None for x in items):
            return None
        if p.kind == "out" and not re.fullmatch(r"&mut \[0\.0; \d+\]", arg):
            return None
        if (
            p.kind in ("same", "whole", "other")
            and re.fullmatch(r"&?[a-z]\w*", arg)
            and arg not in ("true", "false")
        ):
            return None
    return args


def example_from_docs(f: Function) -> str:
    """Return the arguments of the first call in the documentation, or `?`."""
    if not f.params:
        return "()"
    docs = re.sub(r"^\s*///", "", f.docs, flags=re.MULTILINE)
    for m in re.finditer(rf"\b{f.name}\(", docs):
        text = " ".join(docs[m.end() : closing(docs, m.end()) - 1].split())
        text = re.sub(r"\bricemath_\w+::", "crate::", text)
        if example_of(f, text):
            return ", ".join(split_top(text))
    return "?"


def row_of(f: Function, old: dict[str, str]) -> dict[str, str]:
    """Return the line of a function. The formula, example and reason come from the old line."""
    old = {k: v for k, v in old.items() if v != "?"}
    row = {c: old.get(c, "") for c in COLUMNS} | {"function": f.name}
    other = any(p.kind == "other" for p in f.params)
    odd = any(re.search(r"Measured|\bFn|Option<&\[", p.type) for p in f.params)
    blocked = (
        odd
        or (other and not f.reals())
        or (f.result.startswith("Result") and not f.result.endswith(", Error>"))
    )
    real = bool(f.reals() or other or re.search(r"\bf64\b", f.result))
    f32 = "native" if f.generic else "-" if blocked or not real else "rounded"
    ratio = "-" if f32 == "-" or not (f.reals() or row["formula"]) else "rounded"
    ratio = "exact" if row["formula"] else ratio
    off = [c for c in ("f32", "ratio") if row["reason"] and old.get(c) == "-"]
    row |= {"f64": "yes" if real else "-", "f32": f32, "ratio": ratio} | dict.fromkeys(off, "-")
    row["uncertain"] = "yes" if f"{f.name}_u" in names_of(ROOT / "src") else "-"
    row["integer"] = "-" if row["ratio"] == "-" else "yes"
    if "-" in (row["f32"], row["ratio"], row["uncertain"]):
        row["reason"] = row["reason"] or reason_of(f, real=real, blocked=blocked)
    if row["ratio"] != "-" or row["f32"] == "rounded":
        row["example"] = row["example"] or example_from_docs(f)
    return row


def reason_of(f: Function, *, real: bool, blocked: bool) -> str:
    """Return the reason for a missing form when the signature shows it, else `?`."""
    if not real:
        return "no real number"
    if blocked:
        return "?"
    if not f.reals():
        return "no real parameter"
    inner = re.sub(r"^Result<(.*), Error>$", r"\1", f.result)
    return "uncertain: the result is not a real number" if inner in {*WHOLE, "bool"} else "?"


class Formula:
    """Turns an exact formula into checked operations, one in each line."""

    def __init__(self, f: Function) -> None:
        """Keep the kinds of the parameters."""
        self.kinds = {p.name: p.kind for p in f.params}
        self.lines: list[str] = []

    def step(self, text: str) -> str:
        """Add a line and return the name of its value."""
        self.lines.append(f"        let t{len(self.lines)} = {text}?;")
        return f"t{len(self.lines) - 1}"

    def value(self, node: ast.expr) -> str:
        """Return the Rust value of a part of the formula."""
        if isinstance(node, ast.Constant) and isinstance(node.value, int):
            return self.step(f"number::whole({node.value:_}_i64)")
        if isinstance(node, ast.Name) and self.kinds.get(node.id) == "whole":
            return self.step(f"number::whole({node.id})")
        if isinstance(node, ast.Name) and self.kinds.get(node.id) == "real":
            return node.id
        if isinstance(node, ast.BinOp) and type(node.op) in METHODS:
            left, right = self.value(node.left), self.value(node.right)
            return self.step(f"{left}.checked_{METHODS[type(node.op)]}({right})")
        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Pow):
            base, power = self.value(node.left), ast.literal_eval(node.right)
            out = base
            for _ in range(power - 1):
                out = self.step(f"{out}.checked_mul({base})")
            return out
        message = (
            f"gen_number_forms: a formula has only + - * / and whole powers: {ast.unparse(node)}"
        )
        raise SystemExit(message)

    def text(self, formula: str) -> list[str]:
        """Return the lines of the exact calculation."""
        last = self.value(ast.parse(formula, mode="eval").body)
        return ["    let value = || {", *self.lines, f"        Some({last})", "    };"]


def signature(f: Function, form: str, params: list[str], result: str) -> str:
    """Return the first line of a form, or more lines when it is long."""
    head = "" if result.startswith("Result") else "#[must_use]\n"
    limit = ROOT / "tools/lint/clippy.toml"
    found = (
        re.search(r"too-many-arguments-threshold = (\d+)", limit.read_text(encoding="utf-8"))
        if limit.is_file()
        else None
    )
    if len(params) > (int(found[1]) if found else 7):
        head += (
            '#[expect(clippy::too_many_arguments, reason = "the plain form has the same inputs")]\n'
        )
    line = f"pub fn {f.name}_{form}({', '.join(params)}) -> {result} {{"
    if len(line) <= WIDTH:
        return head + line
    return (
        head
        + f"pub fn {f.name}_{form}(\n"
        + "".join(f"    {p},\n" for p in params)
        + f") -> {result} {{"
    )


def single_result(f: Function, *, fallible: bool) -> tuple[str, str]:
    """Return the result type of the `_f32` form and the lines that make it from `value`."""
    inner = re.sub(r"^Result<(.*), Error>$", r"\1", f.result)
    checked = fallible or inner != f.result
    if inner == "f64":
        return (
            ("Result<f32, Error>", "number::single(value)")
            if checked
            else ("f32", "number::rounded(value)")
        )
    if inner == "Option<f64>":
        end = "value.map(number::rounded)"
        return ("Result<Option<f32>, Error>", f"Ok({end})") if checked else ("Option<f32>", end)
    if parts := re.fullmatch(r"\((f64(?:, f64)+)\)", inner):
        n = len(split_top(parts[1]))
        cast = "single" if checked else "rounded"
        end = "(" + ", ".join(f"number::{cast}(value.{i}){'?' * checked}" for i in range(n)) + ")"
        kind = f"({', '.join(['f32'] * n)})"
        return (f"Result<{kind}, Error>", f"Ok({end})") if checked else (kind, end)
    return (f"Result<{inner}, Error>", "Ok(value)") if checked else (inner, "value")


def body_of(f: Function, form: str) -> tuple[list[str], list[str], list[str]]:
    """Return the parameters of a form, its first lines, and the plain arguments."""
    params, lines, args = [], [], []
    single = form == "f32"
    lists = [p for p in f.params if p.kind == "list" or (p.kind == "out" and single)]
    work = "work_f64" if any(p.name == "work" for p in f.params) else "work"
    for p in f.params:
        if p in lists:
            last = f"_{work}" if p is lists[-1] else work
            call = f"widen({p.name}, {work})" if single else f'fill({p.name}, {work}, "{p.name}")'
            lines.append(f"    let ({p.name}_f64, {last}) = number::{call}?;")
            slot = "&mut " if p.kind == "out" else "&"
            params.append(f"{p.name}: {slot}[{'f32' if single else 'impl ExactNumber'}]")
            args.append(f"{p.name}_f64")
        elif p.kind == "real":
            params.append(f"{p.name}: {'f32' if single else 'impl ExactNumber'}")
            exact = f'number::real({p.name}, "{p.name}")?'
            args.append(f"f64::from({p.name})" if single else exact)
        else:
            params.append(f"{p.name}: {p.type}")
            args.append(p.name)
    if lists:
        params.append(f"{work}: &mut [f64]")
    return params, lines, args


def f32_form(f: Function) -> str:
    """Return the text of `name_f32`."""
    params, lines, args = body_of(f, "f32")
    lists = any(line for line in lines)
    result, end = single_result(f, fallible=lists)
    mark = "?" if f.result.startswith("Result") else ""
    call = f"super::{f.name}({', '.join(args)}){mark}"
    lines.append(
        f"    {call};" if end == "Ok(value)" and "<(), " in result else f"    let value = {call};"
    )
    lines += [f"    number::narrow({p.name}_f64, {p.name})?;" for p in f.params if p.kind == "out"]
    lines.append("    Ok(())" if "<(), " in result else f"    {end}")
    text = "It calculates in `f64` and rounds the result one time."
    docs = [f"/// [`{f.name}`](super::{f.name}) with `f32` numbers. {text}"]
    if "f32" not in result and re.search(r"\b(?!Result|Option|Error)[A-Z]\w+", result):
        docs.append("/// The numbers in the result stay `f64`.")
    if any(p.kind == "other" for p in f.params):
        docs.append("/// An array or a structure in the inputs keeps `f64`.")
    if lists:
        docs.append("/// `work` has a place for each number of the lists.")
    if result.startswith("Result"):
        docs += [
            "///",
            "/// # Errors",
            "/// As the plain form, and `NoResult` when the result is outside the range of `f32`.",
        ]
    return "\n".join([*docs, signature(f, "f32", params, result), *lines, "}\n"])


def ratio_form(f: Function, formula: str) -> str:
    """Return the text of `name_ratio`."""
    params, lines, args = body_of(f, "ratio")
    inner = re.sub(r"^Result<(.*), Error>$", r"\1", f.result)
    mark = "?" if inner != f.result else ""
    if formula:
        reals = [p.name for p in f.params if p.kind == "real"]
        lines = [f'    let {n} = number::ratio({n}, "{n}")?;' for n in reals]
        args = [f"number::nearest({p.name})" if p.kind == "real" else p.name for p in f.params]
        lines += [
            "    // The plain form checks the range of the inputs.",
            f"    super::{f.name}({', '.join(args)}){mark};",
        ]
        lines += [*Formula(f).text(formula), "    number::exact(value())"]
        inner = "Fraction"
        text = "gives the exact ratio. No number is rounded"
        error = "`NoResult` when an integer of the calculation does not fit in 128 bits"
    else:
        call = f"super::{f.name}({', '.join(args)})"
        lines.append(f"    {call}" if mark else f"    Ok({call})")
        text = "rounds each ratio one time to `f64` and gives the result of the plain form"
        error = "`Invalid` for an integer that `f64` cannot hold (it is not rounded)"
    docs = [
        f"/// [`{f.name}`](super::{f.name}) with exact numbers: integers and ratios. It {text}."
    ]
    if any(p.kind == "list" for p in f.params):
        docs.append("/// `work` has a place for each number of the lists.")
    docs += [
        "///",
        "/// # Errors",
        f"/// As the plain form, `Invalid` for a ratio with the denominator 0, and {error}.",
    ]
    return "\n".join(
        [*docs, signature(f, "ratio", params, f"Result<{inner}, Error>"), *lines, "}\n"]
    )


def literal(value: Fraction) -> str:
    """Return the Rust text of the nearest `f64`."""
    text, _, power = repr(float(value)).partition("e")
    head, _, tail = text.partition(".")
    sign, head = ("-", head[1:]) if head.startswith("-") else ("", head)
    tail = "_".join(re.findall(r"\d{1,3}", tail or "0"))
    return f"{sign}{int(head):_}.{tail}" + (f"e{int(power)}" if power else "")


def exact_literal(value: Fraction, *, pair: bool = False) -> str:
    """Return the Rust text of an exact number."""
    if max(abs(value.numerator), value.denominator) >= LIMIT:
        message = f"gen_number_forms: use an example with fewer digits than {value}"
        raise SystemExit(message)
    if value.denominator == 1 and not pair:
        return f"{value.numerator:_}_i64"
    return f"({value.numerator:_}, {value.denominator:_})"


def call_args(f: Function, args: list[str], form: str, big: str) -> str:
    """Return the arguments of a form for the test; `big` names the parameter with 2^53 + 1."""
    out = []
    for p, arg in zip(f.params, args, strict=True):
        values = (
            [number(x) or Fraction(0) for x in items_of(arg)] if p.kind in ("real", "list") else []
        )
        pair = p.kind == "list" and any(v.denominator > 1 for v in values)
        texts = {
            "f64": [literal(v) for v in values],
            "wide": [f"f64::from(number::rounded({literal(v)}))" for v in values],
            "f32": [f"number::rounded({literal(v)})" for v in values],
            "ratio": [exact_literal(v, pair=pair) for v in values],
        }[form]
        if big == p.name and texts:
            texts[0] = texts[0] if pair else BIG
        if p.kind == "out":
            out.append(f"&mut {p.name}_{'f32' if form == 'f32' else 'f64'}")
        elif p.kind == "list":
            out.append(f"&[{', '.join(texts)}]")
        else:
            whole = p.kind == "whole" and arg.isdecimal()
            out.append(texts[0] if texts else f"{int(arg):_}" if whole else arg)
    if any(p.kind == "list" or (p.kind == "out" and form == "f32") for p in f.params) and form in (
        "f32",
        "ratio",
    ):
        out.append("&mut [0.0; 64]")
    return ", ".join(out)


def f32_test(f: Function, args: list[str]) -> list[str]:
    """Return the test lines of `name_f32`: it has the bits of the plain form, rounded one time."""
    plain = f"super::super::{f.name}({call_args(f, args, 'wide', '')})"
    lines = [f"        let single = {f.name}_f32({call_args(f, args, 'f32', '')});"]
    result, _ = single_result(f, fallible=any(p.kind in ("list", "out") for p in f.params))
    if "f32" not in result:
        wrap = (
            plain
            if f.result.startswith("Result") or not result.startswith("Result")
            else f"Ok({plain})"
        )
        lines.append(f"        assert_eq!(single, {wrap});")
    elif result == "Option<f32>":
        lines.append(f"        assert_eq!(single, {plain}.map(number::rounded));")
    elif "(" in result or "Option" in result:
        lines.append(
            "        assert!(single.is_ok());"
            if result.startswith("Result")
            else "        let _ = single;"
        )
    else:
        plain = f"{plain}.unwrap()" if f.result.startswith("Result") else plain
        single = "single.unwrap()" if result.startswith("Result") else "single"
        lines.append(f"        assert_eq!({single}.to_bits(), number::rounded({plain}).to_bits());")
    outs = [p.name for p in f.params if p.kind == "out"]
    return lines + [f"        assert_eq!({p}_f32, {p}_f64.map(number::rounded));" for p in outs]


def ratio_test(f: Function, args: list[str], formula: str) -> list[str]:
    """Return the test lines of `name_ratio`: it agrees with the plain form and refuses 2^53 + 1."""
    call = f"{f.name}_ratio({call_args(f, args, 'ratio', '')})"
    plain = f"super::super::{f.name}({call_args(f, args, 'f64', '')})"
    checked = f.result.startswith("Result")
    if formula:
        plain += ".unwrap()" * checked
        return [f"        number::agrees({call}, {plain});"]
    first = f.reals()[0].name
    lines = [f"        assert_eq!({call}, {plain if checked else f'Ok({plain})'});"]
    big = call_args(f, args, "ratio", first)
    if BIG not in big:
        return lines
    return [
        *lines,
        f"        let big = {f.name}_ratio({big});",
        f'        assert_eq!(big.err(), Some(number::refused("{first}")));',
    ]


def tests_of(f: Function, row: dict[str, str]) -> str:
    """Return the test of the forms of one function."""
    args = example_of(f, row["example"])
    if args is None:
        message = (
            f"gen_number_forms: {f.name}: the example does not fit the parameters: {row['example']}"
        )
        raise SystemExit(message)
    lines = []
    for p, arg in zip(f.params, args, strict=True):
        if p.kind == "out":
            size = arg.rsplit(";", 1)[-1].strip(" ]")
            names = f"(mut {p.name}_f64, mut {p.name}_f32)"
            lines += [f"        let {names} = ([0.0; {size}], [0.0; {size}]);"]
    if row["f32"] == "rounded":
        lines += f32_test(f, args)
    if row["ratio"] != "-":
        lines += ratio_test(f, args, row["formula"])
    return "\n".join(["    #[test]", f"    fn {f.name}_forms() {{", *lines, "    }\n"])


def render(
    module: str, functions: list[Function], rows: list[dict[str, str]], notes: list[str]
) -> str:
    """Return the text of src/generated/MODULE.rs, or an empty text when the module has no form."""
    forms, tests = [], []
    for f, row in zip(functions, rows, strict=True):
        if row["f32"] == "rounded":
            forms.append(f32_form(f))
        if row["ratio"] != "-":
            forms.append(ratio_form(f, row["formula"]))
        if (row["f32"] == "rounded" or row["ratio"] != "-") and row["example"] != "?":
            tests.append(tests_of(f, row))
    if not forms:
        return ""
    text = "\n".join(forms)
    code = re.sub(r"//[^\n]*", "", text)
    names = {
        n for n in ("Error", "ExactNumber", "Fraction", "number") if re.search(rf"\b{n}\b", code)
    }
    types = " ".join(p.type for f in functions for p in f.params) + " ".join(
        f.result for f in functions
    )
    here = {
        n
        for n in re.findall(r"\b[A-Z]\w+", types)
        if n not in KNOWN and re.search(rf"\b{n}\b", code)
    }
    head = "// @generated by tools/gen_number_forms.py. Do not edit. "
    head += f"Change docs/number-forms/{module}.tsv.\n"
    head += f"//! The `_f32` and `_ratio` forms of the module `{module}`.\n\n"
    for lint in (note.partition("expect:")[2].strip() for note in notes):
        head += f'#![expect({lint}, reason = "the names are those of the plain forms")]\n'
    head += f"use super::{{{', '.join(sorted(here))}}};\n" if here else ""
    head += f"use crate::{{{', '.join(sorted(names, key=lambda n: (n == 'number', n)))}}};\n\n"
    test = "\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n" + "\n".join(tests) + "}\n"
    return head + text + test


def read_list(module: str) -> tuple[list[str], dict[str, dict[str, str]]]:
    """Return the `# expect:` lines and the lines by function of docs/number-forms/MODULE.tsv."""
    path = LISTS / f"{module}.tsv"
    lines = path.read_text(encoding="utf-8").splitlines()[1:] if path.is_file() else []
    cells = [line.split("\t") for line in lines if not line.startswith("#")]
    notes = [line for line in lines if line.startswith("#")]
    return notes, {c[0]: dict(zip(COLUMNS, c, strict=True)) for c in cells}


def files_of(module: str) -> dict[Path, str]:
    """Return the text of each file of a module as it must be."""
    functions = read_module(module)
    notes, old = read_list(module)
    rows = [row_of(f, old.get(f.name, {})) for f in functions]
    text = HEAD + "".join(f"{x}\n" for x in notes)
    text += "".join("\t".join(r[c] for c in COLUMNS) + "\n" for r in rows)
    forms = render(module, functions, rows, notes)
    source = ROOT / f"src/{module}.rs"
    current = source.read_text(encoding="utf-8")
    link = f'#[rustfmt::skip]\n#[path = "generated/{source.name}"]\nmod forms;\npub use forms::*;\n'
    if forms and link not in current:
        before, mark, after = current.partition("#[cfg(test)]")
        current = before.rstrip() + "\n\n" + link + (f"\n{mark}{after}" if mark else "")
    here = source.parent / f"generated/{source.name}"
    return {LISTS / f"{module}.tsv": text, here: forms, source: current}


def modules() -> list[str]:
    """Return the modules that have a public function."""
    found = [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
    ]
    skip = {"lib", "number"}
    return [m for m in found if m not in skip and "generated/" not in m and read_module(m)]


def joined(listed: list[str]) -> str:
    """Return the text of docs/number-forms.tsv."""
    out = "module\t" + HEAD
    for m in listed:
        lines = (LISTS / f"{m}.tsv").read_text(encoding="utf-8").splitlines()[1:]
        out += "".join(f"{m}\t{line}\n" for line in lines if not line.startswith("#"))
    return out


def check(*, complete: bool) -> None:
    """Compare the files with the code and stop at a fault."""
    listed = sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
    missing = [m for m in modules() if m not in listed]
    bad = [f"{m}: no docs/number-forms/{m}.tsv; run --write {m}" for m in missing if complete]
    for m in listed:
        for path, text in files_of(m).items():
            name = path.relative_to(ROOT).as_posix()
            current = path.read_text(encoding="utf-8") if path.is_file() else ""
            if current != text:
                bad.append(f"{name}: is old; run tools/gen_number_forms.py --write {m}")
            if path.suffix == ".tsv":
                cells = [line.split("\t") for line in text.splitlines() if "?" in line.split("\t")]
                bad += [f"{name}: {c[0]}: replace the `?`" for c in cells]
    lines = JOINED.read_text(encoding="utf-8").splitlines() if JOINED.is_file() else []
    names = {line.split("\t")[0] for line in lines[1:]}
    if (complete or lines) and lines != joined(
        [m for m in listed if complete or m in names]
    ).splitlines():
        bad.append("docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join")
    if bad:
        sys.exit("\n".join(bad))
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the command."""
    args = sys.argv[1:]
    if args[:1] == ["--write"] and args[1:]:
        for m in args[1:]:
            for path, text in files_of(m).items():
                if text:
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text(text, encoding="utf-8")
                elif path.is_file():
                    path.unlink()
    elif args == ["--join"]:
        JOINED.write_text(
            joined([m for m in modules() if (LISTS / f"{m}.tsv").is_file()]), encoding="utf-8"
        )
    elif args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
