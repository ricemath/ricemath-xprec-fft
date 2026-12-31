// Run the retained guide failure through the focused test runner.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

test('Guide examples load the staged native library and reject wrong output', () => {
  const result = spawnSync('python3', ['-I', 'tools/check_guides.py', '--self-test'], {
    encoding: 'utf8',
    timeout: 55000,
  });
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  assert.match(result.stdout, /guides: examples match their pages/);
});
