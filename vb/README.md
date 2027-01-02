# ricemath-xprec-fft for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

This page is for VB.NET on .NET 10 or newer. Visual Basic calls the C# assembly
`RiceMath.XprecFft`. There is no second wrapper. It gives Fourier transforms, convolution,
chirp transforms and circular deconvolution with about 32 decimal digits, twice the digits of a `Double`.

VBA in Office is not covered by this page. For Excel, see the page [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md).

## Install

```sh
dotnet add package RiceMath.XprecFft
```

If the registry does not have this version, build it from the source. Run these steps in a checkout of this repository.

1. Build the C library: `cargo build --release -p ricemath-xprec-fft-capi`
2. In your Visual Basic project file, add a project reference to the C# assembly:
   `<ProjectReference Include="csharp/src/RiceMath.XprecFft.csproj" />`
   (use the right relative path).
3. Set the environment variable `RICEMATH_XPREC_FFT_LIB` to the C library of step 1, for example
   `export RICEMATH_XPREC_FFT_LIB=$PWD/target/release/libricemath_xprec_fft_capi.so`.

## Example

```vb
Imports System
Imports RiceMath.XprecFft

Module Example
    Sub Main()
        Dim a As DoubleDouble() = {FftLibrary.From(1.0), FftLibrary.From(2.0), FftLibrary.From(3.0)}
        Dim b As DoubleDouble() = {FftLibrary.From(0.0), FftLibrary.From(1.0), FftLibrary.From(0.5)}
        Dim parts As New System.Collections.Generic.List(Of String)
        For Each p As DoubleDouble In FftLibrary.Convolve(a, b)
            parts.Add(p.Hi.ToString("0.0", System.Globalization.CultureInfo.InvariantCulture))
        Next
        Console.WriteLine(String.Join(" ", parts))

        Try
            FftLibrary.Convolve(New DoubleDouble() {}, b)
        Catch e As XprecFftException
            Console.WriteLine("{0} {1}", e.Kind, e.Name)
        End Try
    End Sub
End Module
```

Output:

```text
0.0 1.0 2.5 4.0 1.5
InvalidInput a
```

The first line is the convolution of the two lists. The second line is an error:
the first list is empty, and the library rejects it.

## How to read an error

Every error is an `XprecFftException`. Catch it with `Try ... Catch e As XprecFftException`. It has these fields:

- `Kind`: the enum `ErrorKind`. It is `InvalidInput` (an argument breaks an input rule),
  `Length` (a list has the wrong length), `Overflow` (a result does not fit),
  `NullPointer` or `Internal`.
- `Name`: the name of the argument that caused the error, such as `a` or `std_dev`.
- `Reason`: a short text of the cause.

The process does not stop. No method returns a status number.

## How to read a result with a standard deviation

A call with a list of standard deviations gives a structure with two fields.
`Value` holds the result, the same as the plain call. `Variance` holds the variance of each item.
`Deconvolve` also gives `Factor`, the noise growth. The standard deviation of an item is the square root of its variance.
`Variance(Re, Im, Cov)` is for complex items: the variance of each part and their covariance.
`AmplitudePhaseUncertainty` turns a complex value and its `Variance` into the uncertainty of amplitude and phase.

```vb
Dim result As RealWithVariance = FftLibrary.Convolve(a, b, New Double() {0.5}, New Double() {0.25})
Console.WriteLine(result.Variance.Length)
```

## Functions

The table has one line for each method. A method with an uncertainty argument is the overload of the plain name.
See the [function guide](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/functions.md) for the mathematics in plain words.
Lists go in as arrays and come out as arrays. This library has no `Single` form and no callback.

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

Version 0.1.0 is the first release. The Visual Basic page, example and tests call the C# assembly.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
