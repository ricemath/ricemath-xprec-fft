# ricemath-xprec-fft for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits. The Swift package is a thin layer over the C library of this
project. It gives functions that throw, `Double` and `Float` forms, and results with field names.
It does no calculation itself.

It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

This package is not on a package index. Use it as a path dependency on the `swift/` folder of a
checkout of this repository.

1. Build the C library: `cargo build --release -p ricemath-xprec-fft-capi`
2. In your `Package.swift`, add the dependency `.package(path: "/path/to/checkout/swift")` and the product `.product(name: "RiceMathXprecFft", package: "swift")` to your target.
3. Build with the library folder on the command line:
   `swift build -Xlinker -L -Xlinker /path/to/checkout/target/release -Xlinker -rpath -Xlinker /path/to/checkout/target/release`

## Example

```swift
import RiceMathXprecFft

let a: [Double] = [1, 0, 2, 0]
let b: [Double] = [3, 0, 4, 0]
do {
    let c = try XprecFft.convolve(a, b)
    print("convolve: \(c[0]) \(c[2]) \(c[4])")
    _ = try XprecFft.unit(k: 1, n: 0)
} catch let error as XprecFftError {
    print("error: \(error.kind) \(error.argument)")
} catch {
    print("unexpected: \(error)")
}
```

Output:

```text
convolve: 3.0 10.0 8.0
error: invalidInput n
```

## Errors

A rejected input throws `XprecFftError`. Its field `kind` is one of `invalidInput`, `length`,
`overflow`, `nullPointer` or `internalFault`. The field `argument` is the name of the argument
and `reason` says why. The program does not stop.

## Results with a standard deviation

A call with the name end `U` takes the standard deviation of each input sample. It returns
`Uncertain`, with the fields `values` and `variances`. A variance is the square of a standard
deviation, in squared units: read the standard deviation of a result as the square root of its
variance. `deconvolveU` returns `Deconvolution`, with the fields `values`, `factor` and `variances`.
`amplitudePhaseUncertainty` turns a complex value and its `Variance` into `PolarUncertainty`:
the standard deviation of the amplitude, in the unit of the value, and of the phase, in radians.
This library gives no note text with a result.

## Data layout

A double-double number is two `Double` values, `hi` then `lo`. A complex array is four `Double`
values for each sample: `re.hi, re.lo, im.hi, im.lo`. A real array is two `Double` values for each
sample. A complex variance is three `Double` values: `re`, `im`, `cov`. For `fftU` and `cztU`, a
`stdDev` array has one pair (`re`, `im`) for each sample, or one pair for all samples. For `rfftU`,
`convolveU` and `deconvolveU` it has one value for each sample, or one value for all samples.
A `Float` form takes `[Float]`, calculates in `Double` and rounds the result to `Float`.

## Functions

All functions are static functions of the enum `XprecFft`. They are safe to call from many
threads. Each name is the name in [the function list](../docs/pages/functions.md) in
lowerCamelCase. The unit of a sample is the unit of your data; the unit of a variance is the
square of it. This package has no `bulk` or `batch` call.

| Function | Inputs | Result |
|---|---|---|
| `create` (the `new` function) | `hi`, `lo` (default 0.0) | `DoubleDouble` |
| `fromDouble` | `value` | `DoubleDouble` |
| `hi` | `DoubleDouble` | `Double` |
| `lo` | `DoubleDouble` | `Double` |
| `isFinite` | `DoubleDouble` | `Bool` |
| `add`, `sub`, `mul`, `div` | two `DoubleDouble` | `DoubleDouble`, in the unit of the inputs (`mul`: product of units, `div`: quotient) |
| `neg`, `sqrt` | `DoubleDouble` | `DoubleDouble` (`sqrt`: square root of the unit) |
| `unit` | `k`, `n` (Int) | `ComplexDouble`, no unit |
| `fftScratchLen` | `n` | Int, a count of complex numbers |
| `convolveScratchLen` | `n`, `m` | Int, a count of complex numbers |
| `cztScratchLen` | `n`, `count` | Int, a count of complex numbers |
| `deconvolveScratchLen` | `n` | Int, a count of complex numbers |
| `fft` (`Double` and `Float`) | complex samples, `direction` (default -1) | complex array, unit of the samples |
| `fftU` | samples, `stdDev`, `direction` | `Uncertain`, variances in squared unit |
| `rfft` (`Double` and `Float`) | real samples | complex array, unit of the samples |
| `rfftU` | real samples, `stdDev` | `Uncertain`, variances in squared unit |
| `irfft` (`Double` and `Float`) | spectrum, `n` | real array, unit of the spectrum |
| `convolve` (`Double` and `Float`) | two lists | list, product of the units |
| `convolveU` | two lists, `stdDevA`, `stdDevB` | `Uncertain`, variances in squared unit |
| `czt` (`Double` and `Float`) | samples, `start`, `step`, `count` | complex array, unit of the samples |
| `cztU` | samples, `start`, `step`, `count`, `stdDev` | `Uncertain`, variances in squared unit |
| `deconvolve` | `y`, kernel `h` | `Deconvolution`, unit of `y` per unit of `h` |
| `deconvolveU` | `y`, `h`, `stdDev` | `Deconvolution` with `variances` |
| `amplitudePhaseUncertainty` | `ComplexDouble`, `Variance` | `PolarUncertainty`: amplitude in the unit of the value, phase in radians |

Every function of the C library has a call in this package, so no function is left out.
The file `swift/not-in-this-package.tsv` lists each function that the package lacks; it is empty now.

## Release notes

0.1.0: first version.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The C names `czt_f32`, `czt_ratio`, `czt_i64`, and `deconvolve_f32` are excluded.
The forms of this language come with its own task.
