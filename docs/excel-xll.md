# ricemath-xprec-fft for Excel (XLL add-in)

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#vb)

This add-in lets you use the library in an Excel sheet. It computes Fourier transforms, convolutions, chirp transforms and deconvolutions with about 32 decimal digits, twice as many as an ordinary number in a cell. Each function takes cell ranges and gives back a range. For the plain-word guide of each operation, read [the function pages](pages/functions.md).

The add-in works with 64-bit Excel for Windows only. It is not signed and not published. You build it yourself.

**Which add-in to use.** The Office.js add-in works in Excel on the web, on Mac and on Windows. The XLL works in Excel for Windows only. It needs no web server and it is faster on large sheets. Both add-ins use the same names `XPRECFFT.<ID>`. Load only one of them.

## Install

These steps are for the owner of the computer.

1. Build the add-in (see Build below). The file is `target/xll/ricemath_xprecfft.xll`.
2. Copy the file to a trusted folder.
3. The add-in is never signed. If you got the file from a download, right-click it, choose Properties, tick Unblock, and choose OK.
4. In Excel, choose File > Options > Add-ins. In the Manage box choose Excel Add-ins, and choose Go. Choose Browse, select the file, and choose OK.
5. Windows SmartScreen or Excel can show a warning about an unsigned add-in. Read the warning. Continue only when you built the file yourself.

The build has no signing step and no certificate placeholder.

## Quick start

Put `1` in A1, `2` in B1 and `3` in C1. Put `4` in A2 and `5` in B2. Then enter this formula in a cell:

```text
=XPRECFFT.CONVOLVE(A1:C1, A2:B2, 4, 64)
```

The result is a column of 4 real values. An input that is not valid gives `#NUM!`, for example `=XPRECFFT.UNIT(1, 0)`.

## Functions

Each function gives a range of numbers. Arguments that end in `out`, `variance` and `scratch` are counts of items. Complex samples are given row by row as pairs of re and im values. Only the high part of each double-double result is given to the sheet. Each integer argument must be a whole number from 0 to 2^53.

| Excel name | Arguments | C function |
| --- | --- | --- |
| `XPRECFFT.UNIT` | k, n | `rm_xprecfft_unit` |
| `XPRECFFT.FFT_SCRATCH_LEN` | n | `rm_xprecfft_fft_scratch_len` |
| `XPRECFFT.FFT` | x, direction, out, scratch | `rm_xprecfft_fft` |
| `XPRECFFT.RFFT` | x, out, scratch | `rm_xprecfft_rfft` |
| `XPRECFFT.IRFFT` | x, out, scratch | `rm_xprecfft_irfft` |
| `XPRECFFT.FFT_U` | x, direction, std_dev, out, variance, scratch | `rm_xprecfft_fft_u` |
| `XPRECFFT.RFFT_U` | x, std_dev, out, variance, scratch | `rm_xprecfft_rfft_u` |
| `XPRECFFT.CONVOLVE_SCRATCH_LEN` | n, m | `rm_xprecfft_convolve_scratch_len` |
| `XPRECFFT.CZT_SCRATCH_LEN` | n, count | `rm_xprecfft_czt_scratch_len` |
| `XPRECFFT.CONVOLVE` | a, b, out, scratch | `rm_xprecfft_convolve` |
| `XPRECFFT.CONVOLVE_U` | a, b, std_dev_a, std_dev_b, out, variance, scratch | `rm_xprecfft_convolve_u` |
| `XPRECFFT.CZT` | x, start, step, out, scratch | `rm_xprecfft_czt` |
| `XPRECFFT.CZT_U` | x, start, step, std_dev, out, variance, scratch | `rm_xprecfft_czt_u` |
| `XPRECFFT.DECONVOLVE_SCRATCH_LEN` | n | `rm_xprecfft_deconvolve_scratch_len` |
| `XPRECFFT.DECONVOLVE` | y, h, out, scratch | `rm_xprecfft_deconvolve` |
| `XPRECFFT.DECONVOLVE_U` | y, h, std_dev, out, variance, scratch | `rm_xprecfft_deconvolve_u` |

The direction of a transform is `-1` (forward) or `1` (backward). In a chirp transform, `start` and `step` are in turns (1 turn is 2 pi radians).

### `XPRECFFT.UNIT`

**In plain words:** gives the cosine and the sine of 2 pi k / n.

