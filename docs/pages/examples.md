# Examples from daily work

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Each example is a Rust program: `examples/daily_examples.rs`. The gate runs it and compares its output with the text below. Run it with `cargo run --example daily_examples`.

## Rain totals over three days

You have the rain of six days in mm: 2, 0, 5, 1, 0, 3. You want the total of each window of three days. This is a [convolution](https://en.wikipedia.org/wiki/Convolution) with the list 1, 1, 1. The four full windows are the items 2 to 5 of the result.

## Mean power of a meter

A meter reads the power in kW once each hour for eight hours. The first item of the spectrum from `rfft` is the sum of all readings. Divide it by 8 to get the mean.

## Undo a sensor that mixes readings

A sensor gives each reading in volts as 0.6 of the true value plus 0.4 of the one before. You know this filter. `deconvolve` gives the true readings back. It also returns the factor by which the noise grows; the example only checks that the call succeeds.

## Output

<!-- output:daily -->
```text
rain totals (mm):
  7.0
  6.0
  6.0
  4.0
sum of power (kW): 20.0
mean power (kW): 2.500
sharp readings (V):
  1.000000
  2.000000
  3.000000
  4.000000
noise growth: true
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
