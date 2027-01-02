# @ricemath/xprec-fft

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Fourier transform, convolution, chirp z-transform and deconvolution with about 32 decimal digits.
Each number is a pair of `f64` values (a double-double). The package is WebAssembly with a small
JavaScript module. It works on web pages and in Node. It has no dependency.
Results have the same bits on every platform.

## Install

```sh
npm install @ricemath/xprec-fft
```

If the registry does not have this version, build it from the source:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-xprec-fft-wasm
cp target/wasm32-unknown-unknown/release/ricemath_xprec_fft_wasm.wasm wasm/js/xprec_fft.wasm
```


## Number layout

- A double-double value is a pair `[hi, lo]`.
- A real sequence is a flat array of pairs: `[hi0, lo0, hi1, lo1, ...]`.
- A complex sequence is a flat array of groups `[reHi, reLo, imHi, imLo, ...]`.
- Inputs are `number[]` or typed arrays. Outputs are `Float64Array`.
- An integer that can be above 2^53 is a `bigint` (only `unit`).

## Example

```js
import { readFileSync } from 'node:fs';
import { init } from '@ricemath/xprec-fft';

const api = await init(readFileSync(new URL(import.meta.resolve('@ricemath/xprec-fft/xprec_fft.wasm'))));
const x = [1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0]; // 1, 2, 3, 4
const r = api.fft(x, -1, { stdDev: [0.5, 0.5] });
console.log(Array.from(r.value.slice(0, 4)).join(' '));
console.log(Array.from(r.variance.slice(0, 3)).join(' '));
try {
  api.fft(x, -1, { stdDev: [-1, 0] });
} catch (e) {
  console.log(e.kind, e.argument, e.reason);
}
```

Output:

```text
10 0 0 0
1 1 0
invalid_input std_dev must be finite and not negative
```

## Errors

Every error is an `XprecFftError` with three fields:

- `kind`: `invalid_input`, `length`, `overflow` or `internal`.
- `argument`: the name of the argument, as in the Rust crate (for example `x`, `std_dev`).
- `reason`: the rule that the argument breaks.

The memory of a call is given back after each call, also after an error.

## Uncertainty

A function that takes measured samples has the optional argument `stdDev`.
The result is then an object with `value` and `variance`.
`stdDev` has one standard uncertainty for each sample, or one value for all samples.
Each value is finite and not negative, else an error names `std_dev`.
For complex samples there is a pair `[re, im]` for each sample.
The errors of two samples are independent.
The value part has the same bits as the call without `stdDev`.
A `stdDev` of zeros gives a variance of zero.

- A complex output has three numbers: the variance of Re y, the variance of Im y, and their covariance.
- A real output has its variance (the square of the standard uncertainty).
- Linear transforms (`fft`, `rfft`, `czt`, `deconvolve`) give exact variances.
- `amplitudePhaseUncertainty` uses the first derivative. It is an approximation.

## Functions

Call `init(source)` once. `source` is the wasm file as bytes, a `WebAssembly.Module` or a `fetch` response.
It returns an object with these functions.

| Function | What it does |
| --- | --- |
| `fft(x, direction, {stdDev})` | Complex transform. `direction` is `-1` (no factor) or `1` (factor 1 / n). `stdDev`: `[re, im]` pairs. |
| `rfft(x, {stdDev})` | Transform of real samples. Output has `n / 2 + 1` items. `stdDev`: one number per sample. |
| `irfft(x, n)` | Inverse of `rfft`. `n` is the number of real outputs. |
| `convolve(a, b, {stdDevA, stdDevB})` | Linear convolution of real sequences. Output has `a + b - 1` items. |
| `czt(x, start, step, count, {stdDev})` | Chirp z-transform at `exp(-2 pi i j (start + k step))`. `start` and `step` are in cycles per sample. |
| `deconvolve(y, h, {stdDev})` | Circular deconvolution. Result: `{ value, factor, variance? }`. `factor` is the largest over the smallest spectral size of `h`. `stdDev` is for `y`; `h` is exact. |
| `amplitudePhaseUncertainty(value, variance)` | Standard uncertainty of amplitude and phase from `[reHi, reLo, imHi, imLo]` and `[re, im, cov]`. An error when the value is zero within its uncertainty. |
| `ddNew(hi, lo)`, `ddFrom(x)` | Make a double-double. |
| `ddHi(v)`, `ddLo(v)`, `ddIsFinite(v)` | Parts of a value. |
| `ddAdd`, `ddSub`, `ddMul`, `ddDiv`, `ddNeg`, `ddSqrt` | Arithmetic. `ddSqrt` rejects a negative value. |
| `unit(k, n)` | Cosine and sine of `2 pi k / n` as a complex value. `k` and `n` are `bigint`. |
| `fftScratchLen(n)`, `convolveScratchLen(n, m)`, `cztScratchLen(n, count)`, `deconvolveScratchLen(n)` | Scratch sizes of the Rust crate. The package makes its own scratch. |

Licence: MIT OR Apache-2.0.

## Release notes

Version 0.1.0 adds the WebAssembly package `@ricemath/xprec-fft` with a JavaScript module, types and a Node replay of the fixtures..

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

Each function has the plain form. It takes `number` values and gives `number` values.
Some functions have more forms. The name has an ending.

- `nameF32` rounds each real argument to single precision (`Math.fround`). A finite number
  above the range of `f32` is an error. The function then runs as the plain form.
- `nameRatio` takes each real argument as a `bigint` or as `{ num, den }` with `bigint` parts.
  The two kinds can be mixed. The value is rounded one time to a `number`. A part above
  2^53 or below -2^53 is an error, because `number` cannot hold it exact. A part outside the
  range of a 64-bit integer is an error. A denominator of 0 is an error.

```js
import { readFileSync } from 'node:fs';
import { init } from '@ricemath/xprec-fft';

const api = await init(readFileSync(new URL(import.meta.resolve('@ricemath/xprec-fft/xprec_fft.wasm'))));
const x = [1, 0, 0, 0, 0, 0, 0, 0];
console.log(api.czt(x, 0.125, 0.25, 2)[0]);
console.log(api.cztF32(x, 0.1, 0.25, 2)[0]); // start becomes Math.fround(0.1)
console.log(api.cztRatio(x, { num: 1n, den: 8n }, 1n, 2)[0]);
console.log(api.cztRatio(x, 1n, 2n, 2)[0]);
console.log(api.deconvolveF32([3, 0, 4, 0], [1, 0, 0, 0]).factor);
try {
  api.cztRatio(x, 2n ** 53n + 1n, 1n, 2);
} catch (e) {
  console.log(e.kind, e.argument);
}
```

Output:

```text
1
1
1
1
1
invalid_input start
```

`czt` has `cztF32` and `cztRatio`. `deconvolve` has `deconvolveF32`. The result of `deconvolve`
has no real argument, so it has no ratio form.

These functions have no such form, because their arguments are sample lists, counts or
buffers that this package fills itself: `fft`, `rfft`, `irfft`, `convolve`, `unit`,
`fftScratchLen`, `convolveScratchLen`, `cztScratchLen`, `deconvolveScratchLen`.
`fft`, `rfft`, `convolve` and `czt` take uncertainties through `options`.
