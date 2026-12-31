// Focused verification of the existing binding contracts.
// Run after the release C library and Rust reference example are built.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

function run(program, args, options = {}) {
  const result = spawnSync(program, args, {
    encoding: 'utf8',
    timeout: 55000,
    ...options,
  });
  assert.equal(result.status, 0, `${program}: ${result.stdout}\n${result.stderr}`);
  return result.stdout;
}

test('Go fixture parity and reachable error contracts', () => {
  const output = run('go', ['test', '-count=1', '-run',
    'Test(SpectrumMagnitudeScaling|Errors|Replay.*|FftReplay.*|CgoAndPureGoAgreeOnEveryFixtureRow|FreshTransformBits|ScratchLengthsAgreeOnErrors|InvalidTransformInputGivesTheSameErrorTypeAndName|InvalidProductInputGivesTheSameErrorTypeAndName)$',
    '.', './cgo'], { cwd: 'go', env: { ...process.env, CGO_ENABLED: '1' } });
  assert.match(output, /ok\s+ricemath.com\/xprec-fft/);
});

test('Python oracle replay, exception classes and Rust bit parity', () => {
  const output = run('python3', ['-c', `
import atexit, pathlib, shutil, sys, tempfile, unittest
temporary = tempfile.TemporaryDirectory()
atexit.register(temporary.cleanup)
package = pathlib.Path(temporary.name) / 'pyrmathxprecfft'
shutil.copytree('python/pyrmathxprecfft', package)
shutil.copy('target/release/libricemath_xprec_fft_capi.so', package)
sys.path[:0] = [temporary.name, 'python/tests']
import test_package, test_fresh_bits
names = ['test_scalar_fixtures', 'test_fixtures_and_threads', 'test_errors_and_examples']
suite = unittest.TestSuite(test_package.PackageTests(name) for name in names)
suite.addTests(unittest.defaultTestLoader.loadTestsFromModule(test_fresh_bits))
result = unittest.TextTestRunner(verbosity=2).run(suite)
sys.exit(not result.wasSuccessful())
`], { env: { ...process.env, PYTHONDONTWRITEBYTECODE: '1' } });
  assert.equal(typeof output, 'string');
});

test('Wasm oracle replay and Rust bit parity', () => {
  // The existing crate probe builds this artifact in its own target folder.
  const standard = 'target/wasm32-unknown-unknown/release/ricemath_xprec_fft_wasm.wasm';
  const wasm = existsSync(standard) ? standard
    : 'target/sverif-wasm-probe/wasm32-unknown-unknown/release/ricemath_xprec_fft_wasm.wasm';
  assert.ok(readFileSync(wasm).length > 0);
  run('node', ['wasm/js/test/replay.mjs', wasm, 'target/python-reference.txt', '.']);
});

test('Fresh binding reference regenerates exactly from Rust', () => {
  const expected = readFileSync('tests/sverif/generated/binding_points.jsonl', 'utf8');
  const result = run('cargo', ['run', '--offline', '--locked', '-q', '-p',
    'ricemath-xprec-fft-wasm', '--example', 'fresh_binding_points'], { maxBuffer: 8 * 1024 * 1024 });
  assert.equal(result, expected);
});
