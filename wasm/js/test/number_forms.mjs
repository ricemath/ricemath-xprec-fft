// Tests the F32 and Ratio forms. Usage: node number_forms.mjs <wasm file> <repository root>
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { init, XprecFftError } from '../index.js';

const [wasmPath, root] = process.argv.slice(2);
assert.ok(wasmPath && root, 'usage: number_forms.mjs <wasm> <root>');
const api = await init(readFileSync(wasmPath));

const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const bits = (v) => Array.from(v, (x) => Object.is(x, -0) ? '-0' : String(x)).join(',');
const refuses = (fn, argument) =>
  assert.throws(fn, (e) => e instanceof XprecFftError && e.argument === argument);

// Coverage: each form of the list is here, or the page says why not.
const page = readFileSync(`${root}/wasm/js/README.md`, 'utf8');
const section = page.split(/^## /m).find((s) => s.startsWith('Number types')) ?? '';
assert.ok(section, 'README.md has no section Number types');
const [head, ...lines] = readFileSync(`${root}/docs/number-forms.tsv`, 'utf8').trimEnd().split('\n');
const columns = head.split('\t');
for (const line of lines) {
  const row = Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v]));
  const name = camel(row.function);
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
    if (row[column] === '-') {
      assert.equal(typeof api[name + suffix], 'undefined', `${name}${suffix} must not exist`);
      assert.ok(section.includes(name), `README.md does not say why ${name} has no ${suffix} form`);
    } else {
      assert.equal(typeof api[name + suffix], 'function', `${name}${suffix} is missing`);
    }
  }
}

// One call for each form, compared with the plain function.
const x = [1, 0, 0, 0, 1, 0, 0, 0];
const plain = api.czt(x, 0.125, 0.25, 2);
assert.equal(bits(api.cztF32(x, 0.125, 0.25, 2)), bits(plain));
assert.equal(bits(api.cztRatio(x, { num: 1n, den: 8n }, { num: 1n, den: 4n }, 2)), bits(plain));
assert.equal(bits(api.cztRatio(x, 1n, 2n, 2)), bits(api.czt(x, 1, 2, 2)));
const kernel = [1, 0, 0, 0];
const signal = [3, 0, 4, 0];
const d = api.deconvolve(signal, kernel);
const d32 = api.deconvolveF32(signal, kernel);
assert.equal(bits(d32.value), bits(d.value));
assert.equal(d32.factor, Math.fround(d.factor));

// A number that f32 rounds: the result is the plain result for the rounded number.
assert.equal(bits(api.cztF32(x, 0.1, 0.25, 2)), bits(api.czt(x, Math.fround(0.1), 0.25, 2)));

// 2^53 + 1 is an error, 2^53 is exact; 2^63 is outside the 64-bit range.
refuses(() => api.cztRatio(x, 2n ** 53n + 1n, 1n, 2), 'start');
refuses(() => api.cztRatio(x, { num: 1n, den: 2n ** 53n + 1n }, 1n, 2), 'start');
refuses(() => api.cztRatio(x, 1n, 2n ** 63n, 2), 'step');
assert.equal(bits(api.cztRatio(x, 2n ** 53n, 1n, 2)), bits(api.czt(x, 2 ** 53, 1, 2)));
// A denominator of 0, and a value that is not a bigint.
refuses(() => api.cztRatio(x, { num: 1n, den: 0n }, 1n, 2), 'start');
refuses(() => api.cztRatio(x, 1, 1n, 2), 'start');
// A value above the range of f32.
refuses(() => api.cztF32(x, 1e300, 0.25, 2), 'start');
assert.equal(Number.isFinite(Math.fround(3.4e38)), true);
refuses(() => api.cztF32(x, 3.5e38, 0.25, 2), 'start');
console.log('number forms: ok');
