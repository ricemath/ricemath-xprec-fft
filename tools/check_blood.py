"""Check the native Blood package policy and fresh test counts, without a compiler."""

import re
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MATH = [
    "exp",
    "exp2",
    "expm1",
    "ln",
    "log1p",
    "log2",
    "log10",
    "pow",
    "sin",
    "cos",
    "sin_cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "cbrt",
    "hypot",
    "erf",
    "erfc",
]
TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"', re.DOTALL)


def clean(text: str, *, strings: bool = False) -> str:
    """Remove comments and, for code checks, string contents."""
    return TOKEN.sub(
        lambda m: " " if strings or not m[0].startswith('"') else m[0], text
    )


def faults(root: Path, version: str) -> list[str]:
    """Return file-specific policy failures for a Blood workspace."""
    out = []
    for path in sorted(root.rglob("*.blood")):
        if ".blood" in path.relative_to(root).parts:
            continue
        text = clean(path.read_text())
        code = clean(text, strings=True)
        reasons = []
        if re.search(r"\bextern\b", code):
            reasons.append("extern is forbidden")
        if path.name == "package.blood" and re.search(r"\bffi\s*:", code):
            reasons.append("ffi is forbidden")
        reasons.extend(package_faults(path, root, text, code, version))
        reasons.extend(source_faults(path, root, code))
        if re.search(r"\b(?:ffi|link|links|link_name|linker_args|libraries|native)\b", code):
            reasons.append("native linkage is forbidden")
        if path.name == "package.blood":
            # The replay may depend only on the native Blood library in this workspace.
            deps = re.sub(
                r'\bDep\s*\{\s*name\s*:\s*"ricemath_xprec_fft"\s*\}',
                "",
                text,
            )
            if re.search(r"\bDep\s*\{", deps):
                reasons.append("only the workspace Blood dependency is permitted")
        out.extend(f"{path}: {reason}" for reason in reasons)
    out.extend(
        f"{path}: native library artifact is forbidden"
        for path in sorted(root.rglob("*"))
        if path.is_file()
        and ".blood" not in path.relative_to(root).parts
        and re.search(r"\.(?:a|so(?:\.\d+)*|dylib|dll|lib|o|obj|rlib|rmeta)$", path.name)
    )
    out.extend(
        f"{root / name}: missing"
        for name in (
            "workspace.blood",
            "xprec_fft/package.blood",
            "check/package.blood",
            "example/package.blood",
            "example/main.blood",
            "bench/package.blood",
        )
        if not (root / name).is_file()
    )
    return out


def package_faults(
    path: Path, root: Path, text: str, code: str, version: str
) -> list[str]:
    """Check the library manifest and compiler pin."""
    reasons = []
    if path.parent == root / "xprec_fft" and path.name == "package.blood":
        if not re.search(r'\bname\s*:\s*"ricemath_xprec_fft"', text):
            reasons.append("name must be ricemath_xprec_fft")
        if not re.search(r'\bversion\s*:\s*"' + re.escape(version) + '"', text):
            reasons.append("version must equal Cargo.toml")
        if not re.search(r"\bcaps\s*:\s*\[\s*\]", code):
            reasons.append("caps must be []")
        if re.search(r"\b(?:deps|test_deps)\s*:", code):
            reasons.append("dependencies are forbidden")
    if path == root / "workspace.blood":
        if not re.search(r'\btoolchain\s*:\s*"0\.0\.25"', text):
            reasons.append("toolchain must be pinned to 0.0.25")
        members = r'\bmembers\s*:\s*\[\s*"xprec_fft"\s*,\s*"check"\s*,\s*"example"\s*,\s*"bench"\s*\]'
        if not re.search(members, text):
            reasons.append("members must be xprec_fft, check, example and bench")
    return reasons


def source_faults(path: Path, root: Path, code: str) -> list[str]:
    """Keep standard math and system capabilities out of the library."""
    reasons = []
    if path.is_relative_to(root / "xprec_fft"):
        if re.search(
            r"\bstd\s*\.\s*(?:\w+\s*\.\s*)*(?:" + "|".join(MATH) + r")\b", code
        ):
            reasons.append("standard math is forbidden")
        if not path.stem.endswith("_tests") and re.search(
            r"\bstd\s*\.\s*sys\s*\.", code
        ):
            reasons.append("non-test system access is forbidden")
    return reasons