**Call:** `=XPRECFFT.UNIT(k, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| k | number | none | index | whole number, 0 to n - 1 |
| n | number | none | count of points | whole number, at least 1 |

**Result:** one row of 4 values: cosine high, cosine low, sine high, sine low.

**Errors:** `#NUM!` when n is 0, when k is not below n, or when an argument is not a whole number.

**Example:** `=XPRECFFT.UNIT(1, 8)` (see the Example section for the printed output).

**Method:** the library computes the value in double-double arithmetic.

### `XPRECFFT.FFT_SCRATCH_LEN`

**In plain words:** tells how much scratch space a transform of n points needs.

**Call:** `=XPRECFFT.FFT_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| n | number | none | count of points | whole number, at least 1 |

**Result:** one number, a count of complex items.

**Errors:** `#NUM!` when n is not a valid count.

**Example:** `=XPRECFFT.FFT_SCRATCH_LEN(8)` (see the Example section).

**Method:** the library gives the size that its algorithm needs.

### `XPRECFFT.FFT`

**In plain words:** Fourier transform of complex samples.

**Call:** `=XPRECFFT.FFT(x, direction, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | range | none | samples, row by row as re, im pairs | at most 1024 complex items |
| direction | number | none | -1 or 1 | -1 or 1 |
| out | number | items | count of complex outputs | at most 1024 |
| scratch | number | items | count of complex scratch items | at least the value of `XPRECFFT.FFT_SCRATCH_LEN`, at most 8192 |

**Result:** a column of re, im values.

**Errors:** `#NUM!` for a bad count or direction. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.FFT(A1:D1, -1, 2, 64)` for 2 complex samples in A1:D1.

**Method:** a Stockham transform, or Bluestein's method for other lengths.

### `XPRECFFT.RFFT`

**In plain words:** Fourier transform of real samples.

**Call:** `=XPRECFFT.RFFT(x, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | range | none | real samples, row by row | at most 1024 values |
| out | number | items | count of complex outputs | at most 1024 |
| scratch | number | items | count of complex scratch items | at most 8192 |

**Result:** a column of re, im values.

**Errors:** `#NUM!` for a bad count. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.RFFT(A1:D1, 3, 64)` for 4 real samples.

**Method:** the library keeps only the half of the spectrum that carries information.

### `XPRECFFT.IRFFT`

**In plain words:** the inverse of `XPRECFFT.RFFT`: gives real samples.

**Call:** `=XPRECFFT.IRFFT(x, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | range | none | spectrum, row by row as re, im pairs | at most 1024 complex items |
| out | number | items | count of real outputs | at most 1024 |
| scratch | number | items | count of complex scratch items | at most 8192 |

**Result:** a column of out real values.

**Errors:** `#NUM!` for a bad count. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.IRFFT(A1:F1, 4, 64)` for a spectrum of 3 complex items.

**Method:** the library uses the symmetry of the spectrum of real samples.

### `XPRECFFT.FFT_U`

**In plain words:** Fourier transform of complex samples, with the variance of each output.

**Call:** `=XPRECFFT.FFT_U(x, direction, std_dev, out, variance, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | range | none | samples as re, im pairs | at most 1024 complex items |
| direction | number | none | -1 or 1 | -1 or 1 |
| std_dev | range | same as x | standard deviations as re, im pairs | same size as x |
| out | number | items | count of complex outputs | at most 1024 |
| variance | number | items | count of variance items | at most 1024 |
| scratch | number | items | count of scratch items | at most 8192 |

**Result:** a column: out re, im values, then the variance re, im, cov values.

**Errors:** `#NUM!` for a bad count. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.FFT_U(A1:D1, -1, A2:D2, 2, 2, 64)`.

**Method:** the library carries the uncertainty of each input through the transform.

### `XPRECFFT.RFFT_U`

**In plain words:** Fourier transform of real samples, with the variance of each output.

**Call:** `=XPRECFFT.RFFT_U(x, std_dev, out, variance, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | range | none | real samples | at most 1024 values |
| std_dev | range | same as x | standard deviations | same size as x |
| out | number | items | count of complex outputs | at most 1024 |
| variance | number | items | count of variance items | at most 1024 |
| scratch | number | items | count of scratch items | at most 8192 |

**Result:** a column: out re, im values, then the variance re, im, cov values.

**Errors:** `#NUM!` for a bad count. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.RFFT_U(A1:D1, A2:D2, 3, 3, 64)`.

**Method:** as `XPRECFFT.RFFT`, with the variance carried through.

### `XPRECFFT.CONVOLVE_SCRATCH_LEN`

**In plain words:** tells how much scratch space the product of n and m samples needs.

