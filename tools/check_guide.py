"""Check the examples of docs/guide/numbers-with-an-uncertainty.md against their real output."""

import asyncio
import pathlib
import re
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = (ROOT / "docs/guide/numbers-with-an-uncertainty.md").read_text()


def block(name: str) -> str:
    """Return the expected output text of one language from the page."""
    m = re.search(r"<!-- output:" + name + r" -->\n```text\n(.*?)```", PAGE, re.DOTALL)
    if not m:
        sys.exit("guide: no output block " + name)
    return m.group(1)


async def run(words: list[str], cwd: pathlib.Path) -> tuple[int, str]:
    """Run a program; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    task = await asyncio.create_subprocess_exec(
        *words, cwd=cwd, stdout=pipe, stderr=pipe
    )
    out, err = await task.communicate()
    return task.returncode or 0, (out + err).decode()


cargo = shutil.which("cargo") or "cargo"
go = shutil.which("go") or "go"
code, rust = asyncio.run(
    run(
        [cargo, "run", "--offline", "--locked", "-q", "--example", "uncertainty_guide"],
        ROOT,
    )
)
if code or rust != block("rust"):
    sys.exit("guide: the Rust output differs from the page:\n" + rust)

src = (ROOT / "go/guide_example_test.go").read_text()
want = re.search(r"// Output:\n((?:\t// .*\n)+)", src)
lines = (
    "".join(row.strip()[3:] + "\n" for row in want.group(1).splitlines())
    if want
    else ""
)
if lines != block("go"):
    sys.exit("guide: the Go output differs from the page")
code, text = asyncio.run(
    run([go, "test", "-run", "ExampleRfftU_guide", "."], ROOT / "go")
)
if code:
    sys.exit("guide: the Go example fails:\n" + text)
print("guide: examples match the page")