def gate_faults(text: str) -> list[str]:
    """Reject native builds, library paths and linkage in the Blood gate part."""
    # Drop shell comments, but keep quoted command arguments and here-document code.
    code = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
    forbidden = (
        r"\b(?:cc|gcc|g\+\+|clang|clang\+\+|rustc|ld|ar|make|cmake|ninja)\s",
        r"\bcargo\s+(?!run\s+--offline\s+--locked\s+--quiet\s+--example\s+blood_table\s*>)[^\n]+",
        r"\b(?:LD_LIBRARY_PATH|DYLD_LIBRARY_PATH|DYLD_FALLBACK_LIBRARY_PATH|LIBRARY_PATH|LIBPATH|LD_PRELOAD|RUSTFLAGS|RICEMATH_XPREC_FFT_LIB)\b",
        r"(?:^|\s)-(?:l|L)\S*",
        r"--(?:link|library)[\w-]*|(?:^|\s)-Wl,",
        r"\b(?:capi|ctypes|dlopen|load_library|link_args)\b",
        r"\.(?:so|dylib|dll|a|lib|rlib|rmeta)\b",
    )
    return ["Blood gate: native build or linkage is forbidden"] if any(
        re.search(pattern, code, re.MULTILINE) for pattern in forbidden
    ) else []


def execution_faults(text: str) -> list[str]:
    """Require one constrained wrapper for every Blood compiler invocation."""
    wrapper = (
        'blood_run() { (cd target/blood/work && ulimit -v 8388608 && '
        'BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@"); }'
    )
    if text.count(wrapper) != 1:
        return ["Blood gate: compiler calls require the offline, memory and priority wrapper"]
    rest = text.replace(wrapper, "")
    for line in rest.splitlines():
        if line.lstrip().startswith("#"):
            continue
        if re.search(r"(?:^|[;&|])\s*(?:env\s+)?blood\s", line):
            return ["Blood gate: compiler calls must use blood_run"]
    return []


ENDINGS = ("_ratio", "_i64", "_u", "_propagate")
NOT_IN = re.compile(r"^Not in this language:(.*)$", re.MULTILINE)


def rust_names(lib: str) -> set[str]:
    """Return the public function names that src/lib.rs exports."""
    names = set()
    for block in re.findall(r"pub use [^;]*;", lib, re.DOTALL):
        bare = re.sub(r"\b\w+::", "", block)
        words = re.findall(r"\b([a-z][a-z0-9_]*)\b", bare)
        names.update(n for n in words if n not in ("pub", "use"))
    return names


def blood_names(sources: list[str]) -> set[str]:
    """Return the public function names of the Blood package."""
    names = set()
    for text in sources:
        names.update(re.findall(r"^pub fn (?:\w+\.)?(\w+)", clean(text), re.MULTILINE))
    return names


def name_faults(lib: str, sources: list[str], page: str) -> list[str]:
    """Name each public function of src/ that is in neither the package nor the page line."""
    found = NOT_IN.search(page)
    line = found[1] if found else ""
    listed = set(re.findall(r"\b[a-z][a-z0-9_]*\b", re.sub(r"`[^`]*`", "", line)))
    blood = blood_names(sources)
    out = []
    for name in sorted(rust_names(lib) - blood):
        if name in listed or any(name.endswith(e) and f"`{e}`" in line for e in ENDINGS):
            continue
        out.append(
            f"blood/README.md: public function {name} is not in blood/xprec_fft/"
            " and not in the line Not in this language:"
        )
    for text in sources:
        out.extend(
            f"blood/README.md: function {name} has a line Not ported"
            " and is not in the line Not in this language:"
            for name in re.findall(r"^// Not ported: (\w+):", text, re.MULTILINE)
            if name not in listed
        )
    return out