**Call:** `=XPRECFFT.CONVOLVE_SCRATCH_LEN(n, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| n | number | none | length of the first list | whole number, at least 1 |
| m | number | none | length of the second list | whole number, at least 1 |

**Result:** one number, a count of complex items.

**Errors:** `#NUM!` when n or m is not a valid count.

**Example:** `=XPRECFFT.CONVOLVE_SCRATCH_LEN(3, 2)`.

**Method:** the library gives the size that its algorithm needs.

### `XPRECFFT.CZT_SCRATCH_LEN`

**In plain words:** tells how much scratch space a chirp transform needs.

**Call:** `=XPRECFFT.CZT_SCRATCH_LEN(n, count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| n | number | none | count of samples | whole number, at least 1 |
| count | number | none | count of output points | whole number, at least 1 |

**Result:** one number, a count of complex items.

**Errors:** `#NUM!` when n or count is not a valid count.

**Example:** `=XPRECFFT.CZT_SCRATCH_LEN(4, 4)`.

**Method:** the library gives the size that its algorithm needs.

### `XPRECFFT.CONVOLVE`

**In plain words:** convolution of two real lists.

**Call:** `=XPRECFFT.CONVOLVE(a, b, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| a | range | none | first list, row by row | at most 1024 values |
| b | range | none | second list, row by row | at most 1024 values |
| out | number | items | count of outputs | at most 1024 |
| scratch | number | items | count of complex scratch items | at most 8192 |

**Result:** a column of out real values.

**Errors:** `#NUM!` for a bad count. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.CONVOLVE(A1:C1, A2:B2, 4, 64)` (see the Example section).

**Method:** a product in the frequency domain, with no rounding noise at the `f64` level.

### `XPRECFFT.CONVOLVE_U`

**In plain words:** convolution of two real lists, with the variance of each output.

**Call:** `=XPRECFFT.CONVOLVE_U(a, b, std_dev_a, std_dev_b, out, variance, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| a | range | none | first list | at most 1024 values |
| b | range | none | second list | at most 1024 values |
| std_dev_a | range | same as a | standard deviations of a | same size as a |
| std_dev_b | range | same as b | standard deviations of b | same size as b |
| out | number | items | count of outputs | at most 1024 |
| variance | number | items | count of variance items | at most 1024 |
| scratch | number | items | count of scratch items | at most 8192 |

**Result:** a column: out real values, then variance values.

**Errors:** `#NUM!` for a bad count. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.CONVOLVE_U(A1:C1, A2:B2, A3:C3, A4:B4, 4, 4, 64)`.

**Method:** as `XPRECFFT.CONVOLVE`, with the variance carried through.

### `XPRECFFT.CZT`

**In plain words:** the spectrum of complex samples at chosen frequencies.

**Call:** `=XPRECFFT.CZT(x, start, step, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | range | none | samples as re, im pairs | at most 1024 complex items |
| start | number | turns | first frequency | finite number |
| step | number | turns | distance between frequencies | finite number |
| out | number | items | count of complex outputs | at most 1024 |
| scratch | number | items | count of complex scratch items | at most 8192 |

**Result:** a column of re, im values.

**Errors:** `#NUM!` for a bad count or a number that is not finite. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.CZT(A1:D1, 0, 0.25, 4, 64)`.

**Method:** the chirp z-transform, done with a convolution.

### `XPRECFFT.CZT_U`

**In plain words:** the chirp transform, with the variance of each output.

**Call:** `=XPRECFFT.CZT_U(x, start, step, std_dev, out, variance, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | range | none | samples as re, im pairs | at most 1024 complex items |
| start | number | turns | first frequency | finite number |
| step | number | turns | distance between frequencies | finite number |
| std_dev | range | same as x | standard deviations as re, im pairs | same size as x |
| out | number | items | count of complex outputs | at most 1024 |
| variance | number | items | count of variance items | at most 1024 |
| scratch | number | items | count of scratch items | at most 8192 |

**Result:** a column: out re, im values, then the variance re, im, cov values.

**Errors:** `#NUM!` for a bad count or a number that is not finite. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.CZT_U(A1:D1, 0, 0.25, A2:D2, 4, 4, 64)`.

**Method:** as `XPRECFFT.CZT`, with the variance carried through.

### `XPRECFFT.DECONVOLVE_SCRATCH_LEN`

**In plain words:** tells how much scratch space the quotient of n samples needs.

**Call:** `=XPRECFFT.DECONVOLVE_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| n | number | none | count of samples | whole number, at least 1 |

**Result:** one number, a count of complex items.

**Errors:** `#NUM!` when n is not a valid count.

