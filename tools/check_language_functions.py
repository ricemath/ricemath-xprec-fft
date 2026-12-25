"""Check that each language folder has each function of the C header.

Standard library only. Usage:
  python3 -I tools/check_language_functions.py [--root DIR]
  python3 -I tools/check_language_functions.py --self-test

The function names come from capi/include/*.h (no fixed count). Each language folder is read
as source text (README files only for cobol/). The exceptions are in docs/language-coverage.md.
"""
import re
import shutil
import sys
import tempfile
from pathlib import Path

# Prefixes of the header, removed from a name before the compare (lower case, no "_").
PREFIXES = ("rmxprecfft", "xprecfft", "ricemathxprecfft", "dd")
# Endings that do not change the function: removed from a source name before the compare.
PLAIN_ENDINGS = ("f32", "with", "batch", "detail")
# Endings of the form with an uncertainty. Compared apart: "fft_u" needs one of these.
UNCERTAIN_ENDINGS = ("u", "propagate", "uncertainty", "withuncertainty", "withstddev")
# Functions that a user does not call: the work length of each transform.
NOT_CALLED = {
    "fft_scratch_len": "work length",
    "convolve_scratch_len": "work length",
    "czt_scratch_len": "work length",
    "deconvolve_scratch_len": "work length",
}
# Folders that hold tests, examples or build output: not source of the language.
SKIP_DIRS = {"tests", "test", "t", "examples", "example", "package-tests", "node_modules",
             "target", "build", ".build", "obj", "bin", "man"}
SRC_EXT = {
    "go": {".go"}, "python": {".py"}, "wasm": {".rs", ".ts", ".js", ".mjs"},
    "r": {".R", ".r", ".c", ".h"}, "perl": {".pm", ".pl", ".xs"}, "java": {".java"},
    "csharp": {".cs"}, "ada": {".ads", ".adb"}, "fortran": {".f90", ".F90"},
    "matlab": {".m", ".c", ".h"}, "excel": {".ts", ".js", ".json"},
    "excel-xll": {".c", ".h", ".cpp"}, "cobol": {".cob", ".cbl", ".cpy", ".md"},
}
LANGS = list(SRC_EXT)
# Words that are a keyword of the language: they are not a function name there.
KEYWORDS = {
    "perl": {"sub"}, "ada": {"new"}, "java": {"new"}, "csharp": {"new"},
    "wasm": {"new"}, "excel": {"new"}, "excel-xll": {"new"}, "cobol": {"new"},
}
WORD = re.compile(r"[A-Za-z][A-Za-z0-9_]*")
HEADER_FN = re.compile(r"\b(rm_xprecfft_[a-z0-9_]+)\s*\(")


def header_functions(root):
    """Names of the C functions, prefix removed. Error when none is found."""
    names = []
    for h in sorted((root / "capi" / "include").glob("*.h")):
        for m in HEADER_FN.finditer(h.read_text(encoding="utf-8")):
            n = m.group(1)[len("rm_xprecfft_"):]
            if n not in names:
                names.append(n)
    if not names:
        raise SystemExit("ERROR: no function name found in capi/include/*.h")
    return names


def source_files(root, lang):
    base = root / lang
    out = []
    for p in sorted(base.rglob("*")):
        rel = p.relative_to(base).parts
        if not p.is_file() or any(d in SKIP_DIRS for d in rel[:-1]):
            continue
        if lang == "cobol":
            ok = p.suffix in SRC_EXT[lang] and (p.suffix != ".md" or p.name == "README.md")
        else:
            ok = p.suffix in SRC_EXT[lang] and p.name != "README.md"
        if ok:
            out.append(p)
    return out


def norm(s):
    return s.replace("_", "").lower()


def forms(ident):
    """The (plain, uncertain) names that one source word can stand for."""
    s = norm(ident)
    for pre in PREFIXES:
        if s.startswith(pre) and len(s) > len(pre):
            s = s[len(pre):]
            break
    plain, unc = set(), set()
    todo = [s]
    while todo:
        t = todo.pop()
        if t in plain:
            continue
        plain.add(t)
        for e in PLAIN_ENDINGS:
            if t.endswith(e) and len(t) > len(e):
                todo.append(t[: -len(e)])
    for t in list(plain):
        for e in UNCERTAIN_ENDINGS:
            if t.endswith(e) and len(t) > len(e):
                unc.add(t[: -len(e)] + "|u")
    return plain, unc


def words_of(root, lang):
    seen = set()
    for p in source_files(root, lang):
        text = p.read_text(encoding="utf-8", errors="replace")
        seen.update(w for w in WORD.findall(text) if w not in KEYWORDS.get(lang, ()))
    plain, unc = set(), set()
    for w in seen:
        a, b = forms(w)
        plain |= a
        unc |= b
    return plain, unc


def present(name, plain, unc):
    if name.endswith("_u"):
        return norm(name[:-2]) + "|u" in unc
    return norm(name) in plain


