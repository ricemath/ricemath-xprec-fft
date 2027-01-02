# ricemath-xprec-fft for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits, twice the digits of a `double`. The assembly
`RiceMath.XprecFft` calls the C library with source-generated P/Invoke.
It needs .NET 10 and no other package.

## Install

### From NuGet

```sh
dotnet add package RiceMath.XprecFft
```

If the registry does not have this version, build it from the source: run these steps in a checkout of this repository.

1. Build the C library: `cargo build --release -p ricemath-xprec-fft-capi`
2. Build the assembly: `dotnet build csharp/src/RiceMath.XprecFft.csproj`
3. In your project, add a reference to it:
   `dotnet add reference csharp/src/RiceMath.XprecFft.csproj`
4. Set the environment variable `RICEMATH_XPREC_FFT_LIB` to the C library that step 1 made, for example
   `export RICEMATH_XPREC_FFT_LIB=$PWD/target/release/libricemath_xprec_fft_capi.so`.

### From NuGet

```
dotnet add package RiceMath.XprecFft
```

The NuGet package `RiceMath.XprecFft` holds the assembly, its XML documentation and the
C library for each platform in `runtimes/<rid>/native/`. It has no package dependency.
With the package, you do not install a C library.

Platforms in the package (all are built by `.github/workflows/nuget.yml`):

- `linux-x64`
- `linux-arm64`
- `osx-x64`
- `osx-arm64`
- `win-x64`

No platform that .NET supports is left out of this list except those that the workflow
does not build (for example `win-arm64`, `linux-musl-x64`, `linux-arm` and `win-x86`). On these, set
`RICEMATH_XPREC_FFT_LIB` to a C library that you built with Cargo.

The loader looks for the C library in this order:

1. The file that the environment variable `RICEMATH_XPREC_FFT_LIB` names.
2. The library next to the assembly (the file of the package).
3. The system search path.

When none works, the error names the variable and the expected file name:
`libricemath_xprec_fft_capi.so` on Linux, `libricemath_xprec_fft_capi.dylib` on macOS and
`ricemath_xprec_fft_capi.dll` on Windows.

## Example

```csharp
using RiceMath.XprecFft;

DoubleDouble[] a = [FftLibrary.From(1), FftLibrary.From(2), FftLibrary.From(3)];
DoubleDouble[] b = [FftLibrary.From(0), FftLibrary.From(1), FftLibrary.From(0.5)];
DoubleDouble[] product = FftLibrary.Convolve(a, b);
Console.WriteLine(string.Join(" ", product.Select(p => p.Hi.ToString("0.0", System.Globalization.CultureInfo.InvariantCulture))));

try
{
    FftLibrary.Convolve([], b);
}
catch (XprecFftException e)
{
    Console.WriteLine($"{e.Kind} {e.Name}");
}
```

Output:

```text
0.0 1.0 2.5 4.0 1.5
InvalidInput a
```

The first line is the convolution of the two lists. The second line is an error:
the first list is empty, and the library rejects it.

## F#

```fsharp
open RiceMath.XprecFft

let a = [| FftLibrary.From 1.0; FftLibrary.From 2.0; FftLibrary.From 3.0 |]
let b = [| FftLibrary.From 0.0; FftLibrary.From 1.0; FftLibrary.From 0.5 |]
let product = FftLibrary.Convolve(a, b)
for p in product do printf "%g " p.Hi
```

## Visual Basic

```vb
Imports RiceMath.XprecFft

Module Example
    Sub Main()
        Dim a = {FftLibrary.From(1.0), FftLibrary.From(2.0), FftLibrary.From(3.0)}
        Dim b = {FftLibrary.From(0.0), FftLibrary.From(1.0), FftLibrary.From(0.5)}
        For Each p In FftLibrary.Convolve(a, b)
            Console.Write("{0} ", p.Hi)
        Next
    End Sub
End Module
```

## How to read an error

Every error is an `XprecFftException`. It has these fields:

- `Kind`: the enum `ErrorKind`. It is `InvalidInput` (an argument breaks an input rule),
  `Length` (a list has the wrong length), `Overflow` (a result does not fit),
  `NullPointer` or `Internal`.
- `Name`: the name of the argument that caused the error, such as `a` or `std_dev`.
- `Reason`: a short text of the cause.

The message reads `Kind: Name: Reason`. The process does not stop. No method returns a status number.

