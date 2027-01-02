# ricemath-xprec-fft for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits. The PHP package calls the C library of this project with the
FFI extension of PHP. It does no calculation itself.

It needs PHP 8.2 or later with the `ffi` extension. It runs on PHP 8.2 to 8.5 with
`error_reporting(E_ALL)` and gives no message. The package is not on a package index.

## Install

Run these steps in a checkout of this repository.

1. Build the C library: `cargo build --release -p ricemath-xprec-fft-capi`
2. Copy the `php/` folder into your project.
3. Tell the package where the library is. The loader tries three places in this order:
   the environment variable `RICEMATH_XPREC_FFT_LIB` (the path of `libricemath_xprec_fft_capi.so`),
   the folder `php/lib/`, then the system search for the file name. When none loads, the
   exception names each place that it tried.
4. Use a Composer path repository in the `composer.json` of your project:
   `"repositories": [{"type": "path", "url": "php"}]`, then require the package
   `ricemath/xprec-fft` from it. Without Composer, use `require 'php/src/autoload.php';`.

The command line allows FFI with the default setting. Start it as
`php -d ffi.enable=1 program.php` to be sure.

### Web server

The default setting `ffi.enable=preload` stops FFI in a web request. This package loads the
library with `FFI::cdef`, which needs `ffi.enable=1` (or `true`) in `php.ini` of the web server.
Preloading (`opcache.preload`) of the files in `php/src/` makes the classes load faster, but it
does not replace `ffi.enable=1`. Any PHP code on that server can then use FFI: set it only on a
server that you control.

## Example

Run it from the root of the checkout.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\XprecFft\XprecFft;
use RiceMath\XprecFft\XprecFftException;

$c = XprecFft::convolve([1.0, 0.0, 2.0, 0.0], [3.0, 0.0, 4.0, 0.0]);
echo 'convolve: ', $c[0], ' ', $c[2], ' ', $c[4], "\n";
try {
    XprecFft::unit(1, 0);
} catch (XprecFftException $error) {
    echo 'error: ', $error->kind->name, ' ', $error->argument, "\n";
}
```

Output:

```text
convolve: 3 10 8
error: InvalidInput n
```

## Errors

A rejected input throws `XprecFftException`. Its field `kind` is the enum `ErrorKind`:
`InvalidInput`, `Length`, `Overflow`, `NullPointer`, `Internal`, or `Load` (the C library did not
load). The field `argument` is the name of the argument and `reason` says why. The program does
not stop: catch the exception and go on.

## Results with a standard deviation

A function with the name end `U` takes the standard deviation of each input sample. It returns
`Uncertain`, with the lists `values` and `variances`. A variance is the square of a standard
deviation, in squared units: read the standard deviation of a result as the square root of its
variance. `deconvolveU` returns `Deconvolution`, with `values`, `factor` and `variances`.
`amplitudePhaseUncertainty` turns a complex value and its `Variance` into `PolarUncertainty`:
the standard deviation of the amplitude, in the unit of the value, and of the phase, in radians.
This library gives no note text with a result.

## Data layout

A double-double number is two floats, `hi` then `lo`. A complex list is four floats for each
sample: `re.hi, re.lo, im.hi, im.lo`. A real list is two floats for each sample. A complex
variance is three floats: `re`, `im`, `cov`. A `stdDev` list for a complex input has one pair
(`re`, `im`) for each sample, or one pair for all samples. A `stdDev` list for a real input has
one float for each sample, or one float for all samples. A PHP `float` is a double: this package
has no separate `float` form. The results are readonly objects.

## Functions

All functions are static methods of `RiceMath\XprecFft\XprecFft`. Each name is the name in
[the function list](../docs/pages/functions.md) in lowerCamelCase. The unit of a sample is the
unit of your data; the unit of a variance is the square of it. This package has no `bulk` or
`batch` call.

| Function | Inputs | Result |
|---|---|---|
| `create` (the `new` function) | `hi`, `lo` (default 0.0) | `DoubleDouble` |
| `fromDouble` | `value` | `DoubleDouble` |
| `hi` | `DoubleDouble` | float |
| `lo` | `DoubleDouble` | float |
| `isFinite` | `DoubleDouble` | bool |
| `add`, `sub`, `mul`, `div` | two `DoubleDouble` | `DoubleDouble`, in the unit of the inputs (`mul`: product of units, `div`: quotient) |
| `neg`, `sqrt` | `DoubleDouble` | `DoubleDouble` (`sqrt`: square root of the unit) |
| `unit` | `k`, `n` (int) | `ComplexDouble`, no unit |
| `fftScratchLen` | `n` | int, a count of complex numbers |
| `convolveScratchLen` | `n`, `m` | int, a count of complex numbers |
| `cztScratchLen` | `n`, `count` | int, a count of complex numbers |
| `deconvolveScratchLen` | `n` | int, a count of complex numbers |
| `fft` | complex samples, `direction` (default -1) | complex list, unit of the samples |
| `fftU` | samples, `stdDev`, `direction` | `Uncertain`, variances in squared unit |
| `rfft` | real samples | complex list, unit of the samples |
| `rfftU` | real samples, `stdDev` | `Uncertain`, variances in squared unit |
| `irfft` | spectrum, `n` | real list, unit of the spectrum |
| `convolve` | two real lists | real list, product of the units |
| `convolveU` | two lists, `stdDevA`, `stdDevB` | `Uncertain`, variances in squared unit |
| `czt` | samples, `start`, `step`, `count` | complex list, unit of the samples |
| `cztU` | samples, `start`, `step`, `count`, `stdDev` | `Uncertain`, variances in squared unit |
| `deconvolve` | `y`, kernel `h` | `Deconvolution`, unit of `y` per unit of `h` |
| `deconvolveU` | `y`, `h`, `stdDev` | `Deconvolution` with `variances` |
| `amplitudePhaseUncertainty` | `ComplexDouble`, `Variance` | `PolarUncertainty`: amplitude in the unit of the value, phase in radians |

Every function of the C library has a call in this package, so no function is left out.
The file `php/not-in-this-package.tsv` lists a function that this package lacks, with the
reason; it is empty now.

## Release notes

0.1.0: first version.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The C names `czt_f32`, `czt_ratio`, `czt_i64`, and `deconvolve_f32` are excluded.
The forms of this language come with its own task.

| C name | Reason |
| --- | --- |
| `cztF32` | The forms of this language come with its own task. |
| `cztRatio` | The forms of this language come with its own task. |
| `cztI64` | The forms of this language come with its own task. |
| `deconvolveF32` | The forms of this language come with its own task. |
