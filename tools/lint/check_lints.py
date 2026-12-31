"""Enforce lint standard v1 and its explicit exception baselines."""

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from collections.abc import Iterator
from pathlib import Path

CONFIGS = {
    ".cargo/config.toml": ('[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", '
        '"N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,"
        "portability-*,readability-*,-bugprone-easily-swappable-parameters,"
        "-readability-identifier-length,-readability-magic-numbers,"
        "-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,"
        "-cert-err33-c,-clang-analyzer-security.insecureAPI."
        "DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
    "tools/lint/tsconfig.lint.json": (
        "{\n"
        '  "compilerOptions": {\n'
        '    "strict": true,\n'
        '    "allowJs": true,\n'
        '    "checkJs": true,\n'
        '    "noEmit": true,\n'
        '    "noUnusedLocals": true,\n'
        '    "noUnusedParameters": true,\n'
        '    "noImplicitReturns": true,\n'
        '    "noFallthroughCasesInSwitch": true,\n'
        '    "exactOptionalPropertyTypes": true,\n'
        '    "noImplicitOverride": true,\n'
        '    "target": "es2022",\n'
        '    "lib": [\n'
        '      "es2022",\n'
        '      "dom"\n'
        "    ],\n"
        '    "module": "nodenext",\n'
        '    "moduleResolution": "nodenext",\n'
        '    "types": []\n'
        "  },\n"
        '  "include": [\n'
        '    "../../wasm/js/*.js",\n'
        '    "../../wasm/js/*.d.ts"\n'
        "  ]\n"
        "}\n"
    ),
}
TABLES = (
    "[workspace.lints.rust]\n"
    'rust_2018_idioms = { level = "deny", priority = -1 }\n'
    'missing_docs = "deny"\n'
    'missing_debug_implementations = "deny"\n'
    'unreachable_pub = "deny"\n'
    'trivial_casts = "deny"\n'
    'trivial_numeric_casts = "deny"\n'
    'unused_qualifications = "deny"\n'
    'unsafe_op_in_unsafe_fn = "deny"\n'
    "\n"
    "[workspace.lints.clippy]\n"
    'all = { level = "deny", priority = -1 }\n'
    'pedantic = { level = "deny", priority = -1 }\n'
    'many_single_char_names = "allow"\n'
    'allow_attributes = "deny"\n'
    'allow_attributes_without_reason = "deny"\n'
    'cognitive_complexity = "deny"\n'
    'dbg_macro = "deny"\n'
    'expect_used = "deny"\n'
    'float_cmp_const = "deny"\n'
    'indexing_slicing = "deny"\n'
    'lossy_float_literal = "deny"\n'
    'multiple_unsafe_ops_per_block = "deny"\n'
    'panic = "deny"\n'
    'print_stderr = "deny"\n'
    'print_stdout = "deny"\n'
    'std_instead_of_core = "deny"\n'
    'todo = "deny"\n'
    'undocumented_unsafe_blocks = "deny"\n'
    'unimplemented = "deny"\n'
    'unreachable = "deny"\n'
    'unwrap_used = "deny"\n'
)


ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules"}


def files(root: Path) -> Iterator[Path]:
    """Walk source files without build output or vendor directories."""
    for directory, folders, names in os.walk(root):
        folders[:] = sorted(folder for folder in folders if folder not in SKIP)
        for name in sorted(names):
            yield Path(directory, name)


def significant(text: str) -> list[str]:
    """Ignore blank lines and standalone configuration comments."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def rust_attributes(text: str) -> Iterator[str]:
    """Extract complete attributes, ignoring comments and ordinary string literals."""
    token = re.compile(r'//[^\n]*|/\*.*?\*/|r(\#*)".*?"\1|"(?:\\.|[^"\\])*"|#\s*!?\s*\[', re.DOTALL)
    position = 0
    while match := token.search(text, position):
        position = match.end()
        if not match.group().startswith("#"):
            continue
        depth = 1
        start = position
        while position < len(text) and depth:
            if text[position] == '"':
                string = re.match(r'"(?:\\.|[^"\\])*"', text[position:], re.DOTALL)
                if string:
                    position += string.end()
                    continue
            depth += (text[position] == "[") - (text[position] == "]")
            position += 1
        yield text[start : position - 1]


def ruff_pairs(root: Path) -> set[tuple[str, str]]:
    """Collect unsuppressed Python diagnostics, using only the standard config."""
    paths = [
        str(path.relative_to(root))
        for path in files(root)
        if path.suffix == ".py" and path.relative_to(root).parts[0] in {"tools", "tests"}
    ]
    executable = shutil.which("ruff")
    if executable is None:
        message = "MISSING TOOL: ruff"
        raise SystemExit(message)
    # Execute the resolved Ruff binary with source paths as arguments, without a shell.
    result = subprocess.run(
        [
            executable,
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "--output-format",
            "json",
            *paths,
        ],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in {0, 1}:
        message = f"ruff failed: {result.stderr.strip()}"
        raise ValueError(message)
    return {
        (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
        for item in json.loads(result.stdout)
    }


def check_cargo(root: Path) -> list[str]:
    """Validate workspace lint inheritance and the unsafe-code prohibition."""
    faults = []
    text = (root / "Cargo.toml").read_text(encoding="utf-8")
    cargo = tomllib.loads(text)
    expected = tomllib.loads(TABLES)["workspace"]["lints"]
    if cargo.get("workspace", {}).get("lints") != expected:
        faults.append("check_lints: Cargo.toml: workspace lint tables differ from standard v1")
    sections = re.findall(r"(?ms)^\[workspace\.lints\.(?:rust|clippy)\]\n.*?(?=^\[|\Z)", text)
    if significant("\n".join(sections)) != significant(TABLES):
        faults.append("check_lints: Cargo.toml: workspace lint table text or order differs")
    for path in files(root):
        if path.name == "Cargo.toml":
            cargo = tomllib.loads(path.read_text(encoding="utf-8"))
            if cargo.get("lints") != {"workspace": True}:
                name = path.relative_to(root).as_posix()
                faults.append(f"check_lints: {name}: expected only [lints] workspace = true")
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    if not re.search(r"^#!\[forbid\(unsafe_code\)\]$", lib, re.MULTILINE):
        faults.append("check_lints: src/lib.rs: missing forbid(unsafe_code)")
    return faults


def check_configs(root: Path) -> list[str]:
    """Compare fixed configuration texts with the standard."""
    faults = []
    for name, expected in CONFIGS.items():
        actual = (root / name).read_text(encoding="utf-8")
        equal = (
            json.loads(actual) == json.loads(expected)
            if name.endswith(".json")
            else significant(actual) == significant(expected)
        )
        if not equal:
            faults.append(f"check_lints: {name}: configuration differs from standard v1")
    return faults


def rust_exceptions(text: str, name: str, faults: list[str]) -> int:
    """Count expected lints and reject forbidden or unexplained attributes."""
    count = 0
    for attribute in rust_attributes(text):
        if re.search(r"\ballow\s*\(", attribute):
            faults.append(f"check_lints: {name}: allow attribute is forbidden")
        for match in re.finditer(r"\bexpect\s*\((.*?)\)", attribute, re.DOTALL):
            body = match.group(1)
            if not re.search(r'\breason\s*=\s*"', body):
                faults.append(f"check_lints: {name}: expect attribute needs a reason string")
            lints = re.split(r"\breason\s*=", body)[0]
            count += len([lint for lint in lints.split(",") if lint.strip()])
    return count


def source_counts(root: Path, faults: list[str]) -> dict[str, int]:
    """Collect source suppression counts and report forbidden Python comments."""
    counts = {}
    marker_suffixes = {".rs", ".c", ".h", ".cpp", ".hpp", ".js", ".mjs", ".go"}
    for path in files(root):
        if path.suffix not in marker_suffixes | {".py"}:
            continue
        name = path.relative_to(root).as_posix()
        text = path.read_text(encoding="utf-8")
        count = rust_exceptions(text, name, faults) if path.suffix == ".rs" else 0
        if path.suffix == ".py" and re.search(r"#\s*noqa\b", text, re.IGNORECASE):
            faults.append(f"check_lints: {name}: noqa comment is forbidden")
        if path.suffix in marker_suffixes:
            comments = re.findall(r"//[^\n]*|/\*.*?\*/", text, re.DOTALL)
            count += sum(
                len(re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", c))
                for c in comments
            )
        if count:
            counts[name] = count
    return counts


def check_counts(root: Path) -> list[str]:
    """Require exact agreement between suppression counts and the baseline."""
    faults = []
    counts = source_counts(root, faults)
    baseline = {}
    text = (root / "tools/lint/baseline.txt").read_text(encoding="utf-8")
    for line in significant(text):
        name, count = line.split()
        if name in baseline or int(count) <= 0:
            faults.append("check_lints: tools/lint/baseline.txt: duplicate or nonpositive entry")
        baseline[name] = int(count)
    for name in sorted(counts.keys() | baseline.keys()):
        actual, expected = counts.get(name, 0), baseline.get(name, 0)
        if actual != expected:
            faults.append(
                f"check_lints: {name}: exception count {actual} differs from baseline {expected}"
            )
    return faults


def check_python(root: Path) -> list[str]:
    """Validate the Python baseline schema and its exact diagnostic pairs."""
    name = "tools/lint/ruff-baseline.toml"
    baseline = tomllib.loads((root / name).read_text(encoding="utf-8"))
    faults = []
    if (
        set(baseline) != {"extend", "lint"}
        or baseline.get("extend") != "ruff.toml"
        or set(baseline.get("lint", {})) != {"extend-per-file-ignores"}
    ):
        faults.append(f"check_lints: {name}: unexpected baseline keys")
    pairs = {
        (path, code)
        for path, codes in baseline.get("lint", {}).get("extend-per-file-ignores", {}).items()
        for code in codes
    }
    if pairs != ruff_pairs(root):
        faults.append(f"check_lints: {name}: Python (file, code) pairs differ from ruff")
    return faults


def check(root: Path) -> list[str]:
    """Return every violation of the lint standard for a repository copy."""
    faults = []
    try:
        for validate in (check_cargo, check_configs, check_counts, check_python):
            faults.extend(validate(root))
    except (OSError, ValueError, KeyError, TypeError) as error:
        faults.append(f"check_lints: configuration: {error}")
    return faults


def self_test() -> list[str]:
    """Given a valid copy, reject each specified regression independently."""
    with tempfile.TemporaryDirectory(prefix="dimensional-lint-") as directory:
        root = Path(directory) / "repo"
        shutil.copytree(
            ROOT, root, ignore=shutil.ignore_patterns(*SKIP, "__pycache__", ".ruff_cache")
        )
        faults = check(root)
        if faults:
            return faults
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lint_probe.rs",
                lambda text: (
                    text + '#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        mutations.extend(
            [
                ("src/lint_probe.rs", lambda text: text + "#[cfg_attr(test, allow(dead_code))]\n"),
                ("src/lint_probe.rs", lambda text: text + "#[expect(dead_code)]\n"),
                (
                    "src/lint_probe.rs",
                    lambda text: text + '#[expect(dead_code, unused_imports, reason = "x")]\n',
                ),
                ("src/lib.rs", lambda text: text.replace("#![forbid(unsafe_code)]", "")),
                (
                    "tools/lint/clippy.toml",
                    lambda text: text.replace("threshold = 20", "threshold = 21"),
                ),
                ("tools/lint/baseline.txt", lambda text: text + "src/missing.rs 1\n"),
                ("tools/lint/ruff-baseline.toml", lambda text: "unexpected = true\n" + text),
            ]
        )
        for name, mutate in mutations:
            path = root / name
            existed = path.exists()
            original = path.read_text() if existed else ""
            path.write_text(mutate(original))
            rejected = check(root)
            if existed:
                path.write_text(original)
            else:
                path.unlink()
            if not rejected:
                return [f"check_lints: {name}: self-test mutation was accepted"]
    return []


def main() -> int:
    """Check the current tree or exercise the mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    faults = self_test() if args.self_test else check(ROOT)
    if faults:
        print("\n".join(faults))
        return 1
    total = sum(
        int(line.split()[1]) for line in significant((ROOT / "tools/lint/baseline.txt").read_text())
    )
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
