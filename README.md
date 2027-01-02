# ricemath-xprec-fft

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Fourier transforms, convolutions and deconvolutions with about 32 decimal digits, twice as many as an `f64` gives. Use it when `f64` loses all the digits of your answer. It has uncertainties, it needs no allocation, and it gives the same bits on every platform.

**What you can do with it:**

- Do arithmetic and square roots with about 32 digits (`DoubleDouble`).
- Transform complex or real samples of any length into frequencies and back (`fft`, `rfft`, `irfft`).
- Convolve two lists without rounding noise (`convolve`).
- Compute the spectrum at chosen frequencies (`czt`).
- Undo a smearing that a known filter caused (`deconvolve`).
- Get the variance of each output from the variance of each input (`fft_u`, `rfft_u`, `convolve_u`, `czt_u`, `deconvolve_u`).

The [Fortran module](fortran/README.md) calls the C library and accepts optional sample uncertainties.

## Number types

Each number function has four input forms. `name` takes `f64`. `name_f32` takes `f32` and rounds once. `name_u` takes measured numbers. `name_ratio` takes integers or exact ratios. The ratio result is exact only when the function has an exact formula; other ratio forms round to `f64`. A 64-bit integer that `f64` cannot hold gives an error. See [the full number-form list](docs/number-forms.tsv).

For example, `czt(..., 0.5, ...)` uses `f64`; `czt_f32(..., 0.5_f32, ...)` uses `f32`; `czt_u(..., 0.5, ...)` accepts measured inputs; and `czt_ratio(..., (1_i64, 2_i64), ...)` accepts an exact ratio. With one input sample `1 + 0i` and one output, each gives `1 + 0i`.

## Install

```sh
cargo add ricemath-xprec-fft
```

For a system without the standard library, use this dependency line in `Cargo.toml`:

```toml
ricemath-xprec-fft = { version = "0.1.0", default-features = false }
```

The `std` feature is an empty marker; this crate uses `no_std` with or without it.

If the registry does not have this version, build it from the source: run `cargo build --release -p ricemath-xprec-fft` in this repository.

## Quick start

```rust
use std::io::Write;

use ricemath_xprec_fft::DoubleDouble;

fn main() {
    let x = DoubleDouble::from(1.0) + DoubleDouble::from(1e-20);
    let tiny = x - DoubleDouble::ONE;
    let _ = writeln!(std::io::stdout(), "{:e}", tiny.hi());
}
```

It prints:

```text
1e-20
```

An `f64` gives `0` here. The double-double keeps the tiny part.

## Functions

See [the function pages](docs/pages/functions.md) for each function, with plain-word guides and drawings.

See [numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md) for the calls that take a standard deviation.

See [the guides](docs/guide/index.md) for the common tasks, with examples in Rust and Python.

- type `DoubleDouble` with `+`, `-`, `*` and `/`
- `fft`, `rfft`, `irfft`, `fft_u`, `rfft_u`, `fft_scratch_len`: Fourier transforms of any length, with variances of the outputs
- `Direction`: the type that picks a forward or an inverse transform
- `ComplexVariance`: the type that holds the variances of a complex output
- `Error`: the type of each error that a function returns
- `convolve`, `convolve_u`, `convolve_scratch_len`, `czt`, `czt_u`, `czt_scratch_len`: convolution and chirp z-transform, with variances of the outputs
- `deconvolve`, `deconvolve_u`, `deconvolve_scratch_len`: circular deconvolution, with variances of the outputs
- `ComplexDouble`: the type of a complex number with two `DoubleDouble` parts
- `unit`: the function that gives the point `k / n` of a turn on the unit circle
- `ExactNumber`: the number form of an exact input (a type)
- `Fraction`: the number form of an exact ratio of two integers (a type)
- `czt_f32`: the function for the chirp z-transform of `f32` inputs
- `czt_ratio`: the function for the chirp z-transform with an exact ratio for the chirp
- `deconvolve_f32`: the function for the circular deconvolution of `f32` inputs

## Release notes

Version 0.1.0 is the first version. It has the type `DoubleDouble`, the Fourier transforms (`fft`, `rfft`, `irfft`), convolution, the chirp z-transform and deconvolution, each with variances of the outputs. It has ports for C, WebAssembly, Python, Go, R, Java, Fortran, COBOL, C#, Perl, Ada, MATLAB, Octave and Excel. See [CHANGELOG.d/_frame.md](CHANGELOG.d/_frame.md) for the full list.

The [bibliography](docs/bibliography/README.md) names the source of each function.

## Limits

No arbitrary precision (mpmath serves that need) and no quad-double. Number forms apply to scalar parameters or results: `czt_f32` takes `f32` frequencies, `deconvolve_f32` returns an `f32` condition number, and `czt_ratio` takes integers and exact ratios. Sample buffers stay double-double; counts and double-double functions have no separate `_f32` or `_ratio` form. The double-double constants of `ricemath-expmath` are not used: no library depends on another. Each library has its own private FFT: no library of this family depends on another.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

The C99 library is in `capi/`. See [the C API](docs/c-api.md) for build steps and a complete example.

The WebAssembly package for JavaScript and TypeScript is in `wasm/`. See [its page](wasm/js/README.md).

The Python package `pyrmathxprecfft` is in `python/`. See [its page](python/README.md).
- [Excel add-in](docs/excel.md)

- [Excel XLL](docs/excel-xll.md)


A pure Go port of every function is in `go/` (package `xprecfft`, standard library only); see [docs/go.md](docs/go.md).

A native Ada 2022 port of every function is in `ada/` (crate `ricemath_xprec_fft`); see [docs/ada.md](docs/ada.md).

- The MATLAB and Octave functions (`ricemath.xprecfft`, one MEX gateway over the C library) are in `matlab/`; see [docs/matlab.md](docs/matlab.md).
- The Perl module `Math::RiceMath::XprecFft` (FFI::Platypus over the C library) is in `perl/`; see [docs/perl.md](docs/perl.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
