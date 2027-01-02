# C API

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Install the Rust crate with `cargo add ricemath-xprec-fft --version 0.1.0`.

If the registry does not have this version, build it from the source with the command below. The C crate depends only on the Rust root crate.

Build offline with `cargo build --offline --release -p ricemath-xprec-fft-capi`. The workspace makes a static library, a shared library, and an rlib.

Include `capi/include/ricemath_xprec_fft.h`.
For a static link on a Unix host, use:

```sh
cc -std=c99 -I capi/include capi/examples/basic.c \
  target/release/libricemath_xprec_fft_capi.a -ldl -lpthread -lm -o target/capi-example
target/capi-example
```

For a shared link, use `-L target/release -lricemath_xprec_fft_capi`.
Set the loader search path to the library directory when needed.
The header works in C99 and C++11. Regenerate it with
`python3 -I tools/gen_capi.py`.

## Storage and status

Every function has prefix `rm_xprecfft_`. Every return value is `int32_t`.
The final argument is an optional pointer to `rm_xprecfft_detail`.
Zero means success. Other values are:

| Value | Kind | Meaning |
| --- | --- | --- |
| 1 | invalid input | A value breaks a rule, a pointer is misaligned, or buffers overlap. |
| 2 | length | A buffer has the wrong length. |
| 3 | overflow | A size or numeric result does not fit. |
| 4 | null pointer | A required pointer is null. |
| 5 | internal | An internal error or a caught Rust panic occurred. |

On error, detail contains the status, argument name, and reason.
Its strings are UTF-8, zero terminated, and stored in the struct.
They need no free operation. Success leaves detail unchanged.
No thread-local state is used. Calls with separate writable buffers can run in parallel.
The boundary does not allocate. It catches an unexpected unwinding panic.
The root crate has no panic path. A process configured to abort on panic cannot unwind.

A slice has a pointer and a length in elements, not bytes.
A null slice pointer is valid only for length zero. A scalar result pointer is required.
Each pointer must be aligned and refer to initialized storage of the stated length.
All writable buffers must be disjoint from all other buffers.
Read-only inputs can overlap. Detail must be disjoint from every buffer.
The caller must keep buffers alive and must prevent concurrent writes to inputs.
The library checks nulls, alignment, address overflow, and buffer overlap.
It cannot check whether an address refers to live storage.

Results stay unchanged on error, including late numeric errors.
Scratch is workspace and can change on error. All scratch items must be initialized.
The C scratch length helpers include two extra complex items per output item.
These items stage values and variances before the result is committed.
Use the C helpers for C calls, rather than the Rust helpers.
Both ordinary and uncertainty calls use the same scratch size.

`rm_xprecfft_double` is the sum of `hi` and `lo`.
Use `new` to normalize a pair. `from` sets `lo` to zero.
`rm_xprecfft_complex` has real and imaginary double-double parts.
`rm_xprecfft_variance` contains `re`, `im`, and `cov`, all in squared sample units.
The build checks sizes, alignments, and field offsets before zero-copy slice use.
No export takes a 128-bit integer or a generic parameter.
Rust `usize` maps to C `size_t`; `u64` maps to `uint64_t`.

## Number types

The suffix `_f32` uses `float` for each real scalar input or result.
The calculation uses double precision. A scalar result rounds once to `float`.
A result above the finite range of `float` returns an error.
Sample and scratch buffers keep their existing double-double structures.
This avoids conversion buffers and allocation in the library.

The suffix `_ratio` takes `rm_ratio { int64_t num; int64_t den; }`
for each real scalar input. A zero denominator returns invalid input.
CZT is a rounded ratio form: each nonintegral ratio rounds once to `double`.
Its sample results keep the complex double-double layout.
There is no exact scalar ratio result in the present register.
An integral ratio that `double` cannot represent returns invalid input.

The suffix `_i64` takes `int64_t` for each real scalar input.
It has the same outputs as `_ratio`. C can convert an `int64_t` to `double`
without a message, including above 2^53. This form checks the conversion.
For example, 9007199254740993 returns invalid input instead of rounding.
An `int32_t` fits in `_i64` with no loss.