**Example:** `=XPRECFFT.DECONVOLVE_SCRATCH_LEN(4)`.

**Method:** the library gives the size that its algorithm needs.

### `XPRECFFT.DECONVOLVE`

**In plain words:** undoes a convolution (circular deconvolution) of two real lists.

**Call:** `=XPRECFFT.DECONVOLVE(y, h, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| y | range | none | smeared list | at most 1024 values |
| h | range | none | filter | same size as y |
| out | number | items | count of outputs | at most 1024 |
| scratch | number | items | count of complex scratch items | at most 8192 |

**Result:** a column: out real values, then the scale factor.

**Errors:** `#NUM!` for a bad count, or when the filter cannot be undone. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.DECONVOLVE(A1:D1, A2:D2, 4, 64)` with y = 4, 4, 1, 1 and h = 3, 1, 0, 1.

**Method:** a division in the frequency domain.

### `XPRECFFT.DECONVOLVE_U`

**In plain words:** circular deconvolution, with the variance of each output.

**Call:** `=XPRECFFT.DECONVOLVE_U(y, h, std_dev, out, variance, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| y | range | none | smeared list | at most 1024 values |
| h | range | none | filter | same size as y |
| std_dev | range | same as y | standard deviations of y | same size as y |
| out | number | items | count of outputs | at most 1024 |
| variance | number | items | count of variance items | at most 1024 |
| scratch | number | items | count of scratch items | at most 8192 |

**Result:** a column: out real values, variance values, then the scale factor.

**Errors:** `#NUM!` for a bad count, or when the filter cannot be undone. `#VALUE!` when a cell is not a number.

**Example:** `=XPRECFFT.DECONVOLVE_U(A1:D1, A2:D2, A3:D3, 4, 4, 64)`.

**Method:** as `XPRECFFT.DECONVOLVE`, with the variance carried through.

## Errors

- `#NUM!`: an argument is out of range. A count is too large, a whole number is above 2^53, or the library gives an error status.
- `#VALUE!`: a cell of a range is not a number.

## Number types

An argument that is a count is a number in a cell. The add-in rejects a number that is not a whole number. A range is read row by row. The sheet receives the high part of each double-double value as an ordinary number.

## Accuracy

The library computes with about 32 decimal digits. The sheet shows the high part of each result, that is about 16 digits. The tests compare the results of each function with the C library, bit for bit.

## Release notes

Version 0.1.0.

## Help

Open an issue in the repository, or read the guide for the C library in [the C API](c-api.md).

## Technical notes

**The declarations.** The add-in needs the Excel C API types (`XLOPER12` and the call numbers). The file `excel-xll/src/xll_abi.h` has own text for them, written from the public reference. The licence of the declarations is that of this repository. No file of the Microsoft SDK is in the tree, and the build does not fetch one. The size checks in the build pin the layout of each type.

**Build.** The gate builds the C library for `x86_64-pc-windows-gnu` and then the add-in with mingw-w64:

```text
cargo build --offline --locked --release --target x86_64-pc-windows-gnu -p ricemath-xprec-fft-capi
tools/gate.sh
```

The output is `target/xll/ricemath_xprecfft.xll`.

**Lint and tests.** The C files compile with `gcc` and the flags `-std=c11 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Werror` and more (see `tools/gate.sh`). `clang-tidy` and `cppcheck` check the sources. The test program `excel-xll/tests/harness.c` is a fake Excel host. It runs under wine in the prefix `target/xll/wine`, with the DLL overrides `mscoree,mshtml=` and the wine debug output off. It calls each function and compares the bits with the C library. It replays the fixture rows and it checks this document. A lint exception is a `NOLINT(<check>)` comment with a reason. Its count is in `tools/lint/baseline.txt`.

## Example

The harness prints three results of three modules and one error case, with 12 significant digits. The gate compares the lines with the block below. When you change a line, the harness fails and prints the line that differs.

<!-- expected output of the XLL harness example -->

```text
XPRECFFT.UNIT(1, 8) = 0.707106781187 -4.83364665673e-17 0.707106781187 -4.83364665673e-17
XPRECFFT.FFT_SCRATCH_LEN(8) = 48
XPRECFFT.CONVOLVE({1, 2, 3}, {4, 5}, 4, 64) = 4 13 22 15
XPRECFFT.UNIT(1, 0) = #NUM!
```



See [language coverage](language-coverage.md) for the functions that this language has under another name or has not.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
