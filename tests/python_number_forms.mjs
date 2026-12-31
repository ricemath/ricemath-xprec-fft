// Run the focused Python binding tests through the Node test runner.
import { execFileSync } from 'node:child_process';
import { cpSync, mkdtempSync, mkdirSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const library = process.platform === 'win32'
  ? 'ricemath_xprec_fft_capi.dll'
  : `libricemath_xprec_fft_capi.${process.platform === 'darwin' ? 'dylib' : 'so'}`;

test('Python number forms and existing fixture bits', { timeout: 55000 }, () => {
  const stage = mkdtempSync(join(tmpdir(), 'xprecfft-python-'));
  const packagePath = join(stage, 'pyrmathxprecfft');
  cpSync(join(root, 'python/pyrmathxprecfft'), packagePath, { recursive: true });
  mkdirSync(join(packagePath, '_lib'), { recursive: true });
  const target = resolve(root, process.env.CARGO_TARGET_DIR ?? 'target');
  const source = ['release', 'debug'].map(p => join(target, p, library)).find(existsSync);
  if (!source) throw new Error('Build the C library offline before this focused test.');
  cpSync(source, join(packagePath, '_lib', library));
  const env = { ...process.env, PYTHONPATH: stage };
  for (const file of [
    'test_number_forms.py', 'test_package.py', 'test_assistant.py',
    'test_wheel_contract.py', 'test_installed_wheel.py',
  ]) {
    execFileSync('python3', [
      '-m', 'unittest', 'discover', '-s', 'python/tests', '-p', file, '-v',
    ], { cwd: root, env, encoding: 'utf8', timeout: 50000, stdio: 'inherit' });
  }
});
