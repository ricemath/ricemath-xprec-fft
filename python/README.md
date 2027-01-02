# pyrmathxprecfft

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits. The package calls the C library with `ctypes`.
It needs Python 3.10 or later. It has no Python runtime or build dependency.
The wheel contains the C library.

## Install

Install the release from PyPI:

```sh
pip install pyrmathxprecfft
```

The release on PyPI can have fewer functions than this page.

### Build from the source

From a fresh clone of this checkout, build and install a local wheel.
The first command copies the licence files from the root into `python/`, because git does not hold them there:

```sh
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
python3 -m pip wheel --no-deps --no-build-isolation --no-index ./python -w ./target/wheels
python3 -m pip install --no-deps --no-index --find-links ./target/wheels pyrmathxprecfft
```

The shared workflow puts its C library in `python/pyrmathxprecfft/_lib/`.
The backend uses that file without Cargo. The wheel holds only that platform's
library, under `pyrmathxprecfft/_lib/`. The loader checks this folder first.
It also accepts the old location beside the Python modules.

Without a staged library, a source build needs Cargo and the locked `libm`
source in its offline cache.
A wheel install needs no Rust tools. Wheels use the platform of the build.
The build uses only offline Cargo commands. It does not fetch packages.

## Values and units

A real input can be a float, int, `fractions.Fraction`, or `[hi, lo]`.
A complex input can be a complex number, a real scalar, or
`[re_hi, re_lo, im_hi, im_lo]`. Each real result is `[hi, lo]`.
Each complex result is `[re_hi, re_lo, im_hi, im_lo]`.
These are ordinary Python lists. They keep both parts without a loss of bits.
To get a float, add hi and lo. To keep all digits, use
`Fraction(hi) + Fraction(lo)`. No C buffer is part of the public interface.

```py
>>> import pyrmathxprecfft as fft
>>> fft.convolve([1.0, 2.0], [3.0, 4.0])
[[3.0, 0.0], [10.0, 0.0], [8.0, 0.0]]
```

Fourier outputs have sample units. The inverse divides by the sample count.
Convolution outputs have the product of the input units.
Deconvolution outputs have the units of `y` divided by the units of `h`.
Chirp frequencies use turns per sample. Phase uncertainty uses radians.

## Number types

For the scalar `start` and `step` inputs of `czt`, the name stays the same.
Two Python floats use the plain form. Their bits do not change.
An `int` or `fractions.Fraction` selects the rounded ratio form.
An integer which a float cannot hold exactly is an error. This includes
`2**53 + 1`. In the ratio form, components must fit signed 64-bit integers.
A float beside an int or Fraction uses the plain form after these checks.
Fractions with a non-unit denominator round once to a float.
`bool` is not a real scalar for these forms.

```py
>>> fft.czt([1+0j], 0.0, 0.25, 1)
[[1.0, 0.0, 0.0, 0.0]]
>>> fft.czt([1+0j], 0, 1, 1)
[[1.0, 0.0, 0.0, 0.0]]
>>> from fractions import Fraction
>>> fft.czt([1+0j], Fraction(0), Fraction(1, 4), 1)
[[1.0, 0.0, 0.0, 0.0]]
```

When both scalars are `numpy.float32`, `czt` uses the C f32 form.
The package does not import numpy. Import it first to use this form.
For example, after `import numpy as np`,
`fft.czt([1+0j], np.float32(0), np.float32(0.25), 1)` gives
`[[1.0, 0.0, 0.0, 0.0]]`. Values outside the finite f32 range are errors.
With `std_dev`, the checked scalars use the uncertainty entry point.
Its value bits equal those of the corresponding form without uncertainty.
The register has no exact-result form for this package. Rounded transform
results keep the existing lists of float parts; they are not exact Fractions.

`deconvolve:f32` is absent from Python dispatch. Its inputs are sample buffers.
Only the C spectral-ratio output changes to f32. Python has no scalar real
argument whose type can select that output form. The existing buffer binding
keeps its double-double samples and float spectral ratio.

The register gives no extra f32, ratio or integer form to `fft`, `rfft`,
`irfft`, or `convolve`: their sample buffers use complex or double-double
structures. `deconvolve` has no ratio or integer form for the same reason.
`unit` and the scratch-length helpers use integer counts only. Their
existing integer inputs stay exact. Sample-list elements do not select a new
form. No form is added when the register marks it with `-`.

