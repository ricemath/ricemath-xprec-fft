// Given a PATH without blood, the Blood step must fail before any build or pass.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync, mkdtempSync, rmdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const part = readFileSync('tools/gate.d/77-step-3.sh', 'utf8');
const empty = mkdtempSync(join(tmpdir(), 'blood-missing-'));
try {
  const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail
step() { printf '%s\\n' "$*"; }
${part}`], { env: { PATH: empty }, encoding: 'utf8', timeout: 5000 });
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /MISSING TOOL: blood/);
  assert.doesNotMatch(result.stdout + result.stderr, /skip|pass|GATE GREEN/i);
} finally {
  rmdirSync(empty);
}
console.log('Blood missing executable: rejected');