def parse_exceptions(root):
    """Rows (language, function, reason) of the table in docs/language-coverage.md."""
    path = root / "docs" / "language-coverage.md"
    rows = []
    if not path.exists():
        return rows
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if len(cells) < 3 or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
            continue
        rows.append((cells[0], cells[1], "|".join(cells[2:]).strip()))
    return rows


BAD_REASONS = ("not written yet", "todo", "tbd", "not yet", "later", "missing", "")


def check_rows(rows, funcs):
    """Errors for malformed exception rows."""
    errors = []
    for lang, fn, reason in rows:
        if lang not in LANGS:
            errors.append(f"exception names an unknown language: {lang}")
        elif fn != "*_f32" and fn not in funcs:
            errors.append(f"exception for {lang} names an unknown function: {fn}")
        if reason.lower().strip(". ") in BAD_REASONS:
            errors.append(f"exception {lang} {fn}: reason '{reason}' is not a reason")
    return errors


def check_lang(root, lang, called, excused):
    """Return (errors, report line) for one language folder."""
    plain, unc = words_of(root, lang)
    errors, have = [], 0
    for f in called:
        ok = present(f, plain, unc)
        if ok and f in excused:
            errors.append(f"{lang}: exception for {f} is not needed: the function is there")
        elif not ok and f not in excused:
            errors.append(f"{lang}: function {f} is absent")
        have += ok
    return errors, f"{lang}: {have} of {len(called)} functions found, {len(excused)} exceptions"


def check(root):
    """Return (list of error lines, list of report lines)."""
    funcs = header_functions(root)
    called = [f for f in funcs if f not in NOT_CALLED]
    rows = parse_exceptions(root)
    errors, report = check_rows(rows, funcs), []
    for lang in LANGS:
        if not (root / lang).is_dir():
            errors.append(f"{lang}: folder is missing")
            continue
        excused = {fn for (lg, fn, _) in rows if lg == lang}
        errs, line = check_lang(root, lang, called, excused)
        errors += errs
        report.append(line)
    return errors, report


def self_test():
    """Copy one folder, remove one function, expect the check to name it."""
    root = Path(__file__).resolve().parent.parent
    victims = {"go": "amplitude_phase_uncertainty", "python": "deconvolve_u"}
    for lang, fn in victims.items():
        with tempfile.TemporaryDirectory() as tmp:
            t = Path(tmp)
            (t / "capi").mkdir()
            shutil.copytree(root / "capi" / "include", t / "capi" / "include")
            (t / "docs").mkdir()
            shutil.copy(root / "docs" / "language-coverage.md", t / "docs" / "language-coverage.md")
            for l in LANGS:
                shutil.copytree(root / l, t / l, ignore=shutil.ignore_patterns("target", "node_modules"))
            errs, _ = check(t)
            if errs:
                print("self-test: the copy is not clean:", errs[0])
                return 1
            table = t / "docs" / "language-coverage.md"
            keep = table.read_text(encoding="utf-8")
            table.write_text(keep + f"| {lang} | {fn} | the name differs |\n", encoding="utf-8")
            errs, _ = check(t)
            table.write_text(keep, encoding="utf-8")
            if not any("is not needed" in e for e in errs):
                print("self-test FAIL: an exception for a function that is there was accepted")
                return 1
            plain, unc = words_of(t, lang)
            if not present(fn, plain, unc):
                print(f"self-test: {lang} has no {fn}: pick another function")
                return 1
            strip_function(t, lang, fn)
            errs, _ = check(t)
            want = f"{lang}: function {fn} is absent"
            if want not in errs:
                print(f"self-test FAIL: the check did not name {want}")
                return 1
            print(f"self-test ok: {want}")
    # a bad reason and an unneeded exception must fail
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        (t / "capi").mkdir()
        shutil.copytree(root / "capi" / "include", t / "capi" / "include")
        for l in LANGS:
            (t / l).mkdir()
        (t / "docs").mkdir()
        (t / "docs" / "language-coverage.md").write_text(
            "| Language | Function | Other name or reason |\n|---|---|---|\n"
            "| go | fft | not written yet |\n", encoding="utf-8")
        errs, _ = check(t)
        if not any("is not a reason" in e for e in errs):
            print("self-test FAIL: 'not written yet' was accepted")
            return 1
    print("self-test ok")
    return 0


def strip_function(root, lang, fn):
    """Rename every source word that stands for fn, in the copy."""
    for p in source_files(root, lang):
        text = p.read_text(encoding="utf-8", errors="replace")

        def sub(m):
            a, b = forms(m.group(0))
            hit = (norm(fn[:-2]) + "|u" in b) if fn.endswith("_u") else (norm(fn) in a)
            return "removed_by_self_test" if hit else m.group(0)

        new = WORD.sub(sub, text)
        if new != text:
            p.write_text(new, encoding="utf-8")


def main(argv):
    if "--self-test" in argv:
        return self_test()
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    errors, report = check(root)
    for line in report:
        print(line)
    for e in errors:
        print("FAIL:", e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