## Errors

An `XprecFftError` is a `ValueError`. It has `kind`, `name`, and `reason`.
An `XprecFftOverflowError` is also an `OverflowError`.
The fields come from the C error detail. Checks made in Python use the same fields.

```py
>>> try:
...     fft.unit(1, 0)
... except fft.XprecFftError as error:
...     print(error.kind, error.name)
invalid_input n
```

## Uncertainty

Use the optional `std_dev` argument with `fft`, `rfft`, `czt`, `convolve`,
and `deconvolve`. Each value must be finite and nonnegative.
Samples have independent errors. Real and imaginary components also have
independent errors. A scalar applies to every sample. For complex samples,
a scalar applies to both components. A list of `[real, imaginary]` pairs gives
one pair per sample, or one pair for all samples. For real samples, use a scalar
or one value per sample. `rfft` also accepts pairs with a zero imaginary value.
For `convolve`, use `(std_dev_a, std_dev_b)`; each can be a scalar or a list.
The error names for those two lists are `std_dev_a` and `std_dev_b`.

With `std_dev`, complex transforms return `(values, variances)`.
Each variance is `[var_re, var_im, covariance]` in squared output units.
`convolve` returns `(values, standard_uncertainties)`.
`deconvolve` returns `(values, spectral_ratio, standard_uncertainties)`.
Real standard uncertainties have the units of the output.
Without `std_dev`, `deconvolve` returns `(values, spectral_ratio)`.
All other transforms return only their values.
The value parts keep the same bits with and without `std_dev`.
Zero input uncertainties give zero output uncertainties.

The variances of linear transforms are exact. Convolution and polar conversion
use first derivatives. Deconvolution treats the kernel `h` as exact.
`amplitude_phase_uncertainty` converts the three complex variance values to
standard uncertainties of amplitude and phase. It raises an error when the
value is zero within its uncertainty.

## Functions

| Function | Arguments | Result |
| --- | --- | --- |
| `new` | `hi, lo` | Real pair for hi + lo |
| `from_float` | `value` | Real pair from a float (Rust `From<f64>`) |
| `hi`, `lo` | `value` | One float part |
| `is_finite` | `value` | Boolean |
| `add`, `sub`, `mul`, `div` | `a, b` | Real arithmetic result |
| `neg`, `sqrt` | `value` | Real arithmetic result |
| `unit` | `k, n` | Cosine and sine of 2 pi k / n |
| `fft` | `x, direction=-1, std_dev=None` | Full complex transform; direction 1 is inverse |
| `rfft` | `x, std_dev=None` | First n//2+1 complex bins of real samples |
| `irfft` | `x, n` | n real samples from the first n//2+1 bins |
| `convolve` | `a, b, std_dev=None` | Linear convolution of length len(a)+len(b)-1 |
| `czt` | `x, start, step, count, std_dev=None` | Bins at start + k step |
| `deconvolve` | `y, h, std_dev=None` | Circular deconvolution and spectral ratio |
| `amplitude_phase_uncertainty` | `value, variance` | `[amplitude, phase]` standard uncertainties |
| `fft_scratch_len` | `n` | C workspace count in complex elements |
| `convolve_scratch_len` | `n, m` | C workspace count in complex elements |
| `czt_scratch_len` | `n, count` | C workspace count in complex elements |
| `deconvolve_scratch_len` | `n` | C workspace count in complex elements |

The scratch length functions include staging for the C boundary.
They need no user buffers. Rust `_u` functions map to the optional `std_dev`
argument. The crate has no `next_` function.
Every function has type hints and an executable docstring example.

## Licence

MIT OR Apache-2.0. Both licence files are in the package and wheel.

## Release notes

Version 0.1.0 adds the Python package `pyrmathxprecfft` over the C library. It has uncertainty inputs, offline wheels and fixture replay.

## Technical notes

### Check

Run `tools/gate.sh` from the checkout. It builds the C library offline,
replays fixture and uncertainty inputs against Rust bits, checks four threads,
and tests an extracted wheel. It checks Ruff and mypy when installed.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
