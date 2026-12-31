// Replays the fixtures and the uncertainty cases under Node and compares with the Rust results.
// Usage: node replay.mjs <wasm file> <rust reference file> <repository root>
import { readFileSync, readdirSync } from 'node:fs';
import assert from 'node:assert/strict';
import { init, XprecFftError } from '../index.js';
import { freshBits } from './fresh_bits.mjs';

const [wasmPath, refPath, root] = process.argv.slice(2);
assert.ok(wasmPath && refPath && root, 'usage: replay.mjs <wasm> <reference> <root>');

const api = await init(readFileSync(wasmPath));
const view = new DataView(new ArrayBuffer(8));
const hex = (v) =>
  Array.from(v, (x) => {
    view.setFloat64(0, x);
    return view.getBigUint64(0).toString(16).padStart(16, '0');
  }).join(',');

const reference = new Map();
for (const line of readFileSync(refPath, 'utf8').split('\n')) {
  const [name, index, bits] = line.split('\t');
  if (name) reference.set(`${name}\t${index}`, bits);
}
let compared = 0;
const same = (name, index, values) => {
  assert.equal(hex(values), reference.get(`${name}\t${index}`), `${name} ${index}`);
  compared += 1;
};
const nums = (t) => t.split(',').filter((s) => s !== '').map(Number);
const gap = (y, hi, lo) => Math.abs(y[0] - hi + (y[1] - lo));

// Fixture replay: the same limits as the Rust tests.
const rows = readFileSync(`${root}/tests/fixtures/values.tsv`, 'utf8').split('\n').slice(2);
const counter = {};
for (const line of rows) {
  const c = line.split('\t');
  const name = c[0];
  if (!['dft', 'rfft', 'convolve', 'czt', 'deconvolve'].includes(name)) continue;
  const a = c[1].split(';');
  const e = nums(c[3]);
  const lim = Number(c[4]) * 2 ** -100;
  const i = (counter[name] = (counter[name] ?? -1) + 1);
  if (name === 'dft') {
    const dir = a[0] === '-1' ? -1 : 1;
    const x = nums(a[1]);
    const out = api.fft(x, dir);
    same(name, i, out);
    const n = x.length / 4;
    for (let k = 0; k < n; k += 1) {
      const f = dir === 1 ? n : 1;
      // The fixture has no factor: undo the 1 / n of the inverse in double-double.
      const re = f === 1 ? [out[4 * k], out[4 * k + 1]] : api.ddMul([out[4 * k], out[4 * k + 1]], [n, 0]);
      const im = f === 1 ? [out[4 * k + 2], out[4 * k + 3]] : api.ddMul([out[4 * k + 2], out[4 * k + 3]], [n, 0]);
      assert.ok(gap(re, e[4 * k], e[4 * k + 1]) <= lim, `dft ${i} ${k}`);
      assert.ok(gap(im, e[4 * k + 2], e[4 * k + 3]) <= lim, `dft ${i} ${k}`);
    }
  } else if (name === 'rfft') {
    const out = api.rfft(nums(a[0]));
    same(name, i, out);
    assert.equal(out.length, e.length);
    for (let k = 0; k < e.length / 2; k += 1) {
      assert.ok(gap([out[2 * k], out[2 * k + 1]], e[2 * k], e[2 * k + 1]) <= lim, `rfft ${i} ${k}`);
    }
  } else if (name === 'convolve') {
    const out = api.convolve(nums(a[0]), nums(a[1]));
    same(name, i, out);
    assert.equal(out.length, e.length);
    for (let k = 0; k < e.length / 2; k += 1) {
      assert.ok(gap([out[2 * k], out[2 * k + 1]], e[2 * k], e[2 * k + 1]) <= lim, `convolve ${i} ${k}`);
    }
  } else if (name === 'czt') {
    const out = api.czt(nums(a[3]), Number(a[0]), Number(a[1]), Number(a[2]));
    same(name, i, out);
    for (let k = 0; k < e.length / 2; k += 1) {
      assert.ok(gap([out[2 * k], out[2 * k + 1]], e[2 * k], e[2 * k + 1]) <= lim, `czt ${i} ${k}`);
    }
  } else {
    const r = api.deconvolve(nums(a[0]), nums(a[1]));
    same(name, i, Float64Array.from([...r.value, r.factor]));
    assert.ok(Math.abs(r.factor / Number(c[4]) - 1) < 1e-6, `deconvolve ${i} factor`);
    for (let k = 0; k < e.length; k += 1) {
      assert.ok(gap([r.value[2 * k], r.value[2 * k + 1]], e[k], 0) <= lim, `deconvolve ${i} ${k}`);
    }
  }
}
assert.ok((counter.dft ?? -1) >= 19 && (counter.deconvolve ?? -1) >= 2, 'fixture rows are missing');

