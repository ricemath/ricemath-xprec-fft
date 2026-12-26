# ricemath-xprec-fft for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#vb)

Fourier transforms, convolution, chirp transforms and circular deconvolution
with about 32 decimal digits. Your COBOL program calls the C library with `CALL`.
Each real number is two `COMP-2` parts: a high part and a low part.

## Install

You need Cargo and GnuCOBOL 3 or later (`cobc`). Build the C library from the
repository root. No package is published.

```sh
cargo build --offline --locked --release -p ricemath-xprec-fft-capi
```

Copy the files of `cobol/copy` where `cobc` can find them. Compile with a static
call and link the C library:

```sh
cobc -x -free -fstatic-call -I cobol/copy -o basic cobol/example/basic.cob \
  -Ltarget/release -lricemath_xprec_fft_capi -Q -Wl,--no-as-needed -Q -Wl,-rpath,$PWD/target/release
```

Use `-fstatic-call`. Some function names are longer than 31 characters. The
dynamic loader of GnuCOBOL refuses such names.

## Example

This complete program convolves two arrays. It reads a rejected input from the status.

```cobol
>>SOURCE FORMAT FREE
IDENTIFICATION DIVISION.
PROGRAM-ID. BASIC.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMXSTATUS.
*> Each real number is two COMP-2 parts (hi, lo), so two numbers take four.
01  A-TAB.
    05  A-NUM          COMP-2 OCCURS 4 TIMES.
01  B-TAB.
    05  B-NUM          COMP-2 OCCURS 4 TIMES.
01  OUT-TAB.
    05  OUT-NUM        COMP-2 OCCURS 6 TIMES.
01  SCRATCH.
    05  SC             COMP-2 OCCURS 1024 TIMES.
01  COUNT-A            BINARY-C-LONG UNSIGNED VALUE 2.
01  COUNT-OUT          BINARY-C-LONG UNSIGNED VALUE 3.
01  SCRATCH-LEN        BINARY-C-LONG UNSIGNED.
01  STATUS-CODE        BINARY-LONG.
01  SHOWN              PIC Z9.9.
01  I                  BINARY-LONG.
01  DETAIL-AREA.
    COPY RMXDETAIL.
PROCEDURE DIVISION.
MAIN-PARA.
    INITIALIZE A-TAB B-TAB OUT-TAB
    MOVE 1 TO A-NUM(1)
    MOVE 2 TO A-NUM(3)
    MOVE 3 TO B-NUM(1)
    MOVE 4 TO B-NUM(3)
    CALL "rm_xprecfft_convolve_scratch_len" USING
        BY VALUE COUNT-A BY VALUE COUNT-A
        BY REFERENCE SCRATCH-LEN DETAIL-AREA
        RETURNING STATUS-CODE
    IF STATUS-CODE NOT = RMX-SUCCESS
        DISPLAY RMX-DETAIL-NAME ": " RMX-DETAIL-REASON
        STOP RUN RETURNING 1
    END-IF
    CALL "rm_xprecfft_convolve" USING
        BY REFERENCE A-TAB BY VALUE COUNT-A
        BY REFERENCE B-TAB BY VALUE COUNT-A
        BY REFERENCE OUT-TAB BY VALUE COUNT-OUT
        BY REFERENCE SCRATCH BY VALUE SCRATCH-LEN
        BY REFERENCE DETAIL-AREA
        RETURNING STATUS-CODE
    IF STATUS-CODE NOT = RMX-SUCCESS
        DISPLAY RMX-DETAIL-NAME ": " RMX-DETAIL-REASON
        STOP RUN RETURNING 1
    END-IF
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
        MOVE OUT-NUM(2 * I - 1) TO SHOWN
        DISPLAY FUNCTION TRIM(SHOWN) " " WITH NO ADVANCING
    END-PERFORM
    DISPLAY " "
    STOP RUN.
```

Output:

```text
3.0 10.0 8.0
```

## Copybooks

- `RMXSTATUS`: status codes and the direction constants.
- `RMXDOUBLE`, `RMXCOMPLEX`, `RMXSTDDEV`, `RMXVARIANCE`, `RMXPOLAR`: the structs.
- `RMXDETAIL`: the error detail group. Pass it as the last argument.

## Types

- `double` is `COMP-2`. `int32_t` is `BINARY-LONG`. `uint64_t` and `size_t` are
  `BINARY-C-LONG UNSIGNED`.
- A scalar the C function takes by value is passed `BY VALUE`. A pointer is passed `BY REFERENCE`.
- A std_dev array has no optional argument in COBOL. Call the function with `_u`
  at the end. Pass a table of zeros for no uncertainty.
- No function of the header takes a callback, so no `PROCEDURE-POINTER` is needed.
  Every function of the header can be called from COBOL.

## How to read an error

Each function returns a status. `0` is `RMX-SUCCESS`. Other values:
`1` invalid input, `2` length, `3` overflow, `4` null pointer, `5` internal.
On an error the detail group holds the name of the function (`RMX-DETAIL-NAME`)
and the reason (`RMX-DETAIL-REASON`). The program does not stop.

## Functions

All functions return the status as `BINARY-LONG` (use `RETURNING`).
Each takes the detail group as its last argument.

- `rm_xprecfft_new`, `rm_xprecfft_from`: make a number from two parts or one `COMP-2`.
- `rm_xprecfft_hi`, `rm_xprecfft_lo`: the high or low part of a number.
- `rm_xprecfft_is_finite`: 1 when the number is finite, else 0.
- `rm_xprecfft_add`, `_sub`, `_mul`, `_div`, `_neg`, `_sqrt`: arithmetic on numbers with about 32 digits.
- `rm_xprecfft_unit`: the root of unity for index `k` of `n` points.
- `rm_xprecfft_fft_scratch_len`, `_convolve_scratch_len`, `_czt_scratch_len`,
  `_deconvolve_scratch_len`: the length of the scratch table that the call needs.
- `rm_xprecfft_fft`: Fourier transform of a complex table. Direction `-1` forward, `1` inverse.
- `rm_xprecfft_rfft`, `rm_xprecfft_irfft`: Fourier transform of real input, and its inverse.
- `rm_xprecfft_convolve`: convolution of two real tables.
- `rm_xprecfft_czt`: chirp transform from a start angle and a step.
- `rm_xprecfft_deconvolve`: circular deconvolution. It also returns a factor.
- `rm_xprecfft_fft_u`, `_rfft_u`, `_convolve_u`, `_czt_u`, `_deconvolve_u`: the same,
  with the standard deviation of each input and the variance of each result.
- `rm_xprecfft_amplitude_phase_uncertainty`: amplitude and phase with their uncertainty.

For inputs, units and results of each function, see
[the function pages](../docs/pages/functions.md).

## Release notes

First version. It covers every function of the header.

## Source

[Source folder](https://github.com/ricemath/ricemath-xprec-fft/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
