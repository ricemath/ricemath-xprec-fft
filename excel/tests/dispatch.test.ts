import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { init } from "../../wasm/js/index.js";
import { engine, setEngine } from "../src/engine.ts";
import { fft, fftScratchLen, rfft, unit } from "../src/functions.ts";

function same(a: ArrayLike<number>, b: ArrayLike<number>): void {
  assert.equal(a.length, b.length);
  Array.from(a).forEach((v, i): void => {
    assert.ok(Object.is(v, b[i]), "bit mismatch at " + String(i));
  });
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /not loaded/);
});

await test("functions equal the wrapper bit for bit", async (): Promise<void> => {
  const path = process.env.RICEMATH_XPREC_FFT_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_XPREC_FFT_WASM is not set");
  const f64 = await init(readFileSync(path));
  setEngine({ f64 });

  same(unit(1, 8).flat(), f64.unit(1n, 8n));
  assert.equal(fftScratchLen(8), f64.fftScratchLen(8));
  const x = [1, 0.5, -2, 0.25, 3, -1, 0.125, 2];
  const rows = [x.slice(0, 4), x.slice(4)];
  same(fft(rows, -1).flat(), f64.fft(x, -1));
  same(fft(rows, 1).flat(), f64.fft(x, 1));
  same(rfft(rows).flat(), f64.rfft(x));
});

await test("invalid input maps to #NUM! naming the input", (): void => {
  assert.throws(() => unit(1, 0), /#NUM!.*n/);
  assert.throws(() => unit(-1, 8), /#NUM!.*k/);
  assert.throws(() => fft([[1, 2]], 2), /#NUM!.*direction/);
});