// Uncertainty cases: the same formulas as `wasm/examples/reference.rs`.
const sample = (i, k) => ((i * 37 + k * 11 + 5) % 17) / 8 - 1;
const sd = (i) => ((i * 5 + 3) % 7) / 16;
const range = (n) => Array.from({ length: n }, (_, i) => i);
const dd = (v) => [v, 0];
const join = (...parts) => Float64Array.from(parts.flatMap((p) => Array.from(p)));
for (const [n, one] of [[6, false], [5, false], [4, true]]) {
  const x = range(n).flatMap((i) => [sample(i, 0), 0, sample(i, 1), 0]);
  const std = one ? [0.125, 0.25] : range(n).flatMap((i) => [sd(i), sd(i + 3)]);
  [-1, 1].forEach((dir, d) => {
    const r = api.fft(x, dir, { stdDev: std });
    same('fft_u', n * 10 + d, join(r.value, r.variance));
    assert.equal(hex(r.value), hex(api.fft(x, dir)), 'the value part has the same bits as fft');
  });
  const real = range(n).flatMap((i) => dd(sample(i, 2)));
  const r = api.rfft(real, { stdDev: one ? [0.125] : range(n).map(sd) });
  same('rfft_u', n, join(r.value, r.variance));
  const c = api.czt(x, 0.125, 0.0625, 7, { stdDev: std });
  same('czt_u', n, join(c.value, c.variance));
  assert.equal(hex(c.value), hex(api.czt(x, 0.125, 0.0625, 7)));
  // An error names the argument and the reason, as in Rust.
  assert.throws(() => api.fft(x, -1, { stdDev: [-1, 0] }), (e) => {
    assert.ok(e instanceof XprecFftError);
    assert.equal(e.kind, 'invalid_input');
    assert.equal(e.argument, 'std_dev');
    assert.ok(e.reason.length > 0);
    same('fft_u_error', n, Float64Array.from([...e.argument].map((ch) => ch.charCodeAt(0))));
    return true;
  });
}
{
  const a = range(5).flatMap((i) => dd(sample(i, 3)));
  const b = range(3).flatMap((i) => dd(sample(i, 4)));
  const r = api.convolve(a, b, { stdDevA: range(5).map(sd), stdDevB: [0.0625] });
  same('convolve_u', 0, join(r.value, r.variance));
  assert.equal(hex(r.value), hex(api.convolve(a, b)));
  const y = range(6).flatMap((i) => dd(sample(i, 5)));
  const h = [4, 1, 0, 0, 0, 1].flatMap(dd);
  const q = api.deconvolve(y, h, { stdDev: range(6).map(sd) });
  same('deconvolve_u', 0, join(q.value, q.variance, [q.factor]));
  const p = api.deconvolve(y, h);
  assert.equal(hex(q.value), hex(p.value));
  assert.equal(q.factor, p.factor);
  assert.throws(() => api.convolve(a, b, { stdDevA: [1, 2], stdDevB: [0.0625] }), (e) => {
    same('convolve_u_error', 0, Float64Array.from([...e.argument].map((ch) => ch.charCodeAt(0))));
    return e.argument === 'std_dev_a';
  });
  assert.throws(() => api.deconvolve(y, h, { stdDev: [-1] }), (e) => e.argument === 'std_dev');
  // A zero std_dev gives zero variance.
  const z = api.convolve(a, b, { stdDevA: [0], stdDevB: [0] });
  assert.ok(Array.from(z.variance).every((v) => v === 0));
}

