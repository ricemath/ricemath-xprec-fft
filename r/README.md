# rmathxprecfft

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#vb)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits. The package calls the C library.

## Install

Build from the repository root. You need R, a C compiler and Cargo.
The locked Rust dependencies must be in the local Cargo cache.
No package is published.

```sh
R CMD INSTALL r
```

For a source archive, set `RM_XPRECFFT_ROOT` to the full path of this
repository before installation. The build uses its C header and static C
library. If the library is absent, it builds it with offline Cargo.
The installed R package contains the native code. It needs no Rust toolchain.

## Example

```r
library(rmathxprecfft)
convolve(c(1, 2), c(3, 4))
#      [,1] [,2]
# [1,]    3    0
# [2,]   10    0
# [3,]    8    0
```

## Arrays and units

Use numeric vectors for real samples. Use complex vectors for complex samples.
For all digits, use a matrix with one sample per row.
A real matrix has columns `hi, lo`.
A complex matrix has columns `re_hi, re_lo, im_hi, im_lo`.
Transform results use the same matrix forms.
Scalar arithmetic takes one number or a `c(hi, lo)` pair and returns a pair.
`unit` returns `c(re_hi, re_lo, im_hi, im_lo)`.
Add the two parts to read a result at ordinary R precision.
Keep both parts to preserve all digits.

Fourier and chirp results have sample units. The inverse divides by n.
Convolution results have the product of the input units.
Deconvolution results have y units divided by h units.
Chirp frequencies use turns per sample. Phase uncertainty uses radians.
Counts must be nonnegative integers below the R buffer limit (2^31-1)/16.

## Errors

Rejected C inputs raise an R error. The message gives the status, argument
name and reason. R shape checks also raise an error.
Use `tryCatch` to read the error and keep running.

```r
tryCatch(unit(1, 0), error = function(e) cat(conditionMessage(e), "\n"))
# status 1: n: must not be 0
```

Arithmetic overflow can return nonfinite parts. Use `is_finite` to check them.
The package exports names that R also uses, such as `fft`, `sub` and `new`.
Use `rmathxprecfft::fft` when you need to select this package explicitly.

## Uncertainty

Use optional `std_dev` with `fft`, `rfft`, `czt`, `convolve` and `deconvolve`.
Each uncertainty is finite and not negative, in the unit of its sample.
A scalar applies to all samples. A real vector gives one value per sample.
For complex samples, a vector applies each value to both components.
A two-column matrix gives separate real and imaginary values per sample.
One row applies to all samples. For `rfft`, the imaginary uncertainty is zero.
For `convolve`, use `list(std_dev_a, std_dev_b)`.
Each member is one value or a vector with one value per sample.

The five C functions with `_u` map to these optional arguments.
Sample errors and component errors are independent.
With `std_dev`, complex transforms return a list with `value` and `variance`.
The variance matrix has columns `var_re, var_im, covariance`, in squared units.
Convolution returns a list with `value` and `std_dev`.
Deconvolution returns `value` and `factor`, plus `std_dev` when requested.
The factor is the largest over the smallest spectral magnitude of h.
Real `std_dev` results have output units.
Zero input uncertainties give zero output uncertainties.
The value parts have the same bits with and without uncertainty.

Linear variance propagation is exact. Convolution and polar conversion use
first derivatives. Deconvolution treats the kernel as exact.

## Functions

### `new(hi, lo)`

Builds a `DoubleDouble` from two `f64` numbers `hi` and `lo`. Use it when you have the two parts of a number from another source. (This is the method `DoubleDouble::new`.)

A pair in the input unit.

### `from_float(value)`

A real number becomes a hi, lo pair in the input unit.

### `hi(value)`

Gives the large part of a `DoubleDouble`: the `f64` nearest to the number. Use it to print a number or to compare it with an `f64` result.

One real number in the input unit.

### `lo(value)`

Gives the small part of a `DoubleDouble`. Use it when you need the digits that an `f64` cannot hold.

One real number in the input unit.

### `is_finite(value)`

Tells whether a `DoubleDouble` is an ordinary number. Use it to find an overflow in a result.

One logical value, with no unit.

### `add(a, b), sub(a, b), mul(a, b), div(a, b), neg(value)`

Real arithmetic on pairs. Add and subtract use the input unit. Multiply uses product units. Divide uses quotient units. Negation keeps the input unit.

### `sqrt_dd(value)`

The square root of a `DoubleDouble`, with about 32 digits. (This is the method `DoubleDouble::sqrt`.)

A pair in the square root of the input unit.

### `unit(k, n)`

Gives the point on the unit circle at the angle `2 pi k / n`: its cosine and its sine. Use it to get exact-looking roots of unity with 32 digits.

Four parts for cosine and sine, with no unit.

### `fft(x, direction = -1, std_dev = NULL)`

Turns a list of complex samples into the list of its frequencies, or back. Use it when you need the spectrum of a signal with 32 digits.

An n-row complex matrix. Direction 1 is inverse. Results have sample units.

### `rfft(x, std_dev = NULL)`

The Fourier transform of real samples. It returns only the first half of the spectrum, because the second half repeats it. Use it when your samples are real numbers.

A complex matrix with floor(n/2)+1 rows in sample units.

### `irfft(x, n)`

Goes back from the half spectrum of `rfft` to the real samples.

An n-row real matrix in sample units.

### `convolve(a, b, std_dev = NULL)`

Mixes two lists so that each output is a sum of products. Use it to apply a filter to a signal, to multiply two long numbers or polynomials, or to smear a histogram.

A real matrix with length(a)+length(b)-1 rows, in product units.

### `czt(x, start, step, count, std_dev = NULL)`

Computes the spectrum of a list at frequencies that you choose: any start and any spacing. Use it to zoom in on a narrow band, or to find a spectral peak with a fine grid.

A complex matrix with count rows in sample units. start and step use turns per sample.

### `deconvolve(y, h, std_dev = NULL)`

Undoes a smearing that a known filter caused. You give the smeared list `y` and the filter `h`, and you get the original list back. It also tells you how much the noise in your data will grow.

A list with a real value matrix in y/h units and a dimensionless factor.

### `amplitude_phase_uncertainty(value, variance)`

Takes four complex value parts and three variance parts. Returns named amplitude and phase standard uncertainties. Amplitude has value units. Phase uses radians. It fails when the amplitude is zero within its uncertainty.

### `fft_scratch_len(n)`

Tells how long the `scratch` buffer must be for a transform of `n` samples. Call it before `fft`, `rfft`, `irfft`, `fft_u` or `rfft_u`.

A workspace count in complex elements, with no unit.

### `convolve_scratch_len(n, m)`

Tells how long the `scratch` buffer must be for `convolve` or `convolve_u`.

A workspace count in complex elements, with no unit.

### `czt_scratch_len(n, count)`

Tells how long the `scratch` buffer must be for `czt` or `czt_u`.

A workspace count in complex elements, with no unit.

### `deconvolve_scratch_len(n)`

Tells how long the `scratch` buffer must be for `deconvolve` or `deconvolve_u`.

A workspace count in complex elements, with no unit.

## Release notes

Version 0.1.0 adds the R interface for all C header functions.
It includes optional sample uncertainties and fixture replay tests.

## Source

[Source folder](https://github.com/ricemath/ricemath-xprec-fft/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