These calls use initialized, disjoint buffers. Each returns status 0.
For CZT, `x` contains one complex sample with real value 1 and imaginary value 0.
`out` has one complex item. `work` has 68 complex items.
For deconvolution, `y` is [3, 4], `h` is [1, 0], and `result` has two real items.
`factor` is a `float`. The low parts of all input samples are zero.

```c
#include "ricemath_xprec_fft.h"
#include <assert.h>
#include <stdio.h>

int main(void)
{
    const rm_xprecfft_complex x[] = {{{1.0, 0.0}, {0.0, 0.0}}};
    const rm_xprecfft_double y[] = {{3.0, 0.0}, {4.0, 0.0}};
    const rm_xprecfft_double h[] = {{1.0, 0.0}, {0.0, 0.0}};
    rm_xprecfft_complex out[1] = {0};
    rm_xprecfft_complex work[68] = {0};
    rm_xprecfft_double result[2] = {0};
    float factor = 0.0f;
    assert(rm_xprecfft_czt_f32(x, 1, 0.125f, 0.25f, out, 1, work, 68, NULL) == 0);
    printf("%g + %gi\n", out[0].re.hi, out[0].im.hi);
    assert(rm_xprecfft_czt_ratio(x, 1, (rm_ratio){1, 8}, (rm_ratio){1, 4}, out, 1, work, 68, NULL) == 0);
    printf("%g + %gi\n", out[0].re.hi, out[0].im.hi);
    assert(rm_xprecfft_czt_i64(x, 1, INT64_C(0), INT64_C(1), out, 1, work, 68, NULL) == 0);
    printf("%g + %gi\n", out[0].re.hi, out[0].im.hi);
    assert(rm_xprecfft_deconvolve_f32(y, 2, h, 2, result, 2, work, 68, &factor, NULL) == 0);
    printf("[%g, %g], factor = %g\n", result[0].hi, result[1].hi, (double)factor);
    return 0;
}
```

Output:

```text
1 + 0i
1 + 0i
1 + 0i
[3, 4], factor = 1
```

The shared register is `docs/number-forms.tsv`. A `-` means no such form.
`fft`, `rfft`, `irfft`, and `convolve` have no f32, integer or ratio form:
their input buffers use complex or real double-double structures.
`deconvolve` has no integer or ratio form for the same reason.
`unit` and the scratch length helpers take integer counts, so they need no new forms.
Double-double constructors, arithmetic, accessors and uncertainty calls retain
only their existing signatures. They are not scalar forms in this register.

## Functions

All scalar results use a required `out` pointer.
All slice outputs have a pointer and an exact element count.
Lengths in this table exclude the `rm_xprecfft_` prefix.

| Function | Inputs | Result and rule |
| --- | --- | --- |
| `new` | `hi`, `lo`, doubles in the same unit | Normalized double-double sum. |
| `from` | `value`, double | Double-double value with a zero low part. |
| `hi`, `lo` | `value` | The selected double part. |
| `is_finite` | `value` | Integer 1 if both parts are finite; else 0. |
| `add`, `sub` | `a`, `b`, same units | Sum or difference. |
| `mul`, `div` | `a`, `b` | Product or quotient. Units multiply or divide. |
| `neg` | `value` | Negative value, same unit. |
| `sqrt` | `value`, finite and nonnegative | Square root, in the square root of the input unit. |
| `unit` | `k`, `n`, integers, `n > 0` | Cosine and sine of `2 pi k / n`, no unit. |
| `fft_scratch_len` | `n > 0` | Scratch count for complex, real, and inverse real FFTs. |
| `convolve_scratch_len` | `n > 0`, `m > 0` | Scratch count for linear convolution. |
| `czt_scratch_len` | `n > 0`, `count > 0` | Scratch count for the chirp transform. |
| `deconvolve_scratch_len` | `n > 0` | Scratch count for circular deconvolution. |
| `fft` | Complex `x`, `direction` -1 or +1 | Complex `out`, same length as `x`. |
| `rfft` | Real `x` | Complex `out`, length `x_len / 2 + 1`. |
| `irfft` | Complex half spectrum `x` | Real `out`; `x_len = out_len / 2 + 1`. |
| `convolve` | Real `a`, `b` | Real `out`, length `a_len + b_len - 1`. |
| `czt` | Complex `x`, `start`, `step` in cycles per sample | Complex `out`, with the requested output count. |
| `czt_f32` | As `czt`, with `float` start and step | Same double-double buffers and output count as `czt`. |
| `czt_ratio` | As `czt`, with `rm_ratio` start and step | Nonintegral ratios round once to `double`; zero denominators and integers that do not fit are invalid. |
| `czt_i64` | As `czt`, with `int64_t` start and step | Integers must fit in `double` without loss; sample buffers keep their double-double layout. |
| `deconvolve` | Real `y`, exact real kernel `h`, same length | Real `out`, same length; `factor` gives the largest over the smallest spectral magnitude of `h`. |
| `deconvolve_f32` | As `deconvolve`, with a required `float *` factor | Same double-double sample buffers; factor rounds once to `float`. Overflow leaves results unchanged. |
| `fft_u`, `rfft_u`, `czt_u` | As the value function, plus `std_dev` | Same value bits; complex variances and covariance in `variance`. |
| `convolve_u` | As `convolve`, plus `std_dev_a`, `std_dev_b` | Same value bits; real output variances in `variance`. |
| `deconvolve_u` | As `deconvolve`, plus `std_dev` for `y` | Same value and factor bits; real output variances in `variance`. |
| `amplitude_phase_uncertainty` | Complex `value`, covariance matrix `variance` | Standard uncertainties of amplitude and phase in a `rm_xprecfft_polar_uncertainty` result. Phase is in radians. |

