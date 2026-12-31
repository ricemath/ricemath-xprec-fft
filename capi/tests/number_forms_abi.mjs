// Compile and execute the C99 calls, including the documented number-form examples.
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';

const root = fileURLToPath(new URL('../../', import.meta.url));

test('C99 number forms preserve the ABI and documented outputs', { timeout: 30000 }, () => {
    const binary = join(root, 'target', 'capi-number-forms-smoke');
    execFileSync('cc', [
        '-std=c99', '-Wall', '-Wextra', '-Wpedantic', '-Werror',
        '-I', join(root, 'capi', 'include'), join(root, 'capi', 'tests', 'smoke.c'),
        join(root, 'target', 'release', 'libricemath_xprec_fft_capi.a'),
        '-ldl', '-lpthread', '-lm', '-o', binary,
    ], { cwd: root, timeout: 20000 });
    assert.equal(execFileSync(binary, [], { encoding: 'utf8', timeout: 5000 }), 'C smoke passed\n');
});

test('C page programs produce their stated output', { timeout: 30000 }, () => {
    const output = execFileSync('python3', ['-I', 'tools/check_c_page.py', 'target/release'],
        { cwd: root, encoding: 'utf8', timeout: 25000 });
    assert.match(output, /c page: good/);
});

test('PHP header coverage includes reasons for the new names', { timeout: 10000 }, () => {
    const output = execFileSync('php', ['-d', 'ffi.enable=1', 'php/tests/coverage.php'],
        { cwd: root, encoding: 'utf8', timeout: 5000 });
    assert.match(output, /coverage PASS \(32 functions/);
});
