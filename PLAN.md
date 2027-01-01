# PLAN: ricemath-xprec-fft

Status: seeded. The seed holds the error type, type `DoubleDouble` with `+`, `-`, `*` and `/`, the fixtures of every planned function and
the gate. The other functions come row by row. The crate and the Python package are published as 0.1.0.

Fourier transform, convolution, chirp z-transform and deconvolution with about 32 decimal digits, in pairs of f64 numbers, for work where f64 loses all digits. With uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Functions

- `double`: DoubleDouble { new, hi, lo, is_finite, From<f64>, + - * / } (seed)
- `turn`: DoubleDouble::sqrt(self), unit(k: u64, n: u64) -> ComplexDouble (cos and sin of 2 pi k / n), ComplexDouble { re, im }
- `fourier`: Direction, fft_scratch_len(n), fft(x, direction, out, scratch) (the inverse has the factor 1 / n), rfft(x, out, scratch), irfft(..), fft_u, rfft_u
- `products`: convolve(a, b, out, scratch), czt(x, start, step, out, scratch), convolve_u, czt_u
- `unfold`: deconvolve(y, h, out, scratch) -> f64 (circular; the result is the largest over the smallest spectral size of h), deconvolve_u

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller.

## Limits of the scope

No arbitrary precision (mpmath serves that need) and no quad-double. Number forms apply to scalar parameters or results: `czt_f32` takes `f32` frequencies, `deconvolve_f32` returns an `f32` condition number, and `czt_ratio` takes integers and exact ratios. Sample buffers stay double-double; counts and double-double functions have no separate `_f32` or `_ratio` form. Rule note (2026-12-31): the number forms and the shared number crate (`ricemath-core`, alias `num_core`) follow AGENTS.md. The double-double constants of `ricemath-expmath` are not used: no library depends on another. Each library has its own private FFT: no library of this family depends on another.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: `libm` for each elementary function, so results have the same bits on every platform.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Uncertainty

Uncertainty parameters (the same rule in every ricemath transform library):
- Each function `f` that takes measured samples gets a second function `f_u` in Rust, C, Go and other languages with no optional arguments. In Python, JavaScript, R, MATLAB and Perl the function `f` takes the optional argument `std_dev` (JavaScript `stdDev`) and then also returns the uncertainty of each output.
- `std_dev` holds one standard uncertainty for each sample, in the unit of the sample, or one value for all samples. Each value is finite and not negative; otherwise an input error names `std_dev`. For complex samples there is one value for the real part and one for the imaginary part. The errors of two samples are independent; the documents say so.
- For a complex output y the result is three numbers for each output: the variance of Re y, the variance of Im y, and their covariance. For a real output it is the standard uncertainty. A helper gives the standard uncertainty of the amplitude and the phase from the three numbers; at an output that is zero within its uncertainty it returns an error or a flag, not a number.
- For a linear transform y = A x these variances are exact, not an approximation: var(y_k) = sum over j of (A_kj std_dev_j)^2. Where a fast method exists (the squares of a Fourier kernel are a transform at twice the frequency), use it, and test it against the direct sum. For a function that is not linear use the first derivative, say so in the document, and test the result against a Monte Carlo run with a fixed seed.
- The value part of `f_u` has the same bits as `f`. A `std_dev` of zeros gives an uncertainty of zero.

## Conventions and measurements

Measure and report in docs/, not as a pass condition: the time against the same transform in f64 (the plan asked for at most 20 times), and the error growth with the length.

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator uses mpmath at 80 digits. Each number is two columns: hi and lo.

## Rows

1. `XPRECFFT-ROOTS-OF-UNITY`: square root, complex numbers and roots of unity in double-double
2. `XPRECFFT-FOURIER`: complex and real Fourier transforms of any length in double-double
3. `XPRECFFT-CONVOLUTION-AND-CZT`: convolution and chirp z-transform in double-double
4. `XPRECFFT-DECONVOLUTION`: deconvolution that needs more digits than f64 has
5. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
