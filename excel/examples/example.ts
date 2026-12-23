// Prints a small table of formulas and their results, as an Excel user sees them.
// Run: node --experimental-strip-types excel/examples/example.ts <path of the wasm file>
import { readFileSync } from "node:fs";
import { init } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

/** Shows a number with 12 significant digits, as a cell does. */
function cell(v: number): string {
  return Number(v.toPrecision(12)).toString();
}

/** Shows the first cell of a result. */
function first(r: number | number[][]): string {
  return cell(typeof r === "number" ? r : (r[0]?.[0] ?? NaN));
}

/** Shows an error cell: the code, then the hover message. */
function failure(run: () => unknown): string {
  try {
    run();
  } catch (e) {
    return e instanceof Error ? e.message : String(e);
  }
  return "no error";
}

const wasmPath = process.argv[2];
if (wasmPath === undefined) {
  throw new Error("usage: example.ts <path of the wasm file>");
}
setEngine({ f64: await init(readFileSync(wasmPath)) });

const rows: [string, string][] = [
  ["=XPRECFFT.FFT_SCRATCH_LEN(8)", first(functions.fftScratchLen(8))],
  ["=XPRECFFT.CONVOLVE_SCRATCH_LEN(4, 3)", first(functions.convolveScratchLen(4, 3))],
  ["=XPRECFFT.UNIT(1, 8)", first(functions.unit(1, 8))],
  ["=XPRECFFT.RFFT({1, 2, 3, 4})", first(functions.rfft([[1, 2, 3, 4]]))],
  ["=XPRECFFT.FFT({1, 0, 0, 0; 2, 0, 0, 0}, -1)", first(functions.fft([[1, 0, 0, 0], [2, 0, 0, 0]], -1))],
  ["=XPRECFFT.UNIT(1, 0)", failure(() => functions.unit(1, 0))],
  [
    "=XPRECFFT.FFT_U({1, 0, 0, 0; 2, 0, 0, 0}, -1, {1, 0, 1, 0, 1, 0})",
    failure(() => functions.fftU([[1, 0, 0, 0], [2, 0, 0, 0]], -1, [[1, 0, 1, 0, 1, 0]])),
  ],
];

const width = Math.max(...rows.map(([f]) => f.length));
for (const [formula, shown] of rows) {
  console.log(formula.padEnd(width) + "  " + shown);
}
