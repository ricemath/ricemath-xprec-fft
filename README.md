# ricemath-xprec-fft

Fourier transforms, convolutions and deconvolutions with about 32 decimal digits, twice as many as an `f64` gives. Use it when `f64` loses all the digits of your answer. It has uncertainties, it needs no allocation, and it gives the same bits on every platform.

**What you can do with it:**

- Do arithmetic and square roots with about 32 digits (`DoubleDouble`).
- Transform complex or real samples of any length into frequencies and back (`fft`, `rfft`, `irfft`).
- Convolve two lists without rounding noise (`convolve`).
- Compute the spectrum at chosen frequencies (`czt`).
- Undo a smearing that a known filter caused (`deconvolve`).
- Get the variance of each output from the variance of each input (`fft_u`, `rfft_u`, `convolve_u`, `czt_u`, `deconvolve_u`).

The [Fortran module](fortran/README.md) calls the C library and accepts optional sample uncertainties.

See [the function pages](docs/pages/functions.md) for plain-word guides, drawings and details of each function.

<!-- bibliography:start -->
Sources: 15 of 21 public functions are complete, 6 are in the gap list; 17 works are registered, 0 read. See [the bibliography](docs/pages/bibliography.md).
<!-- bibliography:end -->

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_xprec_fft::DoubleDouble;
let x = DoubleDouble::from(1.0) + DoubleDouble::from(1e-20);
assert_eq!((x - DoubleDouble::ONE).hi(), 1e-20);
```

## Functions

- type `DoubleDouble` with `+`, `-`, `*` and `/`
- `fft`, `rfft`, `irfft`, `fft_u`, `rfft_u`, `fft_scratch_len`, `Direction`: Fourier transforms of any length, with variances of the outputs
- `convolve`, `convolve_u`, `convolve_scratch_len`, `czt`, `czt_u`, `czt_scratch_len`: convolution and chirp z-transform, with variances of the outputs
- `deconvolve`, `deconvolve_u`, `deconvolve_scratch_len`: circular deconvolution, with variances of the outputs

## Limits

No arbitrary precision (mpmath serves that need) and no quad-double. No f32 form. The double-double constants of `ricemath-expmath` are not used: no library depends on another. Each library has its own private FFT: no library of this family depends on another.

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
- The Perl module `Math::RiceMath::XprecFft` (FFI::Platypus over the C library, not on CPAN) is in `perl/`; see [docs/perl.md](docs/perl.md).
