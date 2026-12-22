# ricemath-xprec-fft

Fourier transform, convolution, chirp z-transform and deconvolution with about 32 decimal digits, in pairs of f64 numbers, for work where f64 loses all digits. With uncertainties. no_std, no allocation, bit-identical on every platform through libm.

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
