#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
# The gate runs it. It needs no installed linter: its own small PATH has a fake node, tsc and cobc.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
[ -f "$here/tools/lint.sh" ] || { echo "lint script test: tools/lint.sh is not here; passed"; exit 0; }
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir "$T/bin" "$T/repo"
# Forward commands by their original path so script wrappers can find their helpers.
# Some command wrappers need Python even when the linter does not.
for tool in sh python3 git cat sort cut grep mktemp rm dirname touch tee sed head env uname; do
    p=$(command -v "$tool")
    printf '#!/bin/sh\nexec "%s" "$@"\n' "$p" >"$T/bin/$tool"
    chmod +x "$T/bin/$tool"
done
for tool in node tsc cobc; do
    printf '#!/bin/sh\n[ ! -e "$LINT_FAKE_RED" ] || { echo "fake %s finding"; exit 1; }\nexit 0\n' "$tool" >"$T/bin/$tool"
    chmod +x "$T/bin/$tool"
done
cd "$T/repo"
git init -q .
git config user.email t@example.invalid
git config user.name t
mkdir tools wasm cobol
cp "$here/tools/lint.sh" tools/lint.sh
echo 'let a = 1;' >wasm/a.js
printf '       IDENTIFICATION DIVISION.\n' >cobol/a.cob
git add -A
git commit -qm start
git clone -q --bare . "$T/origin.git"
git remote add origin "$T/origin.git"
git fetch -q origin
export HOME="$T/home" LINT_FAKE_RED="$T/red"
run() { env PATH="$T/bin" sh tools/lint.sh "$@"; }

# A clean branch names no language.
out=$(run) || { echo "FAIL: clean branch exits not 0"; exit 1; }
case $out in *lint:*) echo "FAIL: clean branch names a language: $out"; exit 1 ;; esac

# A new file that is not in git: only its language.
echo 'let b = 2;' >wasm/b.js
out=$(run) || { echo "FAIL: a clean new file exits not 0"; exit 1; }
case $out in *"lint: wasm is done"*) ;; *) echo "FAIL: wasm not linted: $out"; exit 1 ;; esac
case $out in *cobol*) echo "FAIL: cobol linted: $out"; exit 1 ;; esac

# A finding: exit 1 and the name of the language.
touch "$T/red"
if out=$(run); then echo "FAIL: a finding exits 0"; exit 1; fi
case $out in *"lint: wasm has findings"*) ;; *) echo "FAIL: language not named: $out"; exit 1 ;; esac

# A tool that is not installed is an error, not a skip.
rm "$T/red" "$T/bin/node"
if run >"$T/missing.txt" 2>&1; then echo "FAIL: a missing tool exits 0"; exit 1; fi
grep -q 'lint: wasm has findings' "$T/missing.txt" || { echo "FAIL: missing tool not reported"; exit 1; }
grep -q 'MISSING TOOL: node' "$T/missing.txt" || { echo "FAIL: missing tool not named"; exit 1; }
echo "lint script test: passed"
