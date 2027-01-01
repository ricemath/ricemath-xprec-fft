import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { init } from "../../wasm/js/index.js";
import type { XprecFft } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { asRange, numbers, readFixtures } from "./lib/fixtures.ts";
import type { FixtureRow } from "./lib/fixtures.ts";

/** The fixture functions that have a custom function. */
const REPLAYED = ["unit", "dft", "rfft", "convolve", "czt", "deconvolve"];

/** The wrapper members that have no custom function yet. A new member fails the test. */
const UNBOUND = [
  "ddNew",
  "ddFrom",
  "ddHi",
  "ddLo",
  "ddIsFinite",
  "ddAdd",
  "ddSub",
  "ddMul",
  "ddDiv",
  "ddNeg",
  "ddSqrt",
  "amplitudePhaseUncertainty",
  "cztF32",
  "cztRatio",
  "deconvolveF32",
];

/** The functions that the wrapper does not give: the list is empty and fails when it changes. */
const NOT_IN_WRAPPER: string[] = [];

/** Loads the wasm file that the gate built. */
async function load(): Promise<XprecFft> {
  const path = process.env.RICEMATH_XPREC_FFT_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_XPREC_FFT_WASM is not set");
  const f64 = await init(readFileSync(path));
  setEngine({ f64 });
  return f64;
}

function sameBits(a: ArrayLike<number>, b: ArrayLike<number>, what: string): void {
  assert.equal(a.length, b.length, what + ": length");
  Array.from(a).forEach((v, i): void => {
    assert.ok(Object.is(v, b[i]), what + ": bit mismatch at " + String(i));
  });
}

/** The size of the gap between a double-double and the fixture pair. */
function gap(hi: number, lo: number, ehi: number, elo: number): number {
  return Math.abs(hi - ehi + (lo - elo));
}

/** Checks hi, lo pairs of `got` against the fixture list `e` (pairs) at the Rust limit. */
function near(got: ArrayLike<number>, e: number[], lim: number, what: string): void {
  assert.equal(got.length, e.length, what + ": length");
  for (let i = 0; i < e.length; i += 2) {
    const g = gap(got[i] ?? NaN, got[i + 1] ?? NaN, e[i] ?? NaN, e[i + 1] ?? NaN);
    assert.ok(g <= lim, what + ": gap " + String(g) + " at " + String(i));
  }
}

const rowsOf = (list: number[], width: number): number[][] => {
  const out: number[][] = [];
  for (let i = 0; i < list.length; i += width) {
    out.push(list.slice(i, i + width));
  }
  return out;
};

/** What a replay of one row knows. */
interface Case {
  f64: XprecFft;
  r: FixtureRow;
  lim: number;
  e: number[];
  what: string;
}

function replayUnit({ f64, r, lim, e, what }: Case): void {
  const [k, n] = r.args.map(Number) as [number, number];
  const got = functions.unit(k, n).flat();
  sameBits(got, f64.unit(BigInt(k), BigInt(n)), what);
  near([got[0] ?? 0, got[1] ?? 0, 0, 0], [e[0] ?? 0, e[1] ?? 0, 0, 0], lim, what);
  near([got[2] ?? 0, got[3] ?? 0, 0, 0], [e[2] ?? 0, e[3] ?? 0, 0, 0], lim, what);
}

function replayDft({ f64, r, lim, e, what }: Case): void {
  {
    const dir = r.args[0] === "-1" ? -1 : 1;
    const x = numbers(r.args[1] ?? "");
    const n = x.length / 4;
    const got = functions.fft(rowsOf(x, 4), dir).flat();
    sameBits(got, f64.fft(x, dir), what);
    // The fixture has no factor: undo the 1 / n of the inverse with the wrapper's product.
    const back: number[] = [];
    for (let i = 0; i < got.length; i += 2) {
      const pair = [got[i] ?? 0, got[i + 1] ?? 0];
      const v = dir === 1 ? f64.ddMul(pair, [n, 0]) : pair;
      back.push(v[0] ?? 0, v[1] ?? 0);
    }
    near(back, e, lim, what);
  }
}

function replayRfft({ f64, r, lim, e, what }: Case): void {
  {
    const x = numbers(r.args[0] ?? "");
    const got = functions.rfft(asRange(x)).flat();
    sameBits(got, f64.rfft(x), what);
    near(got, e, lim, what);
  }
}

function replayConvolve({ f64, r, lim, e, what }: Case): void {
  {
    const a = numbers(r.args[0] ?? "");
    const b = numbers(r.args[1] ?? "");
    const got = functions.convolve(asRange(a), asRange(b)).flat();
    sameBits(got, f64.convolve(a, b), what);
    near(got, e, lim, what);
  }
}

