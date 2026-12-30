"""Check the output of examples/daily_examples.rs against docs/pages/examples.md."""

import asyncio
import pathlib
import re
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = (ROOT / "docs/pages/examples.md").read_text()


async def run() -> tuple[int, str]:
    """Run the example; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    cargo = shutil.which("cargo") or "cargo"
    task = await asyncio.create_subprocess_exec(
        cargo, "run", "--offline", "--locked", "-q", "--example", "daily_examples",
        cwd=ROOT, stdout=pipe, stderr=pipe,
    )
    out, err = await task.communicate()
    return task.returncode or 0, (out + err).decode()


m = re.search(r"<!-- output:daily -->\n```text\n(.*?)```", PAGE, re.DOTALL)
if not m:
    sys.exit("examples: no output block on the page")
code, text = asyncio.run(run())
if code or text != m.group(1):
    sys.exit("examples: the output differs from the page:\n" + text)
print("examples: output matches the page")