// Other errors: the argument name and the reason.
assert.throws(() => api.fft([], -1), (e) => e instanceof XprecFftError && e.argument.length > 0);
assert.throws(() => api.fft([Number.NaN, 0, 0, 0], -1), (e) => e.kind === 'invalid_input' && e.argument === 'x');
assert.throws(() => api.fft([1, 0, 0, 0], 2), (e) => e.argument === 'direction');
assert.throws(() => api.ddSqrt([-1, 0]), (e) => e.kind === 'invalid_input');
assert.throws(() => api.unit(1n, 0n), (e) => e instanceof XprecFftError);
assert.throws(() => api.fft([1, 0, 0], -1), (e) => e.argument === 'x');
// Memory is given back after an error: many failing calls and then a good call.
for (let i = 0; i < 200; i += 1) assert.throws(() => api.fft([], -1));
assert.equal(api.fft([1, 0, 0, 0], -1)[0], 1);

// Scalars and helpers.
assert.equal(api.ddHi(api.ddAdd([1, 0], [2, 0])), 3);
assert.equal(api.ddIsFinite([1, 0]), true);
assert.equal(api.ddIsFinite([Number.POSITIVE_INFINITY, 0]), false);
assert.deepEqual(api.unit(0n, 1n), [1, 0, 0, 0]);
assert.ok(api.fftScratchLen(8) > 0);
const polar = api.amplitudePhaseUncertainty([1, 0, 0, 0], [0.01, 0.01, 0]);
assert.ok(Math.abs(polar.amplitude - 0.1) < 1e-12 && Math.abs(polar.phase - 0.1) < 1e-12);
assert.throws(() => api.amplitudePhaseUncertainty([0, 0, 0, 0], [1, 1, 0]), (e) => e.argument === 'value');

// Coverage: each public Rust function has a JavaScript function and a type.
const special = { new: 'ddNew', from: 'ddFrom', hi: 'ddHi', lo: 'ddLo', is_finite: 'ddIsFinite', sqrt: 'ddSqrt' };
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const types = readFileSync(`${root}/wasm/js/index.d.ts`, 'utf8');
const names = new Set();
for (const f of readdirSync(`${root}/src`).filter((f) => f.endsWith('.rs'))) {
  for (const m of readFileSync(`${root}/src/${f}`, 'utf8').matchAll(/^\s*pub (?:const )?fn (\w+)/gm)) {
    names.add(m[1]);
  }
}
for (const op of ['add', 'sub', 'mul', 'div', 'neg']) names.add(op);
for (const rust of names) {
  const base = rust.endsWith('_u') ? rust.slice(0, -2) : rust;
  const js = special[base] ?? (['add', 'sub', 'mul', 'div', 'neg'].includes(base) ? `dd${base[0].toUpperCase()}${base.slice(1)}` : camel(base));
  assert.equal(typeof api[js], 'function', `no JavaScript function for ${rust}`);
  assert.ok(new RegExp(`\\b${js}\\(`).test(types), `no type for ${rust}`);
}
assert.ok(names.size >= 20 && compared >= 60, `too few checks: ${names.size} ${compared}`);
process.stdout.write(`wasm replay ok: ${compared} bit comparisons, ${names.size} functions\n`);

freshBits(api, root, hex);

// Missing fresh points and a changed result bit must both be rejected.
const freshLines = readFileSync(`${root}/tests/sverif/generated/binding_points.jsonl`, 'utf8').trim().split('\n');
assert.throws(() => freshBits(api, root, hex, freshLines.slice(1)), /fresh points/);
const changed = JSON.parse(freshLines[0]);
changed.bits = '0000000000000000,0000000000000000';
assert.throws(() => freshBits(api, root, hex, [JSON.stringify(changed), ...freshLines.slice(1)]), /new:/);
