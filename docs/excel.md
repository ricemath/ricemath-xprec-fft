# Excel add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#vb)

The Excel add-in gives the Fourier functions of this library as Excel custom functions in the namespace `XPRECFFT`. The functions use double precision only. They call the WebAssembly module of the library: no mathematics is in the add-in.

## Install

The add-in is not signed. Nothing is published: there is no AppSource entry and no npm package. A native add-in over the C library is not available yet.

Do these steps by hand on your computer.

These steps are owner steps. The gate does not run them.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in, and choose the manifest.

The URLs in the manifest are placeholders. The online check `office-addin-manifest validate` is a check that you can run.

## Functions

Each function has the Excel name `XPRECFFT.<ID>`. A range is read row by row. A double-double number is a pair `hi`, `lo` of two cells. A whole number must be an integer from 0 to 2^53 (counts: 0 to 2^32).

| Id | Arguments | Rust function |
| --- | --- | --- |
| `UNIT` | `k` (index, 0 to 2^53), `n` (points, 1 to 2^53) | `unit` |
| `FFT_SCRATCH_LEN` | `n` (samples, 0 to 2^32) | `fft_scratch_len` |
| `FFT` | `x` (range, re hi, re lo, im hi, im lo), `direction` (-1 or 1) | `fft` |
| `RFFT` | `x` (range of real samples) | `rfft` |
| `IRFFT` | `x` (half spectrum), `n` (samples, 0 to 2^32) | `irfft` |
| `FFT_U` | `x`, `direction`, `stdDev` (standard deviations, one per sample or one in all) | `fft` with `std_dev` |
| `RFFT_U` | `x`, `stdDev` | `rfft` with `std_dev` |
| `CONVOLVE_SCRATCH_LEN` | `n`, `m` (samples, 0 to 2^32) | `convolve_scratch_len` |
| `CZT_SCRATCH_LEN` | `n`, `count` (0 to 2^32) | `czt_scratch_len` |
| `CONVOLVE` | `a`, `b` (hi, lo pairs) | `convolve` |
| `CONVOLVE_U` | `a`, `b`, `stdA`, `stdB` | `convolve` with `std_dev` |
| `CZT` | `x`, `start`, `step` (cycles per sample), `count` (0 to 2^32) | `czt` |
| `CZT_U` | `x`, `start`, `step`, `count`, `stdDev` | `czt` with `std_dev` |
| `DECONVOLVE_SCRATCH_LEN` | `n` (samples, 0 to 2^32) | `deconvolve_scratch_len` |
| `DECONVOLVE` | `y`, `kernel` (hi, lo pairs) | `deconvolve` |
| `DECONVOLVE_U` | `y`, `kernel`, `stdDev` | `deconvolve` with `std_dev` |

A function that gives a list gives one column. A function with the suffix `_U` gives the values first, then the variances.

## Errors

The add-in maps each error of the wasm wrapper to an Excel error:

| Cause | Excel error |
| --- | --- |
| `invalid_input` (a bad argument) | `#NUM!` |
| `length`, `overflow`, `internal` | `#VALUE!` |

The hover message of the cell has the text `<kind> <argument>: <reason>`, for example `invalid input n: must not be 0`.

## How it works

One shared runtime page (`excel/src/functions.html`) loads the wasm module and registers every function. The file `functions.json` is generated from the JSDoc comments of `excel/src/functions.ts`. The Rust code does all the mathematics; the TypeScript code only checks the arguments, flattens ranges and maps errors.

## Example

The example loads the wasm module from its first argument and prints the formulas as an Excel user sees them. A test keeps the output equal to this document.

<!-- expected output of excel/examples/example.ts -->

```text
=XPRECFFT.FFT_SCRATCH_LEN(8)                                       32
=XPRECFFT.CONVOLVE_SCRATCH_LEN(4, 3)                               56
=XPRECFFT.UNIT(1, 8)                                               0.707106781187
=XPRECFFT.RFFT({1, 2, 3, 4})                                       10
=XPRECFFT.FFT({1, 0, 0, 0; 2, 0, 0, 0}, -1)                        3
=XPRECFFT.UNIT(1, 0)                                               #NUM! invalid input n: must not be 0
=XPRECFFT.FFT_U({1, 0, 0, 0; 2, 0, 0, 0}, -1, {1, 0, 1, 0, 1, 0})  #VALUE! length std_dev: wrong length
```

The source:

```ts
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

/** Makes a range from its rows. */
function range(...cells: number[][]): number[][] {
  return cells;
}

// Two samples, each as re hi, re lo, im hi, im lo. Three standard deviations are too many.
const two = range([1, 0, 0, 0], [2, 0, 0, 0]);
const spread = range([1, 0, 1, 0, 1, 0]);

const rows: [string, string][] = [
  ["=XPRECFFT.FFT_SCRATCH_LEN(8)", first(functions.fftScratchLen(8))],
  ["=XPRECFFT.CONVOLVE_SCRATCH_LEN(4, 3)", first(functions.convolveScratchLen(4, 3))],
  ["=XPRECFFT.UNIT(1, 8)", first(functions.unit(1, 8))],
  ["=XPRECFFT.RFFT({1, 2, 3, 4})", first(functions.rfft([[1, 2, 3, 4]]))],
  ["=XPRECFFT.FFT({1, 0, 0, 0; 2, 0, 0, 0}, -1)", first(functions.fft(two, -1))],
  ["=XPRECFFT.UNIT(1, 0)", failure(() => functions.unit(1, 0))],
  [
    "=XPRECFFT.FFT_U({1, 0, 0, 0; 2, 0, 0, 0}, -1, {1, 0, 1, 0, 1, 0})",
    failure(() => functions.fftU(two, -1, spread)),
  ],
];

const width = Math.max(...rows.map(([f]) => f.length));
for (const [formula, shown] of rows) {
  console.log(formula.padEnd(width) + "  " + shown);
}
```



See [language coverage](language-coverage.md) for the functions that this language has under another name or has not.

## Release notes

Version 0.1.0 adds the Excel custom functions over the WebAssembly wrapper. Nothing is published.

## Technical notes

### Lint and tests

The gate runs these steps: `functions.json` check, `tsc --strict`, eslint (typescript-eslint strict), prettier, manifest check, the Node tests in `excel/tests/` and the add-in build. The host tools are in a prefix:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception is a line in the baseline file of the repository. Inline `eslint-disable` comments are not allowed.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