def page_faults(page: str, example: str) -> list[str]:
    """Return the faults of the page: it must show the example code and the pre-alpha rule."""
    out = []
    blocks = re.findall(r"```blood\n(.*?)```", page, re.DOTALL)
    if example not in blocks:
        out.append("blood/README.md: the code block differs from blood/example/main.blood")
    needed = ("pre-alpha", "Blood 0.0.25 only")
    out.extend(f"blood/README.md: missing: {part}" for part in needed if part not in page)
    return out


def test_count(root: Path) -> int:
    """Count declared source tests rather than cached compiler results."""
    return sum(
        len(re.findall(r'^\s*test\s+"', clean(p.read_text()), re.MULTILINE))
        for p in root.rglob("*.blood")
        if ".blood" not in p.relative_to(root).parts
    )


def summary(text: str, count: int) -> bool:
    """Accept only a positive, fully executed test selection with no failures."""
    found = re.findall(
        r"\bpicked=(\d+) executed=(\d+) passed=(\d+) failed=(\d+) skipped=(\d+) refused=(\d+)\b",
        text,
    )
    return (
        count > 0
        and len(found) == 1
        and tuple(map(int, found[0])) == (count, count, count, 0, 0, 0)
    )


def self_test() -> None:
    """Prove each policy rejects an isolated invalid workspace and names its file."""
    with tempfile.TemporaryDirectory(prefix="blood-policy-") as tmp:
        root = Path(tmp)
        (root / "xprec_fft").mkdir()
        (root / "check").mkdir()
        (root / "example").mkdir()
        (root / "bench").mkdir()
        valid = {
            "workspace.blood": (
                'Workspace { members: ["xprec_fft", "check", "example", "bench"], toolchain: "0.0.25" }'
            ),
            "xprec_fft/package.blood": (
                'Package { name: "ricemath_xprec_fft", version: "0.1.0", caps: [] }'
            ),
            "check/package.blood": 'Package { name: "check", caps: [.Fs] }',
            "example/package.blood": 'Package { name: "example", caps: [.Stdio] }',
            "example/main.blood": "namespace example\n",
            "bench/package.blood": 'Package { name: "bench", caps: [] }',
            "xprec_fft/main.blood": "// extern fn; std.f64.sin(0); std.sys.Fs\n",
        }
        for name, text in valid.items():
            (root / name).write_text(text)
        assert not faults(root, "0.1.0")
        changes = [
            ("check/package.blood", "Package { ffi: [] }"),
            ("check/main.blood", "extern fn f()"),
            ("check/main.blood", '@link("libnative.a") fn f() {}'),
            ("check/main.blood", "fn f() { std.ffi.load() }"),
            ("check/package.blood", 'Package { links: ["native"] }'),
            ("check/package.blood", 'Package { linker_args: ["-lnative"] }'),
            ("check/package.blood", 'Package { deps: [Dep { path: "../../capi" }] }'),
            ("xprec_fft/main.blood", "fn f() needs { std.sys.Fs } {}"),
            ("workspace.blood", 'Workspace { members: ["xprec_fft", "check"] }'),
            ("example/package.blood", "Package { ffi: [] }"),
            ("example/main.blood", "extern fn f()"),
            ("bench/package.blood", "Package { ffi: [] }"),
            ("bench/main.blood", "extern fn f()"),
            ("workspace.blood", valid["workspace.blood"].replace("0.0.25", "0.0.24")),
        ]
        package = valid["xprec_fft/package.blood"]
        changes += [
            ("xprec_fft/package.blood", package.replace(a, b))
            for a, b in (
                ('"0.1.0"', '"0.2.0"'),
                ('"ricemath_xprec_fft"', '"wrong_name"'),
                ("caps: []", "caps: [.Fs]"),
                ("caps: []", "caps: [], deps: []"),
                ("caps: []", "caps: [], test_deps: []"),
            )
        ]
        changes += [
            ("xprec_fft/main.blood", f"fn f() {{ std.f64.{name}(0) }}") for name in MATH
        ]
        for name, text in changes:
            path = root / name
            path.write_text(text)
            errors = faults(root, "0.1.0")
            assert errors, (name, text)
            assert any(str(path) in error for error in errors), errors
            if name in valid:
                path.write_text(valid[name])
            else:
                path.unlink()
        for name in ("libnative.a", "libnative.so.1", "libnative.rlib", "native.dll"):
            artifact = root / "check" / name
            artifact.write_bytes(b"")
            assert any(str(artifact) in error for error in faults(root, "0.1.0"))
            artifact.unlink()
        good = "picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0"
        assert summary(good, 2)
        assert not summary(good, 0)
        assert not summary(good + "\n" + good, 2)
        for field in ("picked", "executed", "passed", "failed", "skipped", "refused"):
            assert not summary(re.sub(field + r"=\d+", field + "=1", good), 2)
    gate = "cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv"
    assert not gate_faults(gate)
    for command in (
        "cargo build --offline -p ricemath-xprec-fft-capi",
        "cargo run --example native_bridge",
        "cc bridge.c -o bridge",
        "rustc bridge.rs",
        "export LD_LIBRARY_PATH=target/release",
        "export DYLD_LIBRARY_PATH=target/release",
        "export LIBRARY_PATH=target/release",
        "export LD_PRELOAD=bridge.so",
        "export RUSTFLAGS=-lnative",
        "blood build -Ltarget/release -lnative",
        "python3 -c 'import ctypes'",
        "blood build --link libnative.rlib",
        "export DYLD_FALLBACK_LIBRARY_PATH=target/release",
    ):
        assert gate_faults(gate + "\n" + command), command
    lib = "pub use a::{fft, czt_ratio, czt};\npub use b::Type;"
    assert rust_names(lib) == {"fft", "czt_ratio", "czt"}
    assert not name_faults(lib, ["pub fn fft() {}"], "Not in this language: czt, czt_ratio")
    fft_src = ["pub fn fft() {}"]
    assert any("czt" in e for e in name_faults(lib, fft_src, "Not in this language: czt_ratio"))
    ported = ["// Not ported: zz: r\npub fn fft() {}"]
    listed = "Not in this language: czt, czt_ratio"
    assert any("Not ported" in e for e in name_faults(lib, ported, listed))
    assert not name_faults(lib, fft_src, "Not in this language: czt, the endings `_ratio`")
    assert not page_faults("pre-alpha Blood 0.0.25 only ```blood\nx\n```", "x\n")
    assert page_faults("```blood\ny\n```", "x\n")
    part = (ROOT / "tools/gate.d/77-step-3.sh").read_text()
    assert not execution_faults(part)
    for before, after in (
        ("ulimit -v 8388608", "ulimit -v 0"),
        ("BLOOD_TOOLCHAIN_AUTO=0", "BLOOD_TOOLCHAIN_AUTO=1"),
        ("BLOOD_OFFLINE=1", "BLOOD_OFFLINE=0"),
        ("nice -n 10", "nice -n 0"),
    ):
        assert execution_faults(part.replace(before, after))
    assert execution_faults(part + "\nblood check\n")
    print("Blood policy self-test: ok")


def main() -> None:
    """Check package policy or validate one fresh Blood test summary from standard input."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return
    root = ROOT / "blood"
    if sys.argv[1:] == ["--summary"]:
        count = test_count(root)
        if not summary(sys.stdin.read(), count):
            sys.exit(
                f"blood/: expected {count} picked, executed and passed tests; "
                "no failed, skipped or refused"
            )
        print(f"Blood fresh tests: {count} passed")
        return
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    errors = faults(root, version)
    sources = [
        p.read_text()
        for p in sorted((root / "xprec_fft").glob("*.blood"))
        if not p.stem.endswith("_tests")
    ]
    page = (root / "README.md").read_text()
    errors.extend(name_faults((ROOT / "src/lib.rs").read_text(), sources, page))
    errors.extend(page_faults(page, (root / "example/main.blood").read_text()))
    part = (ROOT / "tools/gate.d/77-step-3.sh").read_text()
    errors.extend(gate_faults(part))
    errors.extend(execution_faults(part))
    if errors:
        sys.exit("\n".join(errors))
    print("Blood package policy: ok")


if __name__ == "__main__":
    main()
