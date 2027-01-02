# ricemath-xprec-fft

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

Guide: [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

## In plain words

This library computes [Fourier transforms](https://en.wikipedia.org/wiki/Fourier_transform), [convolutions](https://en.wikipedia.org/wiki/Convolution) and [deconvolutions](https://en.wikipedia.org/wiki/Deconvolution) with about 32 decimal digits, twice as many as an ordinary `f64` gives. Use it when `f64` loses all the digits of your answer.

The crate has no `f32` form and computes in `DoubleDouble`.

**What you can do with it:**

- Add, subtract, multiply, divide and take the square root of numbers with about 32 digits ([`DoubleDouble`](#doubledouble), [`sqrt`](#sqrt)).
- Get exact-looking roots of unity, the numbers cos and sin of 2 pi k / n ([`unit`](#unit)).
- Transform a list of complex samples of any length into frequencies, and back ([`fft`](#fft)).
- Transform a list of real samples, and keep only the half of the spectrum that carries information ([`rfft`](#rfft), [`irfft`](#irfft)).
- Convolve two lists of numbers without rounding noise ([`convolve`](#convolve)).
- Compute the spectrum at any chosen frequencies, not only the usual grid ([`czt`](#czt)).
- Undo a smearing that a known filter caused, and learn how much the noise grows ([`deconvolve`](#deconvolve)).
- Get the variance of every output from the variance of every input ([`fft_u`](#fft_u), [`rfft_u`](#rfft_u), [`convolve_u`](#convolve_u), [`czt_u`](#czt_u), [`deconvolve_u`](#deconvolve_u)).

**Who uses it:**

- Numerical analysts who test a fast algorithm against a reference with more digits than `f64`.
- Physicists and astronomers who recover a sharp signal from a data set that an instrument has blurred.
- Engineers who build [signal processing](https://en.wikipedia.org/wiki/Signal_processing) chains and need the uncertainty of each output.
- Embedded programmers who need the same bits on every machine, with no heap and no operating system (the crate is <abbr title="The crate does not use the Rust standard library, so it runs on small devices with no operating system.">`no_std`</abbr>).

**Main topics:**

- [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic): a computer keeps a number with a fixed count of digits, so it rounds.
- [Double-double arithmetic](https://en.wikipedia.org/wiki/Double-double_arithmetic): one number is the sum of two `f64` numbers. This doubles the digits.
- [Discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform) and [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform): turn samples in time into amplitudes at frequencies, quickly.
- [Convolution](https://en.wikipedia.org/wiki/Convolution): mix two lists so that each output is a sum of products. A smearing filter does this to a signal.
- [Chirp Z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform): the spectrum at frequencies that you choose.
- [Deconvolution](https://en.wikipedia.org/wiki/Deconvolution): undo a convolution.
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): carry the errors of the inputs through to the outputs.

**A small worked example.** Add `1e-20` to 1. An `f64` rounds the sum to 1 and loses the `1e-20`. A `DoubleDouble` keeps it:

```rust
use ricemath_xprec_fft::DoubleDouble;
let x = DoubleDouble::from(1.0) + DoubleDouble::from(1e-20);
assert_eq!((x - DoubleDouble::ONE).hi(), 1e-20);
```

Deconvolution gives a second example. The list `h = [3, 1, 0, 1]` smears the list `x = [1, 1, 0, 0]`. The smeared list is `y = [4, 4, 1, 1]` (each `y[k]` is the sum of `h[(k - i) mod 4] * x[i]` over `i`). `deconvolve(&y, &h, ...)` gives back `x`: the doc test checks that `out[0]` and `out[1]` are 1 to within `1e-30`.

![A double-double number is the sum of two f64 numbers: a large part hi and a very small part lo.](../images/double-double.svg)

## Number types

Each number function has four input forms. `name` takes `f64`. `name_f32` takes `f32` and rounds once. `name_u` takes measured numbers. `name_ratio` takes integers or exact ratios. The ratio result is exact only when the function has an exact formula; other ratio forms round to `f64`. A 64-bit integer that `f64` cannot hold gives an error. See [the full number-form list](../number-forms.tsv).

For example, `czt(..., 0.5, ...)` uses `f64`; `czt_f32(..., 0.5_f32, ...)` uses `f32`; `czt_u(..., 0.5, ...)` accepts measured inputs; and `czt_ratio(..., (1_i64, 2_i64), ...)` accepts an exact ratio. With one input sample `1 + 0i` and one output, each gives `1 + 0i`.

## Words to know

- **<abbr title="A way to write a number with a fixed count of significant digits and an exponent.">Floating-point</abbr> number:** see [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic). An `f64` is the [double-precision format](https://en.wikipedia.org/wiki/Double-precision_floating-point_format), about 16 decimal digits.
- **[Double-double](https://en.wikipedia.org/wiki/Double-double_arithmetic):** two `f64` numbers `hi` and `lo`, whose sum is the number. About 32 decimal digits.
- **[Round-off error](https://en.wikipedia.org/wiki/Round-off_error):** the small error that comes from rounding to the digits that the format can hold.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** a number `re + i im` with a real part and an imaginary part. `ComplexDouble` holds one.
- **[Fourier transform](https://en.wikipedia.org/wiki/Fourier_transform), [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform) (DFT):** the sum `y_k = sum_j x_j e^(-2 pi i j k / n)`. It tells how much of each frequency is in the samples.
- **<abbr title="Another name for the list of values of the Fourier transform: one complex number for each frequency.">Spectrum</abbr>:** the output of a Fourier transform.
- **[Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) (FFT):** a quick way to compute the DFT, in about `n log n` steps instead of `n^2`.
- **[Root of unity](https://en.wikipedia.org/wiki/Root_of_unity):** a complex number `w` with `w^n = 1`. The Fourier transform uses `e^(2 pi i k / n)`.
- **[Radix](https://en.wikipedia.org/wiki/Radix):** here, the factor (2, 3 or 5) that one step of the Stockham transform splits the length by.
- **[Bluestein's algorithm](https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm):** a way to do a transform of any length with a convolution of a power-of-2 length.
- **[Convolution](https://en.wikipedia.org/wiki/Convolution), [circular convolution](https://en.wikipedia.org/wiki/Circular_convolution):** a sum of products of shifted lists. In the circular form the list wraps around.
- **[Chirp](https://en.wikipedia.org/wiki/Chirp):** a signal whose frequency changes with time; here the factor `e^(-pi i step k^2)`.
- **[Chirp Z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform) (CZT):** the sum `sum_j x_j e^(-2 pi i j (start + k step))`, for any `start` and `step`.
- **[Deconvolution](https://en.wikipedia.org/wiki/Deconvolution):** find `x` when you know `y = h * x` and `h`.
- **<abbr title="A work buffer that the caller gives to the function, so the function needs no heap memory.">Scratch</abbr>:** the buffer of working space that you pass in. The `_scratch_len` functions tell its size.
- **[Variance](https://en.wikipedia.org/wiki/Variance), [covariance](https://en.wikipedia.org/wiki/Covariance), [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation):** measures of how much a value scatters. The standard deviation is the square root of the variance.
- **[Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty):** how the scatter of the inputs becomes the scatter of the outputs.
- **[Taylor series](https://en.wikipedia.org/wiki/Taylor_series):** a sum of powers that approximates a function, used here for cos and sin.
- **[Fused multiply-add](https://en.wikipedia.org/wiki/Fused_multiply%E2%80%93add):** one machine step that computes `a * b + c` with a single rounding. It gives the exact rounding error of a product.

## How the parts fit together

![A map of the functions: DoubleDouble and unit feed fft; convolve, czt and deconvolve call fft.](../images/call-map.svg)

- **Numbers:** [`DoubleDouble`](#doubledouble) with [`new`](#new), [`hi`](#hi), [`lo`](#lo), [`is_finite`](#is_finite) and [`sqrt`](#sqrt). Every other function uses it. [`ComplexDouble`](#complexdouble) holds a complex number made of two of them.
- **Roots of unity:** [`unit`](#unit) gives the factors that the transforms need. You rarely call it yourself.
- **Fourier transforms:** [`fft`](#fft) for complex samples, [`rfft`](#rfft) for real samples, [`irfft`](#irfft) to go back from `rfft`. Use `rfft` instead of `fft` when your samples are real: the output is half as long.
- **Products and chirps:** [`convolve`](#convolve) multiplies two spectra. [`czt`](#czt) evaluates the spectrum at chosen frequencies. Use `czt` instead of `fft` when the frequencies are not the usual `k / n`.
- **Deconvolution:** [`deconvolve`](#deconvolve) divides one spectrum by another. Use it after you measured a signal and know the filter.
- **Uncertainty:** each transform has a `_u` form: [`fft_u`](#fft_u), [`rfft_u`](#rfft_u), [`convolve_u`](#convolve_u), [`czt_u`](#czt_u), [`deconvolve_u`](#deconvolve_u). The value part has the same bits as the plain form. Add the variances only when you need them.
- **Usual order of calls:** (1) find the buffer size with a `_scratch_len` function; (2) allocate `scratch` and `out`; (3) call the function; (4) read `out`, and `variance` for a `_u` function. Handle every `Result`.

![fft uses Stockham steps when n has only the factors 2, 3 and 5, and Bluestein's method otherwise.](../images/fft-method.svg)

## Numbers

### DoubleDouble

**In plain words:** The number type of the library. It keeps about 32 decimal digits, where an `f64` keeps about 16. You add, subtract, multiply, divide and negate it with the usual operators.

**Inputs:** Two `DoubleDouble` values for `+`, `-`, `*` and `/`. Build one with `DoubleDouble::from(1.0)` (from an `f64`), with [`new`](#new), or with the constants `ZERO` and `ONE`.

**Result:** A `DoubleDouble`. The range is that of `f64`. A result outside the range has a part that is not finite.

**It fails when:** It never returns an error and never panics. An overflow gives a part that is not finite; test it with [`is_finite`](#is_finite). Products below about `1e-290` lose digits.

**Method:** The number is the unevaluated sum `hi + lo` of two `f64`, and each operation uses exact error terms of the sum and of the product.

**More detail:** The part `lo` is at most half a unit in the last place of `hi`. So `hi` is the `f64` nearest to the number, and `lo` holds the next digits. A sum, difference, product or quotient has a relative error of at most `2^-102` when no part overflows or underflows. The sum uses the exact [two-sum](https://en.wikipedia.org/wiki/2Sum) step. The product uses a [fused multiply-add](https://en.wikipedia.org/wiki/Fused_multiply%E2%80%93add) from `libm` for the exact rounding error. The memory layout is two `f64` in a row (`repr(C)`).

**How it fits:** Every function of the crate reads and writes `DoubleDouble` values. [`ComplexDouble`](#complexdouble) pairs two of them. [`sqrt`](#sqrt) and [`unit`](#unit) add the square root and the roots of unity.

### new
**Sources:** method in [docs/methods/double.md](../methods/double.md#doubledouble-new); Knuth, The Art of Computer Programming, volume 2 (not read); 2Sum (<https://en.wikipedia.org/wiki/2Sum>) (not read). Status: in the gap list: only work named is unread (Knuth, 2Sum); no full derivation of the exactness.

**In plain words:** Builds a `DoubleDouble` from two `f64` numbers `hi` and `lo`. Use it when you have the two parts of a number from another source. (This is the method `DoubleDouble::new`.)

**Inputs:** `hi` and `lo`: any two `f64` values.

**Result:** The `DoubleDouble` equal to `hi + lo`, in the normal form.

**It fails when:** It never returns an error.

**Method:** An exact two-sum of the two inputs.

**More detail:** The inputs need not be in the normal form. The function adds them exactly and so restores the rule that `lo` is at most half a unit in the last place of `hi`. For `new(1.0, 1e-20)` the parts are `hi = 1.0` and `lo = 1e-20`; the doc test checks this. The two-sum is Knuth's exact [2Sum](https://en.wikipedia.org/wiki/2Sum) step.

**How it fits:** [`hi`](#hi) and [`lo`](#lo) read the parts back. [`DoubleDouble`](#doubledouble) describes the type.

### hi
**Sources:** method in [docs/methods/double.md](../methods/double.md#doubledouble-hi-and-lo). Status: complete.

**In plain words:** Gives the large part of a `DoubleDouble`: the `f64` nearest to the number. Use it to print a number or to compare it with an `f64` result.

**Inputs:** A `DoubleDouble` (the receiver).

**Result:** An `f64`.

**It fails when:** It never returns an error.

**Method:** Returns the stored `hi` field.

**More detail:** This is the same value that you get by rounding the number to `f64`. All the digits beyond the 16th are in [`lo`](#lo). Most tests of the library compare `hi()` with an expected value.

**How it fits:** [`lo`](#lo) is the other part. [`new`](#new) builds the number from two parts.

### lo
**Sources:** method in [docs/methods/double.md](../methods/double.md#doubledouble-hi-and-lo). Status: complete.

**In plain words:** Gives the small part of a `DoubleDouble`. Use it when you need the digits that an `f64` cannot hold.

**Inputs:** A `DoubleDouble` (the receiver).

**Result:** An `f64`, at most half a unit in the last place of [`hi`](#hi).

**It fails when:** It never returns an error.

**Method:** Returns the stored `lo` field.

**More detail:** The sum `hi + lo` is the number. For `1 + 1e-20`, `hi` is 1 and `lo` is `1e-20`. The size of `lo` is at most half a unit in the last place of `hi`.

**How it fits:** [`hi`](#hi) is the large part. [`DoubleDouble`](#doubledouble) describes the type.

### is_finite
**Sources:** method in [docs/methods/double.md](../methods/double.md#doubledouble-is_finite). Status: complete.

**In plain words:** Tells whether a `DoubleDouble` is an ordinary number. Use it to find an overflow in a result.

**Inputs:** A `DoubleDouble` (the receiver).

**Result:** `true` when both parts are finite, otherwise `false`.

**It fails when:** It never returns an error.

**Method:** Tests `hi` and `lo` with `f64::is_finite`.

**More detail:** A number that is infinite or not a number (NaN) makes the answer `false`. The transforms use this test on their inputs: they refuse a sample that is not finite.

**How it fits:** All the functions that read samples check them with this test. See [`fft`](#fft) and [`convolve`](#convolve).

### sqrt
**Sources:** method in [docs/methods/turn.md](../methods/turn.md#doubledouble-sqrt); Newton's method (<https://en.wikipedia.org/wiki/Newton%27s_method>) (not read). Status: complete.

**In plain words:** The square root of a `DoubleDouble`, with about 32 digits. (This is the method `DoubleDouble::sqrt`.)

**Inputs:** The receiver: a finite `DoubleDouble` that is not negative.

**Result:** `Ok` with the square root. The relative error is at most `2^-102`. The square root of 0 is 0.

**It fails when:** `Error::InvalidInput` named `self`, when the number is negative or not finite.

**Method:** Newton iteration on the `f64` square root from `libm`.

**More detail:** The start value is the `f64` square root of the high part. Two [Newton](https://en.wikipedia.org/wiki/Newton%27s_method) steps `y + (x - y*y) / (2y)` then correct it. Each step roughly doubles the number of right digits. The doc test squares the root of 2 and checks that it differs from 2 by less than `1e-30`.

**How it fits:** It is the only function in this group that is not an operator. It uses [`DoubleDouble`](#doubledouble) arithmetic. The transforms do not call it.

### unit
**Sources:** method in [docs/methods/turn.md](../methods/turn.md#unit); Taylor series (<https://en.wikipedia.org/wiki/Taylor_series>) (not read); Root of unity (<https://en.wikipedia.org/wiki/Root_of_unity>) (not read). Status: in the gap list: the low part of pi / 4 is a stored number that no read work gives.

**In plain words:** Gives the point on the unit circle at the angle `2 pi k / n`: its cosine and its sine. Use it to get exact-looking [roots of unity](https://en.wikipedia.org/wiki/Root_of_unity) with 32 digits.

**Inputs:** `k` (`u64`): the step number. `n` (`u64`): the number of steps in one full turn; it must not be 0. Any `k` is allowed; the function uses `k mod n`.

**Result:** A [`ComplexDouble`](#complexdouble) `w` with `w.re = cos(2 pi k / n)` and `w.im = sin(2 pi k / n)`. The absolute error of each part is at most `2^-102`.

**It fails when:** `Error::InvalidInput` named `n` when `n` is 0.

**Method:** Reduce the turn `k / n` to at most one eighth of a turn with integers, then sum a Taylor series in double-double.

**More detail:** The reduction uses integer arithmetic, so it is exact even for huge `n`. After it, the angle is at most `pi / 4`, and 16 terms of the [Taylor series](https://en.wikipedia.org/wiki/Taylor_series) of cos and sin are enough for the accuracy. The stored value of `pi / 4` is a pair of `f64`. The result for a quarter turn is exact: `unit(1, 4)` has `re = 0` and `im = 1` (the doc test checks it).

**How it fits:** [`fft`](#fft) builds its table of roots of unity with `unit`. [`czt`](#czt) uses it for the chirp. The result type is [`ComplexDouble`](#complexdouble).

### ComplexDouble

**In plain words:** A complex number whose real and imaginary parts are `DoubleDouble` values. The transforms read and write lists of it.

**Inputs:** Two public fields: `re` and `im`, both [`DoubleDouble`](#doubledouble).

**Result:** A plain value type. You build one with `ComplexDouble { re, im }`.

**It fails when:** It has no checks. A function that reads it checks that both parts are finite.

**Method:** A struct of two fields.

**More detail:** A [complex number](https://en.wikipedia.org/wiki/Complex_number) `re + i im` has a real part and an imaginary part. A real sample has `im` equal to zero. The library gives no operators for it; it is the container for input and output.

**How it fits:** [`fft`](#fft), [`czt`](#czt) and [`unit`](#unit) use it. The real functions [`rfft`](#rfft) and [`convolve`](#convolve) use it for the buffers.

## Fourier transforms

### fft_scratch_len
**Sources:** method in [docs/methods/fourier.md](../methods/fourier.md#fft_scratch_len). Status: complete.

**In plain words:** Tells how long the `scratch` buffer must be for a transform of `n` samples. Call it before [`fft`](#fft), [`rfft`](#rfft), [`irfft`](#irfft), [`fft_u`](#fft_u) or [`rfft_u`](#rfft_u).

**Inputs:** `n` (`usize`): the number of samples. It may be any value.

**Result:** The number of [`ComplexDouble`](#complexdouble) items of `scratch`. It is 0 for `n` equal to 0.

**It fails when:** `Error::Overflow` when the length does not fit in `usize`.

**Method:** Adds the size of the working area of the method to `2n`.

**More detail:** For a length with only the factors 2, 3 and 5 the result is `4n`. For any other length it is `4m + 2n`, where `m` is the smallest power of 2 that is at least `2n - 1`. The same length serves all five transform functions. A longer buffer is allowed.

**How it fits:** Use the result to allocate `scratch` for [`fft`](#fft), [`rfft`](#rfft), [`irfft`](#irfft), [`fft_u`](#fft_u) and [`rfft_u`](#rfft_u). [`convolve_scratch_len`](#convolve_scratch_len) is the same idea for convolution.

### Direction

**In plain words:** Tells [`fft`](#fft) to go forward (samples to frequencies) or backward (frequencies to samples).

**Inputs:** Two values: `Direction::Forward` and `Direction::Inverse`.

**Result:** A plain choice.

**It fails when:** It has no checks.

**Method:** An enum with two cases.

**More detail:** `Forward` uses the sign `-` in the exponent and no factor. `Inverse` uses the sign `+` and the factor `1 / n`. So an inverse after a forward transform gives back the samples.

**How it fits:** [`fft`](#fft) and [`fft_u`](#fft_u) take it as an argument.

### fft
**Sources:** method in [docs/methods/fourier.md](../methods/fourier.md#fft); Fast Fourier transform (<https://en.wikipedia.org/wiki/Fast_Fourier_transform>) (not read); Bluestein's FFT algorithm (<https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm>) (not read); Bluestein, 1970, title not recorded: PROVENANCE.md names only the author and the year (not read). Status: in the gap list: no work was read; the algorithms (Stockham, Bluestein) are not derived.

**In plain words:** Turns a list of complex samples into the list of its frequencies, or back. Use it when you need the [spectrum](https://en.wikipedia.org/wiki/Frequency_spectrum) of a signal with 32 digits.

**Inputs:** `x`: the samples, a non-empty slice of [`ComplexDouble`](#complexdouble), all finite. `direction`: [`Direction::Forward`](#direction) or `Direction::Inverse`. `out`: a slice of the same length as `x`. `scratch`: at least [`fft_scratch_len`](#fft_scratch_len)`(x.len())` items.

**Result:** `out[k] = sum_j x[j] e^(-2 pi i j k / n)` for the forward direction. For the inverse the sign is `+` and the result has the factor `1 / n`. The error is below `2^-95` of the sum of the sizes of `x`.

**It fails when:** `Error::InvalidInput` named `x` when `x` is empty or not finite. `Error::Length` named `out` or `scratch` when a buffer has the wrong length. `Error::Overflow` for a huge length. On an error `out` is unchanged.

**Method:** A Stockham transform (a form of the [Cooley–Tukey algorithm](https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm)) for lengths with only the factors 2, 3 and 5; [Bluestein's method](https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm) on a power of 2 for every other length.

**More detail:** The [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform) writes the samples as a sum of waves. `out[k]` is the amount of the wave with `k` cycles over the whole list. A direct sum needs `n^2` steps. The [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) splits the length by its factors and needs far fewer. Bluestein's method turns a length with any other factor into a convolution of a power-of-2 length, so every length is fast. The `unit` function gives the twiddle factors in double-double.

**How it fits:** For real samples use [`rfft`](#rfft); it gives half the output. [`fft_u`](#fft_u) adds variances. [`convolve`](#convolve) and [`deconvolve`](#deconvolve) call it inside. To transform at chosen frequencies use [`czt`](#czt).

![fft uses Stockham steps when n has only the factors 2, 3 and 5, and Bluestein's method otherwise.](../images/fft-method.svg)

### rfft
**Sources:** method in [docs/methods/fourier.md](../methods/fourier.md#rfft); Complex conjugate (<https://en.wikipedia.org/wiki/Complex_conjugate>) (not read). Status: complete.

**In plain words:** The Fourier transform of real samples. It returns only the first half of the spectrum, because the second half repeats it. Use it when your samples are real numbers.

**Inputs:** `x`: the samples, a non-empty slice of [`DoubleDouble`](#doubledouble), all finite. `out`: exactly `x.len() / 2 + 1` items. `scratch`: at least [`fft_scratch_len`](#fft_scratch_len)`(x.len())` items.

**Result:** The outputs 0 to `n / 2` of the forward transform of `x`.

**It fails when:** As [`fft`](#fft); the name of the sample argument is `x`.

**Method:** Runs the complex forward transform with zero imaginary parts and keeps the first `n / 2 + 1` outputs.

**More detail:** The transform of a real list has a symmetry: output `n - k` is the [complex conjugate](https://en.wikipedia.org/wiki/Complex_conjugate) of output `k`. So the first `n / 2 + 1` outputs hold all the information. The output at index 0 (the sum of the samples) is real. In the doc test, four samples of 1 give the sum 4 at index 0.

**How it fits:** [`irfft`](#irfft) is its inverse. [`rfft_u`](#rfft_u) adds variances. For complex samples use [`fft`](#fft).

### irfft
**Sources:** method in [docs/methods/fourier.md](../methods/fourier.md#irfft); Complex conjugate (<https://en.wikipedia.org/wiki/Complex_conjugate>) (not read). Status: complete.

**In plain words:** Goes back from the half spectrum of [`rfft`](#rfft) to the real samples.

**Inputs:** `x`: `out.len() / 2 + 1` complex values, all finite. `out`: the real samples; its length `n` is the number of samples and must not be 0. `scratch`: at least [`fft_scratch_len`](#fft_scratch_len)`(n)` items.

**Result:** The `n` real samples. The factor `1 / n` is included. The imaginary parts of `x[0]` and, for an even `n`, of the last item are ignored.

**It fails when:** `Error::InvalidInput` named `out` when `out` is empty; named `x` when it is not finite. `Error::Length` named `x` or `scratch` for a wrong length.

**Method:** Builds the full spectrum from the symmetry, then runs the inverse complex transform.

**More detail:** The missing half of the spectrum comes from the conjugate symmetry of a real signal. At index 0 and at index `n / 2` (even `n`) the value must be real, so the imaginary part is dropped. An odd `n` has no such middle item. The doc test goes forward and back with three samples and gets 5 back.

**How it fits:** It undoes [`rfft`](#rfft). For complex data use [`fft`](#fft) with `Direction::Inverse`.

### fft_u
**Sources:** same method as `fft`. Status: in the gap list: same as fft, which is incomplete.

**In plain words:** The same as [`fft`](#fft), and it also tells the uncertainty of each output. Use it when your samples are measurements with known errors.

**Inputs:** As `fft`, and `std_dev`: a slice of `[re, im]` pairs, one for each sample or one for all; each value is the standard uncertainty in the unit of the sample, finite and not negative. `variance`: a slice of the length of `x`.

**Result:** `out` has the same bits as `fft` gives. `variance[k]` has `re`, `im` and `cov`: the variance of the real part, the variance of the imaginary part, and their covariance. The inverse variances include the factor `1 / n^2`.

**It fails when:** As `fft`, and `Error::InvalidInput` or `Error::Length` named `std_dev` for a bad `std_dev`, `Error::Length` named `variance` for a wrong length.

**Method:** Exact [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) for a linear transform, with one more transform of the differences of the variances.

**More detail:** The errors of the samples are independent. For a linear map the variances of the outputs are exact, not a first-order guess. With `p` and `q` the variances of the real and the imaginary part, `var Re y_k = sum(p + q) / 2 + Re P(2k) / 2`, `var Im y_k = sum(p + q) / 2 - Re P(2k) / 2` and `cov = Im P(2k) / 2`. `P` is the transform of `p - q`. One extra transform gives all the outputs, so the cost is about twice that of `fft`. In the doc test a standard uncertainty of 0.5 in both parts of four samples gives variance 1 for the real part of output 1.

**How it fits:** Use [`fft`](#fft) when you do not need the variances. For real samples use [`rfft_u`](#rfft_u). The result type for the variances is [`ComplexVariance`](#complexvariance).

### rfft_u
**Sources:** same method as `rfft`. Status: complete.

**In plain words:** The same as [`rfft`](#rfft), with the uncertainty of each output.

**Inputs:** As `rfft`, and `std_dev`: a slice of `[s, 0]` pairs, one for each sample or one for all. Only the first number of a pair counts, but both must still be finite and not negative. `variance`: `x.len() / 2 + 1` items.

**Result:** `out` has the same bits as `rfft`. `variance` holds a [`ComplexVariance`](#complexvariance) for each output.

**It fails when:** As [`fft_u`](#fft_u).

**Method:** As `fft_u`, with the imaginary variances of the samples set to 0.

**More detail:** The inputs are real, so only the real standard uncertainty `s` counts. In the doc test, four samples of 1 with `s = 1` give a variance of 4 for the real part of output 0 (the sum of four independent errors of variance 1) and 0 for the imaginary part.

**How it fits:** Use [`rfft`](#rfft) when you do not need variances. [`fft_u`](#fft_u) handles complex samples.

### ComplexVariance

**In plain words:** Holds the scatter of one complex output: the variance of its real part, of its imaginary part, and their covariance.

**Inputs:** Three public `f64` fields: `re`, `im` and `cov`.

**Result:** A plain value type.

**It fails when:** It has no checks.

**Method:** A struct of three fields.

**More detail:** A complex output has two parts that may vary together. The [covariance](https://en.wikipedia.org/wiki/Covariance) `cov` says how. The square root of `re` is the standard uncertainty of the real part. The three numbers together give the whole error ellipse of the output.

**How it fits:** [`fft_u`](#fft_u), [`rfft_u`](#rfft_u) and [`czt_u`](#czt_u) fill it. The real-valued `_u` functions [`convolve_u`](#convolve_u) and [`deconvolve_u`](#deconvolve_u) give one `f64` variance instead.

## Convolution and chirp z-transform

### convolve_scratch_len
**Sources:** method in [docs/methods/products.md](../methods/products.md#convolve_scratch_len). Status: complete.

**In plain words:** Tells how long the `scratch` buffer must be for [`convolve`](#convolve) or [`convolve_u`](#convolve_u).

**Inputs:** `n` and `m` (`usize`): the lengths of the two lists. Neither may be 0.

**Result:** The number of [`ComplexDouble`](#complexdouble) items of `scratch`.

**It fails when:** `Error::InvalidInput` named `n` or `m` when one is 0. `Error::Overflow` for a huge length.

**Method:** Three buffers of the padded length plus the scratch of [`fft_scratch_len`](#fft_scratch_len).

**More detail:** The padded length `L` is the smallest power of 2 that is at least `n + m - 1`. The result is `3L + fft_scratch_len(L)`. For `n = 3` and `m = 5` this is at least 24 (the doc test checks it).

**How it fits:** Call it before [`convolve`](#convolve) or [`convolve_u`](#convolve_u). [`fft_scratch_len`](#fft_scratch_len) is the matching function for the transforms.

### convolve
**Sources:** method in [docs/methods/products.md](../methods/products.md#convolve); Convolution (<https://en.wikipedia.org/wiki/Convolution>) (not read); Convolution theorem (<https://en.wikipedia.org/wiki/Convolution_theorem>) (not read). Status: complete.

**In plain words:** Mixes two lists so that each output is a sum of products. Use it to apply a filter to a signal, to multiply two long numbers or polynomials, or to smear a histogram.

**Inputs:** `a` and `b`: non-empty slices of [`DoubleDouble`](#doubledouble), all finite. `out`: exactly `a.len() + b.len() - 1` items. `scratch`: at least [`convolve_scratch_len`](#convolve_scratch_len)`(a.len(), b.len())` items.

**Result:** The linear convolution: `out[k]` is the sum of `a[i] * b[k - i]` over all `i` that make sense. The error is below `2^-100` of the product of the sums of the sizes of `a` and `b`.

**It fails when:** `Error::InvalidInput` named `a` or `b` when it is empty or not finite. `Error::Length` named `out` or `scratch` for a wrong length. `Error::Overflow` for a huge length or an intermediate value that is not finite. On an error `out` is unchanged.

**Method:** Pad both lists to a power of 2, multiply their [Fourier transforms](https://en.wikipedia.org/wiki/Fast_Fourier_transform), then transform back (the [convolution theorem](https://en.wikipedia.org/wiki/Convolution_theorem)).

**More detail:** A convolution slides one list over the other. At each shift it multiplies the overlapping items and adds the products. With `a = [1, 2]` and `b = [3, 4, 5]` the result is `[3, 10, 13, 10]`. A direct sum costs about `n * m` steps. The transform method costs about `L log L` steps for padded length `L`, and the double-double arithmetic keeps the digits.

**How it fits:** [`convolve_u`](#convolve_u) adds variances. The circular form is the inverse job of [`deconvolve`](#deconvolve). It calls [`fft`](#fft) inside. [`czt`](#czt) uses the same convolution inside.

![The convolution of [1, 2] with [3, 4, 5] is [3, 10, 13, 10].](../images/convolution-example.svg)

### convolve_u
**Sources:** same method as `convolve`. Status: complete.

**In plain words:** The same as [`convolve`](#convolve), with the uncertainty of each output.

**Inputs:** As `convolve`, and `std_dev_a` and `std_dev_b`: one standard uncertainty for each sample of `a` and `b`, or one value for all samples. Each value is finite and not negative. `variance`: a slice of the length of `out`.

**Result:** `out` has the same bits as `convolve` gives. `variance[k]` is the variance of `out[k]`. The errors of the samples are independent.

**It fails when:** As `convolve`, and `Error::InvalidInput` or `Error::Length` named `std_dev_a` or `std_dev_b` for a bad list, `Error::Length` named `variance` for a wrong length.

**Method:** Exact propagation of uncertainty: three more convolutions of squares.

**More detail:** The output is linear in each of `a` and `b`. The variance is `conv(sa^2, b^2) + conv(a^2, sb^2) + conv(sa^2, sb^2)`, where `sa` and `sb` are the standard uncertainties. This is exact when the errors are independent. The last term accounts for the product of two uncertain numbers. The cost is four convolutions.

**How it fits:** Use [`convolve`](#convolve) when you do not need variances. [`deconvolve_u`](#deconvolve_u) is the same idea for deconvolution.

### czt_scratch_len
**Sources:** method in [docs/methods/products.md](../methods/products.md#czt_scratch_len). Status: complete.

**In plain words:** Tells how long the `scratch` buffer must be for [`czt`](#czt) or [`czt_u`](#czt_u).

**Inputs:** `n` (`usize`): the number of samples. `count` (`usize`): the number of outputs. Neither may be 0.

**Result:** The number of [`ComplexDouble`](#complexdouble) items of `scratch`.

**It fails when:** `Error::InvalidInput` named `n` or `count` when one is 0. `Error::Overflow` for a huge length.

**Method:** Three buffers of the padded length plus the scratch of [`fft_scratch_len`](#fft_scratch_len).

**More detail:** The padded length `L` is the smallest power of 2 that is at least `2n + count - 2`. The result is `3L + fft_scratch_len(L)`. For `n = 5` and `count = 9` it is at least 48 (the doc test checks it).

**How it fits:** Call it before [`czt`](#czt) or [`czt_u`](#czt_u). It matches [`convolve_scratch_len`](#convolve_scratch_len).

### czt
**Sources:** method in [docs/methods/products.md](../methods/products.md#czt); Chirp Z-transform (<https://en.wikipedia.org/wiki/Chirp_Z-transform>) (not read); Bluestein, 1970, title not recorded: PROVENANCE.md names only the author and the year (not read). Status: in the gap list: the low part of 2 pi is a stored number that no read work gives.

**In plain words:** Computes the spectrum of a list at frequencies that you choose: any start and any spacing. Use it to zoom in on a narrow band, or to find a spectral peak with a fine grid.

**Inputs:** `x`: non-empty slice of [`ComplexDouble`](#complexdouble), all finite. `start` (`f64`, cycles per sample): the first frequency; finite. `step` (`f64`, cycles per sample): the spacing; finite. `out`: one slot for each output wanted; not empty. `scratch`: at least [`czt_scratch_len`](#czt_scratch_len)`(x.len(), out.len())` items.

**Result:** `out[k] = sum_j x[j] e^(-2 pi i j (start + k step))`. With `start` equal to 0 and `step` equal to `1 / n`, it is the forward [`fft`](#fft). The error is about `2^-95` of the sum of the sizes of `x`.

**It fails when:** `Error::InvalidInput` named `x` when it is empty or not finite, named `start` or `step` when it is not finite, named `out` when it is empty. `Error::Length` named `scratch` when it is short. `Error::Overflow` for a huge length. On an error `out` is unchanged.

**Method:** [Bluestein's identity](https://en.wikipedia.org/wiki/Chirp_Z-transform): `j k = (j^2 + k^2 - (k - j)^2) / 2`, so one convolution with a chirp does the work.

**More detail:** The transform sums the samples against waves at the frequencies `start + k step`. It need not use the usual grid. The identity turns the sum into a convolution, which the library does with a power-of-2 transform. A large `k^2` makes the phase large, so the code reduces `step * k^2 / 2` modulo one cycle in double-double before it takes the cosine and sine. That keeps all the digits for long lists.

**How it fits:** For the usual grid use [`fft`](#fft). [`czt_u`](#czt_u) adds variances. [`convolve`](#convolve) does the same inner work. [`czt_scratch_len`](#czt_scratch_len) gives the buffer size.

### czt_u
**Sources:** same method as `czt`. Status: in the gap list: same as czt, which is incomplete.

**In plain words:** The same as [`czt`](#czt), with the uncertainty of each output.

**Inputs:** As `czt`, and `std_dev`: a slice of `[re, im]` pairs, one for each sample or one for all; each value is finite and not negative. `variance`: a slice of the length of `out`.

**Result:** `out` has the same bits as `czt`. `variance[k]` is a [`ComplexVariance`](#complexvariance). The errors of the samples are independent.

**It fails when:** As `czt`, and `Error::InvalidInput` or `Error::Length` named `std_dev` for a bad `std_dev`, `Error::Length` named `variance` for a wrong length.

**Method:** Exact propagation of uncertainty for a linear transform, with one more chirp z-transform at twice `start` and twice `step`.

**More detail:** The square of the kernel `e^(-2 pi i j f)` is the kernel at twice the frequency. So one more chirp z-transform of `p - q` at twice `start` and twice `step` gives all the variances. The formulas are the same as for [`fft_u`](#fft_u): `var Re y = sum(p + q) / 2 + Re P / 2`, `var Im y = sum(p + q) / 2 - Re P / 2`, `cov = Im P / 2`.

**How it fits:** Use [`czt`](#czt) when you do not need variances. [`fft_u`](#fft_u) is the same for the usual grid.

## Deconvolution

### deconvolve_scratch_len
**Sources:** method in [docs/methods/unfold.md](../methods/unfold.md#deconvolve_scratch_len). Status: complete.

**In plain words:** Tells how long the `scratch` buffer must be for [`deconvolve`](#deconvolve) or [`deconvolve_u`](#deconvolve_u).

**Inputs:** `n` (`usize`): the number of samples; it must not be 0.

**Result:** The number of [`ComplexDouble`](#complexdouble) items of `scratch`: `4n + fft_scratch_len(n)`.

**It fails when:** `Error::InvalidInput` named `n` when `n` is 0. `Error::Overflow` for a huge length.

**Method:** Four lists of `n` items plus the scratch of [`fft_scratch_len`](#fft_scratch_len).

**More detail:** The four lists hold the two spectra and two working lists. The result for `n = 8` is at least 32 (the doc test checks it). A longer buffer is allowed.

**How it fits:** Call it before [`deconvolve`](#deconvolve) or [`deconvolve_u`](#deconvolve_u). [`fft_scratch_len`](#fft_scratch_len) is its building block.

### deconvolve
**Sources:** method in [docs/methods/unfold.md](../methods/unfold.md#deconvolve); Deconvolution (<https://en.wikipedia.org/wiki/Deconvolution>) (not read); Condition number (<https://en.wikipedia.org/wiki/Condition_number>) (not read). Status: complete.

**In plain words:** Undoes a smearing that a known filter caused. You give the smeared list `y` and the filter `h`, and you get the original list back. It also tells you how much the noise in your data will grow.

**Inputs:** `y`: the smeared data, non-empty slice of [`DoubleDouble`](#doubledouble), all finite. `h`: the filter, same length as `y`, all finite. `out`: same length as `y`. `scratch`: at least [`deconvolve_scratch_len`](#deconvolve_scratch_len)`(y.len())` items.

**Result:** `out` holds the list `x` with `y[k] = sum over i of h[(k - i) mod n] * x[i]`. The function returns an `f64`: the largest over the smallest spectral size of `h`. The error of `out` is below `2^-100` times this number times the size of the data.

**It fails when:** `Error::InvalidInput` named `y` or `h` when it is empty or not finite, and named `h` when the spectrum of `h` has an exact zero. `Error::Length` named `h` or `out` when its length is not that of `y`, and named `scratch` when it is too short. `Error::Overflow` for a huge length or a result that is not finite. On an error `out` is unchanged.

**Method:** Divide the spectrum of `y` by the spectrum of `h`, then transform back.

**More detail:** A [circular convolution](https://en.wikipedia.org/wiki/Circular_convolution) becomes a product of spectra, so [deconvolution](https://en.wikipedia.org/wiki/Deconvolution) is a division of spectra. The division is exact for exact data. If the spectrum of `h` is very small at some frequency, the noise at that frequency grows by the same factor. The returned number measures this, like a [condition number](https://en.wikipedia.org/wiki/Condition_number). More digits do not help against noise in the data, but they do help when the data are exact and the ratio is huge. The example `examples/unfolding.rs` smears a 64-sample histogram with a Gaussian filter and gets a ratio of about `4.2e16`; its largest error is about `2.2e-16`. The example text says an `f64` cannot recover it.

**How it fits:** It calls [`fft`](#fft) three times. [`deconvolve_u`](#deconvolve_u) adds variances. [`convolve`](#convolve) is the forward job (but linear, not circular). [`deconvolve_scratch_len`](#deconvolve_scratch_len) gives the buffer size.

### deconvolve_u
**Sources:** same method as `deconvolve`. Status: complete.

**In plain words:** The same as [`deconvolve`](#deconvolve), with the uncertainty of each output. Use it when your smeared data are measurements.

**Inputs:** As `deconvolve`, and `std_dev`: one standard uncertainty for each sample of `y`, or one for all; finite and not negative. `variance`: a slice of the length of `y`. The filter `h` has no uncertainty.

**Result:** `out` has the same bits as `deconvolve` gives. `variance[k]` is the variance of `out[k]`. The function returns the same ratio as `deconvolve`.

**It fails when:** As `deconvolve`, and `Error::InvalidInput` or `Error::Length` named `std_dev` for a bad list, `Error::Length` named `variance` for a wrong length.

**Method:** Exact propagation of uncertainty for a linear map, through the inverse kernel.

**More detail:** The map from `y` to `x` is linear, with a circular kernel `g` that is the inverse transform of `1 / H`, where `H` is the spectrum of `h`. The errors of the samples are independent, so `var x[k]` is the sum over `j` of `(g[(k - j) mod n] * std_dev[j])^2`. The library computes it as one circular convolution of `g^2` with the variances of `y`. In the doc test, `h = [1, 0]` is the identity and `std_dev = 0.5`, so each variance is 0.25.

**How it fits:** Use [`deconvolve`](#deconvolve) when you do not need variances. [`convolve_u`](#convolve_u) is the matching function for the forward job.

## Errors

### Error

**In plain words:** Says why a function gave no result. Every function that can fail returns `Result<_, Error>`.

**Inputs:** Four cases. `InvalidInput { name, reason }`: an argument breaks an input rule. `Length { name, expected, found }`: a slice has the wrong length. `Overflow { function }`: a result, or an exact intermediate value, does not fit. `Write`: a writer that the caller gave reported an error.

**Result:** A value that prints as `name: reason` or `name: length found, expected expected`.

**It fails when:** It is the error; it has no checks.

**Method:** An enum with the trait `core::error::Error` and `Display`. It is `non_exhaustive`: new cases may come.

**More detail:** `name` is the name of the argument in the signature, such as `x`, `std_dev` or `scratch`. For `Length`, `expected` is the smallest correct length. No function panics for any input. A function that returns an error leaves `out` unchanged where that costs nothing.

**How it fits:** Every function in [Fourier transforms](#fft), [convolution](#convolve), [CZT](#czt) and [deconvolution](#deconvolve) returns it. The case `Write` is not used by these functions.


## Coverage by language

Each language folder has each function of the C header, except the lines of the table in
[`docs/language-coverage.md`](../language-coverage.md). `tools/check_language_functions.py`
checks this in the gate. Today the exceptions are these:

- Ada has the arithmetic as the operators `+`, `-`, `*` and `/`, and `New_Double` for `new`. It has no polar uncertainty.
- Java names `new` as `create`.
- Perl has the list transforms only. It has no scalar arithmetic, no `is_finite` and no polar uncertainty.
- Excel and the XLL have no double-double value, because a cell holds one `f64`. They have no polar uncertainty.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
