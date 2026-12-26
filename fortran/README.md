# ricemath-xprec-fft for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#vb)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits. The module calls the C library with `iso_c_binding`.
It keeps each real number as two double precision parts.

## Install

You need Cargo, gfortran and fpm. The locked Rust sources must be in the local
Cargo cache. Build the C library from the repository root. No package is published.

```sh
cargo build --offline --locked --release -p ricemath-xprec-fft-capi
cd fortran
fpm build --compiler gfortran --link-flag "-L$PWD/../target/release"
fpm install --compiler gfortran --prefix "$HOME/.local" \
  --link-flag "-L$PWD/../target/release"
```

The install command puts the module files and the Fortran archive in the prefix.
Keep the C library too. Link your program with both libraries.
For a local fpm application, add this dependency to its manifest:

```toml
[dependencies]
ricemath-xprec-fft = { path = "/path/to/ricemath-xprec-fft/fortran" }
```

Pass the C library search path when you build the application:

```sh
fpm build --compiler gfortran --link-flag "-L/path/to/ricemath-xprec-fft/target/release"
```

Set `LD_LIBRARY_PATH` to that directory before you run on Linux.
On macOS use `DYLD_LIBRARY_PATH`. A static C link needs the platform system libraries.
The manifest lists `dl`, `pthread` and `m` for Unix systems.

## Example

This complete program convolves two arrays. It handles a rejected input with a status.

```fortran
program basic
  use, intrinsic :: iso_c_binding
  use ricemath_xprec_fft
  implicit none
  type(dd) :: a(2), b(2), out(3)
  type(cx), allocatable :: scratch(:)
  type(error_detail) :: detail
  integer(c_size_t) :: count
  integer(c_int32_t) :: status
  a = [dd(1.0_c_double,0.0_c_double), dd(2.0_c_double,0.0_c_double)]
  b = [dd(3.0_c_double,0.0_c_double), dd(4.0_c_double,0.0_c_double)]
  out = dd()
  status = convolve_scratch_len(2_c_size_t,2_c_size_t,count,detail)
  if (status /= success) then
    print *, trim(error_text(detail%name)), ': ', trim(error_text(detail%reason))
    stop 1
  end if
  allocate(scratch(count))
  scratch = cx()
  status = convolve(a,b,out,scratch,detail)
  if (status /= success) then
    print *, trim(error_text(detail%name)), ': ', trim(error_text(detail%reason))
    stop 1
  end if
  print '(3(f4.0,1x))', out%hi
end program
```

From the `fortran` directory, run the supplied example:

```sh
fpm run --example basic --compiler gfortran \
  --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
```

Output:

```text
3.  10.   8.
```

## Arrays and units

Use `type(dd)` arrays for real samples. Each item has `hi` and `lo` parts.
Use `type(cx)` arrays for complex samples. Each item has `re` and `im` of type `dd`.
Add hi and lo for an ordinary double precision result. Keep both for all digits.
Use `new` to normalize a pair from another source. `from_float` sets the low part to zero.
All real scalar arguments have kind `c_double`. Counts have kind `c_size_t`.
Directions and statuses have kind `c_int32_t`. The integers of `unit` have kind `c_int64_t`.
They carry the unsigned C bit patterns. Use nonnegative values for ordinary counts.

You supply `out` and `scratch`. Initialize them with `dd()` or `cx()`.
The scratch length helpers give counts of complex elements for the C boundary.
Use these helpers even when a Rust workspace count is known.
Do not pass overlapping writable buffers. All outputs and workspace are separate from inputs.
The array wrappers infer lengths. They do not allocate workspace or stop the process.

Fourier and chirp outputs have sample units. The inverse divides by the sample count.
Convolution outputs have the product of the input units.
Deconvolution outputs have the units of `y` divided by the units of `h`.
Chirp frequencies use turns per sample. Phase uncertainty uses radians.

## Errors

Each function returns an integer status. Zero (`success`) means success.
Every call takes `detail` of type `error_detail`. It holds `kind`, `name` and `reason`.
The strings have a zero terminator. Use `trim(error_text(detail%name))` and
`trim(error_text(detail%reason))` to read them. Read detail only after an error.
A successful call leaves the old detail unchanged.

| Status | Constant | Meaning |
| --- | --- | --- |
| 1 | `invalid_input` | A value breaks a rule. |
| 2 | `length_error` | A buffer or uncertainty list has the wrong length. |
| 3 | `overflow` | A count or numeric result does not fit. |
| 4 | `null_pointer` | A required C pointer is null. |
| 5 | `internal_error` | The C boundary caught an internal error. |

For example, `status = unit(1_c_int64_t,0_c_int64_t,value,detail)`
returns `invalid_input`. The error name is `n`. You can report the error and continue.
The scalar API test checks this case and makes more calls after it.

Transforms reject empty or nonfinite samples, wrong output lengths and short workspace.
`sqrt_dd` rejects a negative or nonfinite value. `unit` rejects a zero denominator.
The scratch helpers report size overflow. Arithmetic can return nonfinite parts with
success. Use `is_finite` to check them.
Outputs stay unchanged on error. Workspace can change.
A missing uncertainty result or input gives `length_error` and names `std_dev`.

## Uncertainty

`fft`, `rfft`, `czt`, `convolve` and `deconvolve` take optional `std_dev`.
When you pass it, also pass `variance`. Each uncertainty is finite and nonnegative,
in the unit of its input sample. One item applies to every sample.
Otherwise use one item per sample. Errors of samples and components are independent.

