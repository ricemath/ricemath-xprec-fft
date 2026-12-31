"""Run the code blocks of the task guides in docs/guide and compare them with their output blocks.

Each guide has one Rust block and one Python block. Each block is followed by an output block
that starts with the marker `<!-- output:rust -->` or `<!-- output:python -->`.
The page with an uncertainty has its own checker (tools/check_guide.py).
"""

import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
GUIDE = ROOT / "docs/guide"
SKIP = {"index.md", "numbers-with-an-uncertainty.md"}
CRATE = "ricemath_xprec_fft"


def run(words: list[str], env: dict[str, str] | None = None) -> str:
    """Run a program in the repository root; return its output or stop."""
    done = subprocess.run(words, cwd=ROOT, env=env, capture_output=True, text=True, check=False)
    if done.returncode:
        sys.exit("guides: " + " ".join(words[:3]) + " failed:\n" + done.stdout + done.stderr)
    return done.stdout


def parts(text: str, lang: str, name: str) -> tuple[str, str]:
    """Return the code block and the expected output of one language of one page."""
    code = re.findall(r"```" + lang + r"\n(.*?)```", text, re.DOTALL)
    out = re.findall(r"<!-- output:" + lang + r" -->\n```text\n(.*?)```", text, re.DOTALL)
    if len(code) != 1 or len(out) != 1:
        sys.exit(f"guides: {name} needs one {lang} block and one output:{lang} block")
    return code[0], out[0]


def pages() -> list[pathlib.Path]:
    """Return the task guides."""
    found = sorted(p for p in GUIDE.glob("*.md") if p.name not in SKIP)
    if len(found) < 4:
        sys.exit("guides: fewer than four task guides")
    return found


def check_index(found: list[pathlib.Path]) -> None:
    """Each task guide has a line in the index."""
    index = (GUIDE / "index.md").read_text()
    for page in found:
        if "](" + page.name + ")" not in index:
            sys.exit("guides: index.md has no link to " + page.name)
    if "Which function do I need?" not in index:
        sys.exit("guides: index.md has no section 'Which function do I need?'")


def python_env(tmp: pathlib.Path) -> dict[str, str]:
    """Build the Python package from the C library and return the environment for it."""
    run(["cargo", "build", "--offline", "--locked", "--release", "-p", "ricemath-xprec-fft-capi"])
    library = next((ROOT / "target/release").glob("libricemath_xprec_fft_capi.*"), None)
    if library is None or library.suffix == ".a":
        library = next(
            p for p in (ROOT / "target/release").glob("libricemath_xprec_fft_capi*")
            if p.suffix in (".so", ".dylib", ".dll")
        )
    package = tmp / "pkg/pyrmathxprecfft"
    (package / "_lib").mkdir(parents=True)
    for f in (ROOT / "python/pyrmathxprecfft").glob("*.py"):
        shutil.copy(f, package)
    shutil.copy(library, package / "_lib")
    return {"PYTHONPATH": str(tmp / "pkg"), "PATH": "/usr/bin:/bin"}


def check(found: list[pathlib.Path], write: bool = False) -> None:
    """Run every block of every page."""
    built = run(["cargo", "build", "--offline", "--locked", "--lib", "--message-format=json"])
    libs: list[str] = []
    rlib = ""
    for line in built.splitlines():
        note = json.loads(line)
        if note.get("reason") != "compiler-artifact":
            continue
        for file in note["filenames"]:
            if file.endswith(".rlib"):
                libs.append(str(pathlib.Path(file).parent))
                if note["target"]["name"] == CRATE:
                    rlib = file
    if not rlib:
        sys.exit("guides: the library has no rlib")
    with tempfile.TemporaryDirectory() as name:
        tmp = pathlib.Path(name)
        env = python_env(tmp)
        for page in found:
            text = page.read_text()
            code, want = parts(text, "rust", page.name)
            src = tmp / (page.stem + ".rs")
            src.write_text(code)
            exe = tmp / page.stem
            run(["rustc", "--edition", "2024", "-o", str(exe), "--extern", f"{CRATE}={rlib}",
                 *[x for d in sorted(set(libs)) for x in ("-L", f"dependency={d}")], str(src)])
            got = run([str(exe)])
            if write and got != want:
                text = text.replace("<!-- output:rust -->\n```text\n" + want, "<!-- output:rust -->\n```text\n" + got, 1)
                page.write_text(text)
            elif got != want:
                sys.exit(f"guides: the Rust output of {page.name} differs:\n{got}")
            code, want = parts(text, "python", page.name)
            got = run([sys.executable, "-c", code], env)
            if write and got != want:
                text = text.replace("<!-- output:python -->\n```text\n" + want, "<!-- output:python -->\n```text\n" + got, 1)
                page.write_text(text)
            elif got != want:
                sys.exit(f"guides: the Python output of {page.name} differs:\n{got}")


def self_test(found: list[pathlib.Path]) -> None:
    """A wrong number in an output block must fail the check."""
    text = found[0].read_text()
    want = parts(text, "rust", found[0].name)[1]
    bad = re.sub(r"\d", lambda m: str((int(m.group()) + 1) % 10), want, count=1)
    if bad == want:
        sys.exit("guides: self-test found no digit in the first output")
    probe = pathlib.Path(tempfile.mkdtemp()) / found[0].name
    probe.write_text(text.replace(want, bad, 1))
    done = subprocess.run([sys.executable, "-I", __file__, "--page", str(probe)],
                          capture_output=True, text=True, check=False)
    if done.returncode == 0:
        sys.exit("guides: self-test: a wrong number was not found")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--page"]:
        check([pathlib.Path(sys.argv[2])])
        print("guides: ok")
        sys.exit(0)
    task_pages = pages()
    check_index(task_pages)
    check(task_pages, "--write" in sys.argv)
    if "--self-test" in sys.argv:
        self_test(task_pages)
    print("guides: examples match their pages")
