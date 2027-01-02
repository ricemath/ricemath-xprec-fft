# ricemath-xprec-fft for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

**Blood itself is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

This page is for people who write programs in Blood. The package `ricemath_xprec_fft` is written in Blood. It calls no C library and no Rust library. It gives Fourier transforms, convolution and circular deconvolution with about 32 decimal digits, twice the digits of an `f64`. The chirp z-transform is not in this language yet: see `Not in this language` below.

## Install

Blood has no package registry. Add the package from its Git address with `blood pkg add`. Use a tag or a full commit, and `--path` for the folder of the package:

```sh
blood pkg add https://github.com/ricemath/ricemath-xprec-fft.git --rev FULL_COMMIT_SHA --path blood/xprec_fft
```

`blood pkg add` takes one of `--tag`, `--branch` or `--rev` with a Git address. `--path` picks a folder of the repository. Then run `blood pkg lock`. Pin the compiler in your `workspace.blood` with `toolchain: "0.0.25"`. Run `blood guide packages` for the rules of packages.

## Example

The program below convolves two lists and then shows an error. It is `blood/example/main.blood` in the source folder; the gate builds it, runs it and compares the code and the output with this page.

```blood
namespace example

priv fn list(xs: Vec<f64>) -> Vec<ricemath_xprec_fft.DoubleDouble> {
    let v = Vec.filled<ricemath_xprec_fft.DoubleDouble>(0, ricemath_xprec_fft.DoubleDouble.ZERO)
    for x in xs { v.push(ricemath_xprec_fft.DoubleDouble.from(x)) }
    v
}

priv fn say(text: str) needs { std.sys.Stdio } {
    let r = try std.sys.Stdio.write_out(std.bytes.of_str("$text\n"))
    if r.err() != .None { return }
}

priv fn run() needs { std.sys.Stdio } fails { ricemath_xprec_fft.Error } {
    let a = list([1.0, 2.0, 3.0])
    let b = list([0.0, 1.0, 0.5])
    let out = Vec.filled<ricemath_xprec_fft.DoubleDouble>(5, ricemath_xprec_fft.DoubleDouble.ZERO)
    let scratch = Vec.filled<ricemath_xprec_fft.ComplexDouble>(ricemath_xprec_fft.convolve_scratch_len(3, 3)?, ricemath_xprec_fft.ComplexDouble { })
    ricemath_xprec_fft.convolve(a, b, mut out, scratch)?
    let line = ""
    for i in 0u64..out.len() {
        if i > 0 { line.push(" ") }
        line.push("${std.f64.round(out[i].hi() * 1000000.0) / 1000000.0}")
    }
    say(line)
    let empty = Vec.filled<ricemath_xprec_fft.DoubleDouble>(0, ricemath_xprec_fft.DoubleDouble.ZERO)
    ricemath_xprec_fft.convolve(empty, b, mut out, scratch)?
}

pub fn main() -> u8 {
    provide { std.sys.Host } {
        try { run()? } catch {
            ricemath_xprec_fft.Error.InvalidInput { name, reason } => say("InvalidInput $name")
            ricemath_xprec_fft.Error.Length { .. } => say("Length")
            ricemath_xprec_fft.Error.Overflow { .. } => say("Overflow")
            ricemath_xprec_fft.Error.Write => say("Write")
        }
        0
    }
}
```

Run it in the workspace with `blood run example.main`. Output:

```text
0.0 1.0 2.5 4.0 1.5
InvalidInput a
```

The first line is the convolution of `[1, 2, 3]` and `[0, 1, 0.5]`, rounded to 6 digits. The second line is an error: the first list is empty, and the library rejects it.

## How to read an error

A function that can fail has `fails { Error }`. Call it with `?` to pass the error on, or use `try { ... } catch { ... }`. `Error` has four cases:

- `InvalidInput { name, reason }`: an argument breaks an input rule. `name` is the argument and `reason` is a short text.
- `Length { name, expected, found }`: a list has the wrong length.
- `Overflow { function }`: a result does not fit, or a value is not finite.
- `Write`: a text could not be written.

`Error.message(e)` gives the text of an error. On an error, `out` is unchanged.

## Functions

The functions are in the namespace `ricemath_xprec_fft`. Numbers are `DoubleDouble` (a pair of `f64`), lists are `Vec`. The mathematics in plain words is in the [function guide](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/functions.md). A `scratch` buffer is checked for its length, as in the Rust library.

| Function | Inputs and result |
| --- | --- |
| `DoubleDouble.new(hi, lo)` | Two `f64`. Result: the `DoubleDouble` of their sum. |
| `DoubleDouble.from(v)` | An `f64`. Result: the same number as a `DoubleDouble`. |
| `hi(a)`, `lo(a)` | A `DoubleDouble`. Result: its leading or trailing `f64` part. |
| `is_finite(a)` | A `DoubleDouble`. Result: `true` when it is finite. |
| `add`, `sub`, `mul`, `div` | Two `DoubleDouble`. Result: the sum, difference, product or quotient. |
| `DoubleDouble.sqrt(a)` | A `DoubleDouble`. Result: the square root. Fails when it is negative. |
| `unit(k, n)` | Integers `k` and `n`. Result: the `ComplexDouble` cos and sin of 2 pi k / n. |
| `fft_scratch_len(n)` | A length. Result: the number of `ComplexDouble` items of `scratch` for `fft`. |
| `fft(x, direction, out, scratch)` | Complex samples of any length and a `Direction`. Result: the transform in `out`. The inverse has the factor 1 / n. |
| `rfft(x, out, scratch)` | Real samples. Result: the half spectrum, `n / 2 + 1` items. |
| `irfft(x, out, scratch)` | A half spectrum. Result: `out.len()` real samples. |
| `fft_u`, `rfft_u` | As `fft` and `rfft`, with a list of standard uncertainties. Result: the variances too. |
| `convolve_scratch_len(n, m)` | Two lengths. Result: the size of `scratch` for `convolve`. |
| `convolve(a, b, out, scratch)` | Two real lists. Result: the linear convolution, `a.len() + b.len() - 1` items. |
| `convolve_u(a, b, std_dev_a, std_dev_b, out, variance, scratch)` | As `convolve`, with the variance of each output. |
| `deconvolve_scratch_len(n)` | A length. Result: the size of `scratch` for `deconvolve`. |
| `deconvolve(y, h, out, scratch)` | A signal and a filter of the same length. Result: the restored signal in `out`. |
| `deconvolve_f32(y, h, out, scratch)` | As `deconvolve`. Result: the noise growth as an `f32` number. |
| `deconvolve_u(y, h, std_dev, out, variance, scratch)` | As `deconvolve`, with the variance of each output. |

## Not in this language

Not in this language: czt: the port step did not write it (the chirp table of the exponential is missing), czt_scratch_len: it belongs to czt, czt_u: it belongs to czt, czt_f32: it belongs to czt; the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate`: they need the shared number types as a Blood package.

`blood/COMPILER-BUGS.md` has no section now, so no fault of the compiler is worked around.

## Release notes

Version 0.1.0 is the first release of the Blood package. It is pre-alpha and is tested with Blood 0.0.25 only.

Source: [blood/xprec_fft](https://github.com/ricemath/ricemath-xprec-fft/tree/main/blood/xprec_fft)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
