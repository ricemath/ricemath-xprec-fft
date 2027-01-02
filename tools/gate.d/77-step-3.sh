# Blood uses a fresh compiler store and a freshly generated Rust table on each run.
step "Blood: native checks, fresh tests, lint and bit replay"
if ! command -v blood >/dev/null 2>&1; then
  printf 'MISSING TOOL: blood\n' >&2
  exit 1
fi
node tools/test_blood_gate.mjs
python3 -I tools/check_blood.py --self-test
python3 -I tools/check_blood.py
python3 -I - <<'PY'
import shutil
from pathlib import Path
root = Path('target/blood')
if root.exists():
    shutil.rmtree(root)
root.mkdir(parents=True)
PY
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
python3 -I - <<'PY_COPY'
import shutil
shutil.copytree('blood', 'target/blood/work', ignore=shutil.ignore_patterns('.blood'))
PY_COPY
blood_run() { (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@"); }
blood_run check
blood_run test 2>&1 | tee /dev/stderr | python3 -I tools/check_blood.py --summary
blood_run lint
blood_run build check.main -o ../check_bin
blood_run build example.main -o ../example_bin
python3 -I - <<'PY_EXAMPLE'
import re
import subprocess
from pathlib import Path
page = Path('blood/README.md').read_text()
code = Path('blood/example/main.blood').read_text()
assert code in re.findall(r'```blood\n(.*?)```', page, re.DOTALL), 'blood/README.md: the code differs from blood/example/main.blood'
shown = re.search(r'Output:\n\n```text\n(.*?)```', page, re.DOTALL)
assert shown, 'blood/README.md: no output block'
run = subprocess.run([str(Path('target/blood/example_bin').resolve())], capture_output=True, text=True, check=False)
assert run.returncode == 0, run.stderr
assert run.stdout == shown[1], f'blood/README.md: the output differs from the example: {run.stdout!r}'
print('Blood example: code and output match blood/README.md')
PY_EXAMPLE
python3 -I - <<'PY'
import subprocess
from pathlib import Path
root = Path('target/blood')
table = root / 'table.tsv'
original = table.read_bytes()
lines = original.splitlines(keepends=True)
assert lines, 'the Rust table is empty'
program = str((root / 'check_bin').resolve())
fresh = subprocess.run([program, str(table.resolve())], capture_output=True, text=True, check=False)
print(fresh.stdout, end='')
assert fresh.returncode == 0, fresh.stderr
assert fresh.stdout.strip() == f'compared {len(lines)} lines', fresh.stdout
# Change one result bit in a float case. Keep the valid table intact.
changed = lines.copy()
for i, line in enumerate(changed):
    fields = line.decode().rstrip('\n').split('\t')
    if fields[1] == 'hi':
        actual = fields[3]
        fields[3] = f'{int(fields[3], 16) ^ 1:016x}'
        diagnostic = f'differs: {fields[0]} input {fields[2]} expected {fields[3]} got {actual}'
        changed[i] = ('\t'.join(fields) + '\n').encode()
        break
else:
    raise AssertionError('no float result to corrupt')
for name, data in (
    ('missing', b''.join(lines[1:])),
    ('duplicate', original + lines[0]),
    ('bit', b''.join(changed)),
):
    path = root / f'{name}.tsv'
    path.write_bytes(data)
    result = subprocess.run([program, str(path.resolve())], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False)
    assert result.returncode != 0, f'{name}: replay accepted a corrupt table'
    assert result.stdout.splitlines()[-1].startswith('ERROR: the Blood functions and the table'), (name, result.stdout)
    if name == 'bit':
        assert diagnostic in result.stdout, result.stdout
    print(f'Blood replay fault {name}: rejected')
assert table.read_bytes() == original, 'the original table changed'
PY