function replayCzt({ f64, r, lim, e, what }: Case): void {
  {
    const [start, step, count] = r.args.slice(0, 3).map(Number) as [number, number, number];
    const x = numbers(r.args[3] ?? "");
    const got = functions.czt(asRange(x), start, step, count).flat();
    sameBits(got, f64.czt(x, start, step, count), what);
    near(got, e, lim, what);
  }
}

function replayDeconvolve({ f64, r, lim, e, what }: Case): void {
  {
    const y = numbers(r.args[0] ?? "");
    const h = numbers(r.args[1] ?? "");
    const got = functions.deconvolve(asRange(y), asRange(h)).flat();
    const want = f64.deconvolve(y, h);
    sameBits(got, [...Array.from(want.value), want.factor], what);
    assert.ok(Math.abs(want.factor / Number(r.scale) - 1) < 1e-6, what + ": factor");
    for (let k = 0; k < e.length; k += 1) {
      const g = gap(got[2 * k] ?? NaN, got[2 * k + 1] ?? NaN, e[k] ?? NaN, 0);
      assert.ok(g <= lim, what + ": gap at " + String(k));
    }
  }
}

const REPLAY: Record<string, (c: Case) => void> = {
  unit: replayUnit,
  dft: replayDft,
  rfft: replayRfft,
  convolve: replayConvolve,
  czt: replayCzt,
  deconvolve: replayDeconvolve,
};

/** Replays one row through the custom function; checks the bits and the fixture value. */
function replay(f64: XprecFft, r: FixtureRow): void {
  const what = r.function + " " + r.args.join(";").slice(0, 30);
  const run = REPLAY[r.function];
  assert.ok(run !== undefined, "no replay for " + r.function);
  run({ f64, r, lim: Number(r.scale) * 2 ** -100, e: numbers(r.value), what });
}

await test("every fixture row of a bound function replays", async (): Promise<void> => {
  const f64 = await load();
  const all = readFixtures();
  assert.equal(all.length, 515, "fixture row count");
  let replayed = 0;
  let notBound = 0;
  for (const r of all) {
    if (!REPLAYED.includes(r.function)) {
      notBound += 1;
      continue;
    }
    assert.equal(r.error, "", "no error rows are expected for " + r.function);
    replay(f64, r);
    replayed += 1;
  }
  console.log("replayed " + String(replayed) + " rows; not bound " + String(notBound));
  assert.ok(replayed > 0, "an empty replay fails");
  assert.equal(replayed + notBound, all.length);
  assert.equal(replayed, 75);
});

await test("every wrapper member has a custom function or is listed", async (): Promise<void> => {
  const f64 = await load();
  const exported = new Set(Object.keys(functions));
  const missing = Object.keys(f64).filter((m) => !exported.has(m) && !UNBOUND.includes(m));
  assert.deepEqual(missing, [], "wrapper members without a custom function: " + missing.join(", "));
  assert.deepEqual(
    UNBOUND.filter((m) => !(m in f64)),
    NOT_IN_WRAPPER,
    "the list of names the wrapper does not give changed",
  );
});

await test("uncertainty functions keep the bits of the plain ones", async (): Promise<void> => {
  const f64 = await load();
  const x = [1, 0, 0.5, 0, -2, 0, 0.25, 0];
  const std = [[0.1], [0.2]];
  const u = functions.fftU(rowsOf(x, 4), -1, std).flat();
  const plain = functions.fft(rowsOf(x, 4), -1).flat();
  sameBits(u.slice(0, plain.length), plain, "fft_u values");
  assert.equal(u.length, plain.length + 3 * 2);
  assert.equal(functions.convolveScratchLen(4, 3), f64.convolveScratchLen(4, 3));
  assert.equal(functions.cztScratchLen(4, 3), f64.cztScratchLen(4, 3));
  assert.equal(functions.deconvolveScratchLen(4), f64.deconvolveScratchLen(4));
  const half = functions.rfft(asRange([1, 0, 2, 0, 3, 0, 4, 0])).flat();
  assert.equal(functions.irfft(rowsOf(half, 4), 4).flat().length, 8);
  const c = functions.convolveU(asRange([1, 0, 2, 0]), asRange([3, 0, 4, 0]), [[0.1]], [[0.1]]);
  assert.equal(c.length, 6 + 3);
  const z = functions.cztU(rowsOf(x, 4), 0, 0.25, 2, std).flat();
  sameBits(z.slice(0, 8), functions.czt(rowsOf(x, 4), 0, 0.25, 2).flat(), "czt_u values");
  const d = functions.deconvolveU(asRange([1, 0, 2, 0]), asRange([1, 0, 0, 0]), [[0.1]]).flat();
  assert.equal(d.length, 4 + 2 + 1);
  assert.throws(() => functions.fftU(rowsOf(x, 4), 2, std), /#NUM!.*direction/);
  assert.throws(() => functions.irfft([[1, 0, 0, 0]], -1), /#NUM!.*n/);
});
