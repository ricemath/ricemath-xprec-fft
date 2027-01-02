# ricemath-xprec-fft for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits. The Kotlin package is a thin layer over the Java classes of this
library. It gives named and default arguments and results with field names. It does no
calculation and makes no native call itself.

It runs on the desktop and server JVM, Java 22 or later. It does not run on Android.
Start the JVM with `--enable-native-access=ALL-UNNAMED`.

## Install

Build it from the source folder with `javac` and `kotlinc`. Run these steps in a checkout of this repository.

1. Build the C library: `cargo build --release -p ricemath-xprec-fft-capi`
2. Compile the Java classes: `javac --release 22 -d build/java $(find java/src/main/java -name '*.java')`
3. Compile the Kotlin layer: `kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin/com/ricemath/xprecfft/kotlin/*.kt`
4. Compile your program with `-cp build/java:build/kotlin`. Start it with `java --enable-native-access=ALL-UNNAMED -Dricemath.xprec-fft.lib=$PWD/target/release/libricemath_xprec_fft_capi.so`, with the Kotlin standard library `kotlin-stdlib.jar` and both folders on the class path.

## Example

```kotlin
import com.ricemath.xprecfft.XprecFftException
import com.ricemath.xprecfft.kotlin.XprecFft

fun main() {
    val a = doubleArrayOf(1.0, 0.0, 2.0, 0.0)
    val b = doubleArrayOf(3.0, 0.0, 4.0, 0.0)
    val c = XprecFft.convolve(a, b)
    println("convolve: ${c[0]} ${c[2]} ${c[4]}")
    try {
        XprecFft.unit(k = 1, n = 0)
    } catch (error: XprecFftException) {
        println("error: ${error.kind()} ${error.argument()}")
    }
}
```

Output:

```text
convolve: 3.0 10.0 8.0
error: INVALID_INPUT n
```

## Errors

A rejected input throws `XprecFftException`, which is unchecked. `kind()` is one of
`INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`. `argument()` is the
name of the argument and `reason()` says why. The program does not stop.

## Results with a standard deviation

A call with the name end `U` takes the standard deviation of each input sample. It returns
`Uncertain`, with the fields `values` and `variances`. A variance is the square of a standard
deviation, in squared units: read the standard deviation of a result as the square root of its
variance. `deconvolveU` returns `Deconvolution`, with the fields `values`, `factor` and `variances`.
`amplitudePhaseUncertainty` turns a complex value and its `Variance` into `PolarUncertainty`:
the standard deviation of the amplitude, in the unit of the value, and of the phase, in radians.
This library gives no note text with a result.

## Data layout

A double-double number is two `double` values, `hi` then `lo`. A complex array is four `double`
values for each sample: `re.hi, re.lo, im.hi, im.lo`. A real array is two `double` values for each
sample. A complex variance is three `double` values: `re`, `im`, `cov`. A `stdDev` array has one
pair (`re`, `im`) for each sample, or one pair for all samples. The Kotlin package has no `float`
form: all values are `Double`.

## Functions

All functions are in the object `com.ricemath.xprecfft.kotlin.XprecFft`. They are safe to call
from many threads. Each name is the name in [the function list](../docs/pages/functions.md) in
lowerCamelCase. The unit of a sample is the unit of your data; the unit of a variance is the
square of it. This package has no `bulk` or `batch` call.

| Function | Inputs | Result |
|---|---|---|
| `create` (the `new` function) | `hi`, `lo` (default 0.0) | `DoubleDouble` |
| `fromDouble` | `value` | `DoubleDouble` |
| `hi` | `DoubleDouble` | `Double` |
| `lo` | `DoubleDouble` | `Double` |
| `isFinite` | `DoubleDouble` | `Boolean` |
| `add`, `sub`, `mul`, `div` | two `DoubleDouble` | `DoubleDouble`, in the unit of the inputs (`mul`: product of units, `div`: quotient) |
| `neg`, `sqrt` | `DoubleDouble` | `DoubleDouble` (`sqrt`: square root of the unit) |
| `unit` | `k`, `n` (Long) | `ComplexDouble`, no unit |
| `fftScratchLen` | `n` | Long, a count of doubles |
| `convolveScratchLen` | `n`, `m` | Long, a count of doubles |
| `cztScratchLen` | `n`, `count` | Long, a count of doubles |
| `deconvolveScratchLen` | `n` | Long, a count of doubles |
| `fft` | complex samples, `direction` (default -1) | complex array, unit of the samples |
| `fftU` | samples, `stdDev`, `direction` | `Uncertain`, variances in squared unit |
| `rfft` | real samples | complex array, unit of the samples |
| `rfftU` | real samples, `stdDev` | `Uncertain`, variances in squared unit |
| `irfft` | spectrum, `n` | real array, unit of the spectrum |
| `convolve` | two lists | list, product of the units |
| `convolveU` | two lists, `stdDevA`, `stdDevB` | `Uncertain`, variances in squared unit |
| `czt` | samples, `start`, `step`, `count` | complex array, unit of the samples |
| `cztU` | samples, `start`, `step`, `count`, `stdDev` | `Uncertain`, variances in squared unit |
| `deconvolve` | `y`, kernel `h` | `Deconvolution`, unit of `y` per unit of `h` |
| `deconvolveU` | `y`, `h`, `stdDev` | `Deconvolution` with `variances` |
| `amplitudePhaseUncertainty` | `ComplexDouble`, `Variance` | `PolarUncertainty`: amplitude in the unit of the value, phase in radians |

Every function of the C library has a call in this package, so no function is left out.
The file `kotlin/not-in-this-package.tsv` lists a function that the Java package lacks; it is empty now.

## Release notes

0.1.0: first version.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The C names `czt_f32`, `czt_ratio`, `czt_i64`, and `deconvolve_f32` are excluded.
The forms of this language come with its own task.
