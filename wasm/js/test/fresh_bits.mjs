// Replay Rust-generated inputs through every numerical JavaScript binding function.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

export function freshBits(api, root, hex) {
  const special = {
    new: 'ddNew', from_float: 'ddFrom', hi: 'ddHi', lo: 'ddLo', is_finite: 'ddIsFinite',
    add: 'ddAdd', sub: 'ddSub', mul: 'ddMul', div: 'ddDiv', neg: 'ddNeg', sqrt: 'ddSqrt',
  };
  const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
  const seen = new Map();
  for (const line of readFileSync(`${root}/tests/sverif/generated/binding_points.jsonl`, 'utf8').trim().split('\n')) {
    const row = JSON.parse(line);
    const name = row.function;
    const base = name.replace(/_u$/, '');
    const args = row.args;
    const signature = JSON.stringify(args);
    if (!seen.has(name)) seen.set(name, new Set());
    assert.ok(!seen.get(name).has(signature), `${name}: duplicate input`);
    seen.get(name).add(signature);
    if (base === 'unit') args.splice(0, 2, ...args.map(BigInt));
    if (name.endsWith('_u')) {
      const std = args.pop();
      args.push(base === 'convolve' ? { stdDevA: std[0], stdDevB: std[1] } : { stdDev: std });
      if (base === 'rfft') {
        // The wasm rfft accepts one uncertainty per real sample.
        args[args.length - 1].stdDev = std;
      }
    }
    let result = api[special[base] ?? camel(base)](...args);
    if (result.value) {
      result = [...result.value, ...(base === 'deconvolve' ? [result.factor] : []), ...(result.variance ?? [])];
    } else if (base === 'amplitude_phase_uncertainty') {
      result = [result.amplitude, result.phase];
    } else if (typeof result === 'number' || typeof result === 'boolean') {
      result = [Number(result)];
    }
    assert.equal(hex(result), row.bits, `${name}: ${signature}`);
  }
  const covered = new Set([...seen.keys()].map((n) => special[n] ?? camel(n.replace(/_u$/, ''))));
  assert.deepEqual([...covered].sort(), Object.keys(api).filter((n) => typeof api[n] === 'function').sort());
  for (const [name, points] of seen) assert.ok(points.size >= 50, `${name}: ${points.size} fresh points`);
  for (const name of ['fft', 'rfft', 'czt', 'convolve', 'deconvolve']) assert.ok(seen.has(`${name}_u`));
  process.stdout.write(`fresh binding bits ok: ${seen.size} functions/forms, 50 points each\n`);
}