## Types

- `DoubleDouble(Hi, Lo)`: a number with about 32 digits. It is the sum of two `double` parts.
- `ComplexDouble(Re, Im)`: a complex number of two `DoubleDouble` parts.
- `StdDev(Re, Im)`: the standard uncertainty of a complex input.
- `Variance(Re, Im, Cov)`: the variance of a complex output and the covariance of its parts.
- `Direction`: `Forward` or `Inverse`.
- `PolarUncertainty(Amplitude, Phase)`: the uncertainty of an amplitude and a phase.

Lists go in as `ReadOnlySpan<T>` and come out as arrays. This package uses the
`double` form, so there is no `float` overload. The header has no callback, so no
method takes a delegate. The number forms listed below have no method in this package.

## Functions

A method with an uncertainty argument is the overload of the plain name; it calls the
function of the C library that ends with `_u`. See the
[function guide](../docs/pages/functions.md) for the mathematics in plain words.

| Method | Inputs and result |
| --- | --- |
| `New(hi, lo)` | Two parts. Result: the `DoubleDouble` of their sum. Fails if the parts are not finite. |
| `From(value)` | A `double`. Result: the same number as a `DoubleDouble`. |
| `Hi(value)` | A `DoubleDouble`. Result: its leading part. |
| `Lo(value)` | A `DoubleDouble`. Result: its trailing part. |
| `IsFinite(value)` | A `DoubleDouble`. Result: `true` when it is finite. |
| `Add(a, b)` | Two `DoubleDouble`. Result: the sum. |
| `Sub(a, b)` | Two `DoubleDouble`. Result: the difference. |
| `Mul(a, b)` | Two `DoubleDouble`. Result: the product. |
| `Div(a, b)` | Two `DoubleDouble`. Result: the quotient. Fails when `b` is zero. |
| `Neg(value)` | A `DoubleDouble`. Result: its negative. |
| `Sqrt(value)` | A `DoubleDouble`. Result: the square root. Fails when it is negative. |
| `Unit(k, n)` | Integers `k` and `n`. Result: the complex number cos and sin of 2 pi k / n. |
| `FftScratchLen(n)` | A length. Result: the workspace of `Fft`, in complex elements. The methods make their own workspace. |
| `ConvolveScratchLen(n, m)` | Two lengths. Result: the workspace of `Convolve`. |
| `CztScratchLen(n, count)` | A length and a bin count. Result: the workspace of `Czt`. |
| `DeconvolveScratchLen(n)` | A length. Result: the workspace of `Deconvolve`. |
| `Fft(x, direction)` | Complex samples of any length and a `Direction`. Result: the transform, with the same length. Add `ReadOnlySpan<StdDev>` to get `ComplexWithVariance`. |
| `Rfft(x)` | Real samples. Result: the half spectrum. Add `ReadOnlySpan<double>` (one uncertainty for each sample, or one for all) to get `ComplexWithVariance`. |
| `Irfft(x, n)` | A half spectrum and the output length `n`. Result: `n` real samples. |
| `Convolve(a, b)` | Two real lists. Result: the linear convolution, `a.Length + b.Length - 1` items. Add two `ReadOnlySpan<double>` of uncertainties to get `RealWithVariance`. |
| `Czt(x, start, step, count)` | Complex samples, the first frequency, the frequency step (in cycles per sample) and the bin count. Result: `count` complex values. Add `ReadOnlySpan<StdDev>` to get `ComplexWithVariance`. |
| `Deconvolve(y, h)` | A signal and a filter of the same length. Result: `Deconvolution` with the restored signal and the noise growth `Factor`. Add `ReadOnlySpan<double>` to get `DeconvolutionWithVariance`. |
| `AmplitudePhaseUncertainty(value, variance)` | A complex value and its `Variance`. Result: `PolarUncertainty` with the uncertainty of amplitude and phase. |

## Release notes

Version 0.1.0 is the first release. It has a method for every function of the C library,
the loader, one exception class, and a replay of the fixtures from 4 threads.

## Source

[Source folder](https://github.com/ricemath/ricemath-xprec-fft/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

`czt_f32` has no C# method: the forms of this language come with its own task.
`czt_ratio` has no C# method: the forms of this language come with its own task.
`czt_i64` has no C# method: the forms of this language come with its own task.
`deconvolve_f32` has no C# method: the forms of this language come with its own task.
