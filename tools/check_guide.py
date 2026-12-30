"""Check the examples of docs/guide/numbers-with-an-uncertainty.md against their real output."""
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = (ROOT / "docs/guide/numbers-with-an-uncertainty.md").read_text()


def block(name):
    m = re.search(r"<!-- output:" + name + r" -->\n```text\n(.*?)```", PAGE, re.DOTALL)
    if not m:
        sys.exit("guide: no output block " + name)
    return m.group(1)


rust = subprocess.run(
    ["cargo", "run", "--offline", "--locked", "-q", "--example", "uncertainty_guide"],
    cwd=ROOT, check=True, capture_output=True, text=True).stdout
if rust != block("rust"):
    sys.exit("guide: the Rust output differs from the page:\n" + rust)

src = (ROOT / "go/guide_example_test.go").read_text()
want = re.search(r"// Output:\n((?:\t// .*\n)+)", src)
lines = "".join(l.strip()[3:] + "\n" for l in want.group(1).splitlines()) if want else ""
if lines != block("go"):
    sys.exit("guide: the Go output differs from the page")
subprocess.run(["go", "test", "-run", "ExampleRfftU_guide", "."],
               cwd=ROOT / "go", check=True)
print("guide: examples match the page")
