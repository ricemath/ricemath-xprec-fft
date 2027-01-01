# Blood uses a fresh compiler store and a freshly generated Rust table on each run.
step "Blood: native checks, fresh tests, lint and bit replay"
have blood || exit 1
python3 -I tools/check_blood.py --self-test
python3 -I tools/check_blood.py
python3 -I - <<'PY'
import shutil
from pathlib import Path
root = Path('target/blood')
if root.exists():
    shutil.rmtree(root)
root.mkdir(parents=True)
shutil.copytree('blood', root / 'work', ignore=shutil.ignore_patterns('.blood'))
PY
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
blood_run() { (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@"); }
blood_run check
blood_run test 2>&1 | python3 -I -c 'import subprocess, sys; text=sys.stdin.read(); print(text, end=""); sys.exit(subprocess.run([sys.executable, "-I", "tools/check_blood.py", "--summary"], input=text, text=True, check=False).returncode)'
blood_run lint
blood_run build check.main -o ../check_bin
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
        fields[3] = f'{int(fields[3], 16) ^ 1:016x}'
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
    print(f'Blood replay fault {name}: rejected')
assert table.read_bytes() == original, 'the original table changed'
PY