Arithmetic `new`, `from`, `add`, `sub`, `mul`, `div`, and `neg` follow Rust arithmetic.
They can return nonfinite parts with success. `hi`, `lo`, and `is_finite` accept these parts.
`sqrt` rejects a negative or nonfinite value. `unit` rejects a zero denominator.
Scratch helpers reject empty lengths and size overflow.
Transforms reject empty or nonfinite samples, wrong output lengths, and short scratch.
`czt` also rejects nonfinite or out-of-range start and step.
`deconvolve` rejects a zero or nonfinite spectral divisor and reports numeric overflow.
Errors retain the Rust argument name and reason where available.
Length errors use the reason `wrong length`.

For FFTs, direction -1 uses a negative exponent and no scale factor.
Direction +1 uses a positive exponent and the factor `1 / n`.
`irfft` includes `1 / n`. It ignores the imaginary DC component and the
imaginary Nyquist component at even lengths. The forward transform preserves sample units.
Convolution multiplies the input units. Deconvolution divides the units of `y` by those of `h`.
The chirp transform uses `exp(-2 pi i j (start + k step))`.

## Uncertainty

Each standard uncertainty is finite and nonnegative.
A list has one item per sample, or one item for all samples.
For complex samples, each `rm_xprecfft_std_dev` item has real and imaginary components.
For `rfft_u`, only its real component counts.
The errors of all input components and samples are independent.
For `deconvolve_u`, the kernel has no uncertainty.
Wrong lists name `std_dev`, `std_dev_a`, or `std_dev_b` as in Rust.
All variance outputs have exactly the value output length.
Zero standard uncertainties give zero variances.

The linear FFT, chirp transform, and fixed-kernel deconvolution propagate variances exactly.
They use transforms of squared kernels where available.
Convolution uses the exact independent product variance, including the product of input variances.
Real `_u` outputs are variances, as in Rust. Take their square root for standard uncertainties.

The amplitude and phase helper uses the first derivative.
With real part `r`, imaginary part `i`, and `q = r*r + i*i`, it gives:

- amplitude variance: `(r*r*re + i*i*im + 2*r*i*cov) / q`;
- phase variance: `(i*i*re + r*r*im - 2*r*i*cov) / (q*q)`.

The helper rejects a nonfinite or non-positive-semidefinite covariance matrix.
It rejects a value with `q <= re + im`, which is zero within its uncertainty.
It reports an error instead of a phase uncertainty at that point.
The helper test compares this approximation with a fixed-seed Monte Carlo sample.

## Complete example

Build and run this program. Its output is shown below.

