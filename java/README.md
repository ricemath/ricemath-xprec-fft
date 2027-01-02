# ricemath-xprec-fft for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits. The package calls the C library with the Java
Foreign Function and Memory API. It has no JNI code and no other dependency.

It needs Java 22 or later. Start Java with `--enable-native-access=ALL-UNNAMED`.

## Install

Install with Maven using this dependency in your `pom.xml`:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-xprec-fft</artifactId>
  <version>0.1.0</version>
</dependency>
```

Or install with Gradle:

```groovy
implementation 'com.ricemath:ricemath-xprec-fft:0.1.0'
```


### Build from the source

If the registry does not have this version, build it from the source. Run these steps in a checkout of this repository.

1. Build the C library: `cargo build --release -p ricemath-xprec-fft-capi`
2. Compile the classes: `javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')`
3. Make the jar: `jar --create --file ricemath-xprec-fft.jar -C build/classes .`
4. Start Java with the jar on the class path and the system property that names the C library:
   `java --enable-native-access=ALL-UNNAMED -Dricemath.xprec-fft.lib=$PWD/target/release/libricemath_xprec_fft_capi.so -cp ricemath-xprec-fft.jar:. Basic`

The released jar holds the C library for each platform. With it, you need no other install.

## Platforms

The jar holds `native/<os>-<arch>/<file>` for:

- linux-x86_64, linux-aarch64
- macos-x86_64, macos-aarch64
- windows-x86_64, windows-aarch64

For another platform, the loader stops with an error that names the platform.
Then set the system property `ricemath.xprec-fft.lib` (or the environment variable
`RICEMATH_XPREC_FFT_LIB`) to the path of your own build of the C library.

To load a library from a path, the loader checks in this order: the system property
`ricemath.xprec-fft.lib`, the environment variable `RICEMATH_XPREC_FFT_LIB`, the library in the
jar, then the system library path. If none works, the error names the property and the file name.

## Example

```java
import com.ricemath.xprecfft.XprecFft;
import com.ricemath.xprecfft.XprecFftException;

public final class Basic {
    public static void main(final String[] args) {
        final double[] a = {1.0, 0.0, 2.0, 0.0};
        final double[] b = {3.0, 0.0, 4.0, 0.0};
        final double[] c = XprecFft.convolve(a, b);
        System.out.println("convolve: " + c[0] + " " + c[2] + " " + c[4]);
        try {
            XprecFft.unit(1, 0);
        } catch (XprecFftException error) {
            System.out.println("error: " + error.kind() + " " + error.argument());
        }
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
name of the argument and `reason()` says why. The process does not stop. No status code is returned.

## Data layout

A double-double number is two `double` values, `hi` then `lo`. A complex array is four
`double` values for each sample: `re.hi, re.lo, im.hi, im.lo`. A real array is two `double`
values for each sample. Variances are three `double` values for each sample: `re`, `im`, `cov`.
A `stdDev` array has one value pair (`re`, `im`) for each sample, or one pair for all samples.

## Functions

All methods are static methods of `com.ricemath.xprecfft.XprecFft` and are safe to call from
many threads. Each name is the name in [the function list](../docs/pages/functions.md) in
lowerCamelCase. Read that page for the inputs, units, result and failure cases of each one.

- Numbers: `create` (the `new` function), `fromDouble`, `hi`, `lo`, `isFinite`, `add`, `sub`,
  `mul`, `div`, `neg`, `sqrt`. They take and return the record `DoubleDouble`.
- `unit(k, n)`: the root of unity cos and sin of 2 pi k / n, as a `ComplexDouble`.
- `fftScratchLen`, `convolveScratchLen`, `cztScratchLen`, `deconvolveScratchLen`: the scratch
  sizes of the C library. The Java methods allocate their own scratch, so you need not call them.
- `fft(x, direction)` and `fftU(x, direction, stdDev)`: direction -1 is forward, +1 is inverse
  with the factor 1 / n.
- `rfft(x)`, `rfftU(x, stdDev)` and `irfft(x, n)`: transforms of real samples.
- `convolve(a, b)` and `convolveU(a, b, stdDevA, stdDevB)`: convolution of two lists.
- `czt(x, start, step, count)` and `cztU(..., stdDev)`: the spectrum at chosen frequencies.
- `deconvolve(y, h)` and `deconvolveU(y, h, stdDev)`: circular deconvolution with an exact kernel.
  The result is the record `Deconvolution`.
- `amplitudePhaseUncertainty(value, variance)`: standard uncertainties of amplitude and phase.

Every function of the C library has a Java method, so no function is left out.

## Release notes

0.1.0: first version.

## Source

[Source folder](https://github.com/ricemath/ricemath-xprec-fft/tree/main/java).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

`czt_f32` has no Java method: the forms of this language come with its own task.
`czt_ratio` has no Java method: the forms of this language come with its own task.
`czt_i64` has no Java method: the forms of this language come with its own task.
`deconvolve_f32` has no Java method: the forms of this language come with its own task.