For `fft`, `rfft` and `czt`, use an array of `sample_std_dev`.
Each item has real and imaginary components `re` and `im`.
For real samples, use zero for `im`; `rfft` uses the real component.
The result array has type `complex_variance`, with `re`, `im` and `cov` fields.
They are real variance, imaginary variance and covariance, in squared output units.

For `convolve`, use `convolution_std_dev` for `std_dev`.
Its allocatable real arrays `a` and `b` hold the two input uncertainties.
For example, `convolution_std_dev([0.1_c_double],[0.2_c_double])` broadcasts both.
Each member can instead have one item per sample of its input array.
Both members must be allocated. For `deconvolve`, pass a real array for `std_dev`.
The kernel `h` is exact. These two functions fill a real `variance` array.
Take the square root of each variance for a standard uncertainty in output units.
Every variance array has the same length as `out`.

The value bits are the same with and without uncertainties. Zero uncertainties give
zero variances. Linear transforms propagate variances exactly. Convolution includes
the independent product variance. Polar conversion uses first derivatives.

For example, after you allocate separate `x`, `out`, `scratch` and `variance` arrays:

```fortran
status = fft(x,-1_c_int32_t,out,scratch,detail, &
  std_dev=[sample_std_dev(0.1_c_double,0.2_c_double)],variance=variance)
```

## Functions

All signatures below return status and end with `detail`.
Array transforms also take `out` and `scratch`, as in the example.
Optional uncertainty arguments follow `detail`.

| Function and inputs | Result and unit |
| --- | --- |
| `new(hi,lo,out,detail)` | A normalized `dd` equal to hi + lo, in their unit. |
| `from_float(value,out,detail)` | A `dd` from one `c_double`, in the input unit. |
| `hi(value,out,detail)` | The large part of a `dd`, nearest to the number, in its unit. |
| `lo(value,out,detail)` | The small part that holds the next digits, in the input unit. |
| `is_finite(value,out,detail)` | Integer 1 if both parts are finite, else 0; no unit. |
| `add(a,b,out,detail)`, `sub(a,b,out,detail)` | Sum or difference of two `dd` values in the same unit. |
| `mul(a,b,out,detail)`, `div(a,b,out,detail)` | Product or quotient of two `dd` values; product or quotient units. |
| `neg(value,out,detail)` | Negative `dd`, in the input unit. |
| `sqrt_dd(value,out,detail)` | Square root with about 32 digits, in the square root of the input unit. |
| `unit(k,n,out,detail)` | A `cx` with cosine and sine of 2 pi k / n; no unit. |
| `fft(x,direction,out,scratch,detail)` | Frequencies from complex samples, or back. Same length and unit as x. Direction -1 is forward; +1 is inverse. |
| `rfft(x,out,scratch,detail)` | The first n/2+1 frequency bins from n real samples; sample units. |
| `irfft(x,out,scratch,detail)` | Goes back from the half spectrum to n real samples. Set n with the output length. Sample units. |
| `convolve(a,b,out,scratch,detail)` | Mixes two real arrays so each output is a sum of products. Length size(a)+size(b)-1, in product units. |
| `czt(x,start,step,out,scratch,detail)` | Spectrum at any start and spacing. Frequencies are start + k step in turns per sample. Output length selects the bin count; sample units. |
| `deconvolve(y,h,out,scratch,factor,detail)` | Undoes smearing by a known circular filter. Arrays have the same length. Output has y/h units. The dimensionless factor is the largest over the smallest spectral magnitude of h. |
| `amplitude_phase_uncertainty(value,variance,out,detail)` | A `polar_uncertainty` with amplitude and phase standard uncertainties. Amplitude has value units. Phase uses radians. Rejects a value that is zero within uncertainty. |
| `fft_scratch_len(n,out,detail)` | Workspace count for fft, rfft and irfft, in complex elements. |
| `convolve_scratch_len(n,m,out,detail)` | Workspace count for two convolution input lengths, in complex elements. |
| `czt_scratch_len(n,count,out,detail)` | Workspace count for n inputs and count chirp bins, in complex elements. |
| `deconvolve_scratch_len(n,out,detail)` | Workspace count for circular deconvolution, in complex elements. |

The [function guide](../docs/pages/functions.md) gives the mathematics in plain words.

## Direct C calls

The module `ricemath_xprec_fft_c` exposes all header functions as `c_` names.
For example, `rm_xprecfft_fft` is `c_fft` and `rm_xprecfft_from` is `c_from`.
These calls take the header arguments in order, with explicit lengths.
The pointer arrays are assumed-size Fortran arrays. Scalar C inputs pass by value.
C output pointers and detail pass by reference. Detail is required in this interface.
All buffers must be initialized, separate and at least as long as their stated lengths.

The five C uncertainty calls are `c_fft_u`, `c_rfft_u`, `c_czt_u`,
`c_convolve_u` and `c_deconvolve_u`. Each has the same value output and the
variance outputs described above. The plain Fortran names select these calls
when `std_dev` and `variance` are present. There is no uncertain `irfft` in the header.

## Release notes

Version 0.1.0 adds the ISO C module and array wrappers for all header functions.
It includes optional sample uncertainties, fixture replay and status errors.

## Source

[Source folder](https://github.com/ricemath/ricemath-xprec-fft/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