```c
#include "ricemath_xprec_fft.h"
#include <stdio.h>

int main(void)
{
    const rm_xprecfft_complex x[] = {{{1.0, 0.0}, {0.0, 0.0}}};
    rm_xprecfft_complex out[1] = {0};
    rm_xprecfft_complex scratch[32] = {0};
    rm_xprecfft_detail error = {0};
    if (rm_xprecfft_fft(x, 1, -1, out, 1, scratch, 32, &error) != 0) {
        return 1;
    }
    (void)printf("fft: %.0f %.0f\n", out[0].re.hi, out[0].im.hi);
    return 0;
}
```

Output:

```text
fft: 1 0
```

## Fixture results file

The program `wasm/examples/fixture_results.rs` prints the results of the Rust core for every row of
`tests/fixtures/values.tsv`. Other languages replay the fixtures and compare their result bits with it.
Run it from the repository root:
`cargo run --offline --locked --quiet -p ricemath-xprec-fft-wasm --example fixture_results`.

Each line is `R` and seven more fields, separated by tabs:
type (`f64`, `f32` or `text`), function number, `name:case`, arguments, results, status, detail field.

- The function number is the position of the name in the sorted list of function names, from 0.
- The case is the line number of the fixture row, because the fixture has no case names.
- A list has items separated by commas. An empty list is `-`.
- A floating-point number is its bits in 16 (`f64`) or 8 (`f32`) hexadecimal digits.
- An integer is `i` and its decimal digits. A text is `t` and its UTF-8 bytes in hexadecimal digits.
- A complex number is two numbers. A slice argument is `n` and its length, then its elements.
- The status is the C status number. Zero is success.
- The detail field is `name` when the C function sets the detail, or `-`.

The last line is `END` and the number of `R` lines. The program exits with a failure status when a
result differs from its fixture value at the tolerance of the Rust tests.

## Prebuilt archives

The shared library has the name `libricemath_xprec_fft_capi.so` on Linux and `@rpath/libricemath_xprec_fft_capi.dylib` on macOS, not a folder of the build machine. A program finds it through the rpath it was linked with, or through a standard folder such as `/usr/local/lib` or the `LD_LIBRARY_PATH` of its run.

You do not need a Rust toolchain to use the C library. Each tagged release has one archive for each platform and a file `SHA256SUMS.txt`.

Platforms:

- Linux x86_64 and aarch64 (`.tar.gz`)
- macOS x86_64 and aarch64 (`.tar.gz`)
- Windows x86_64 and aarch64 (`.zip`)

Archives:

| Archive name ends with | Processor | Use |
|---|---|---|
| the target name (for example `x86_64-unknown-linux-gnu`) | any processor of the platform | Normal. Recommended. |
| `-x86-64-v3` | x86-64 with AVX2, BMI2 and FMA (Linux and Windows) | Only when your processor has level v3. |
| `-x86-64-v4` | x86-64 with AVX-512 (Linux and Windows) | Only when your processor has level v4. |

The level builds give the same result bits as the normal build. The build turns off fused multiply-add, so no result bit can change.
A release text names each archive that was built but not run, because the build machine had no support for its level.

To see the level of your processor on Linux, run `grep -o -w -E 'avx2|bmi2|fma|avx512f|avx512bw|avx512cd|avx512dq|avx512vl' /proc/cpuinfo | sort -u`.
Level v3 needs `avx2`, `bmi2` and `fma`. Level v4 also needs the five `avx512` names.
On Windows, run `[System.Runtime.Intrinsics.X86.Avx512BW]::IsSupported` in PowerShell 7. For level v3 use `Avx2`.

Each archive holds `include/ricemath_xprec_fft.h`, the shared and the static library in `lib/`, and the licence files.

To download and link an archive:

1. Download the archive for your platform and `SHA256SUMS.txt` from the release page.
2. Check it: `sha256sum -c SHA256SUMS.txt --ignore-missing`.
3. Unpack it.
4. Compile with `-I <dir>/include`. Link with `-L <dir>/lib -lricemath_xprec_fft_capi -lm`. On Linux add `-ldl -lpthread`.
5. For the shared library, put `<dir>/lib` in `LD_LIBRARY_PATH` (Linux), `DYLD_LIBRARY_PATH` (macOS) or `PATH` (Windows).

On Windows, link `ricemath_xprec_fft_capi.dll.lib` and keep the DLL next to your program.

## Release notes

Version 0.1.0 adds the C99 exports with a checked header, fixture parity and C examples. It adds prebuilt archives for Linux, macOS and Windows.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
