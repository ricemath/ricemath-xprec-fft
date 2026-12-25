# Methods of `fourier`

Each section tells what the code of `src/fourier.rs` does. The register is `docs/bibliography/functions.toml`.

## fft_scratch_len

**What it calculates.** The number of `ComplexDouble` items that the scratch buffer of a transform of `n` samples needs.

**Equation.** For `n = 0` the length is 0. Otherwise the length is `base + 2 n`, where `base = 2 n` when `n` has no prime factor except 2, 3 and 5, and `base = 4 m` otherwise, with `m` the smallest power of 2 that is at least `2 n - 1`.

**Steps in the code.** Test `n == 0`. Test the factors 2, 3 and 5 by division. Compute `base` and the sum with checked integer arithmetic.

**Range and errors.** `Error::Overflow` when a checked operation overflows `usize`. The same length serves `fft`, `rfft`, `irfft`, `fft_u` and `rfft_u`.

**Definition.** The length is the sum of the buffers that `transform` splits from the scratch: for a smooth length `work` and `tw` (`n` items each) plus the `2 n` that `rfft`, `irfft` and the variances use for their copies; for other lengths four buffers of `m` items (`a`, `b`, `work`, `tw`) plus the same `2 n`.

## fft

**What it calculates.** The discrete Fourier transform of `n` complex samples in double-double.

**Equation.** Forward: `y_k = sum_{j=0}^{n-1} x_j e^(-2 pi i j k / n)`. Inverse: the sign is `+` and the result is multiplied by `1 / n`.

**Steps in the code.**

1. Check that `x` is not empty and is finite, that `out` has the length of `x`, and that `scratch` has at least `fft_scratch_len(n)` items.
2. When `n` has only the factors 2, 3 and 5, copy `x` to `out`, fill the table `tw` of the roots of unity (see `unit`), and run the Stockham pass:
   - `s = 1`. While `n > 1`: take the radix `r` as the first of 5, 3, 2 that divides `n`. Let `m = n / r`.
   - For each `p < m` and `q < s`, read the `r` inputs `src[q + s (p + m i)]`. For each `j < r`, sum the products of the inputs with the `r`-th roots of unity, multiply the sum by the twiddle factor `w^(p j)`, and write to `dst[q + s (r p + j)]`.
   - Swap the two buffers. Set `n = m` and `s = s r`. Stop when `n = 1`. Copy the result back when it lies in the work buffer.
3. For other lengths run Bluestein's method with `m`, the smallest power of 2 that is at least `2 n - 1`:
   - The chirp `w_k = e^(-pi i k^2 / n)` (forward) or its conjugate (inverse) comes from `unit(k^2 mod 2 n, 2 n)`.
   - Fill `a_j = x_j w_j` and `b_j = conj(w_j)` with `b_(m-j) = b_j`, and zero elsewhere.
   - Transform `a` and `b` with the Stockham pass, multiply them item by item, run the inverse Stockham pass, multiply by `1 / m` and by `w_k`.
4. For the inverse direction, multiply all outputs by `1 / n`.

**Range and errors.** `Error::InvalidInput` named `x` when it is empty or not finite. `Error::Length` named `out` or `scratch`. `Error::Overflow` for a huge length. The spec states an error below `2^-95` of the sum of the sizes of `x`; the tests check it and this section does not derive it.

**Variances (`fft_u`).** With independent errors, `p_j = sr_j^2` and `q_j = si_j^2` (the variances of the real and imaginary parts), `var Re y_k = sum(p + q) / 2 + Re P(2k) / 2`, `var Im y_k = sum(p + q) / 2 - Re P(2k) / 2` and `cov = Im P(2k) / 2`, where `P` is the transform of `p - q` in the same direction. The code takes this formula from the spec; it is not derived here.

**Source.** The two algorithms are named in the register (the works were not read). The function stays in the gap list.

## rfft

**What it calculates.** The outputs `0` to `n / 2` of the forward transform of `n` real samples.

**Equation.** `y_k = sum_j x_j e^(-2 pi i j k / n)` for `k = 0 ... n / 2`.

**Steps in the code.** Check `x` (not empty, finite), the length `n / 2 + 1` of `out` and the scratch. Copy `x` into complex numbers with zero imaginary part. Run the forward transform of `fft` into a full spectrum of `n` items. Copy the first `n / 2 + 1` items to `out`.

**Range and errors.** As `fft`; the argument is named `x`. `out` has `n / 2 + 1` items.

**Derivation.** Start from the definition of `y_k` above. For a real `x_j`, `conj(y_k) = sum_j x_j e^(+2 pi i j k / n)`. For the index `n - k`: `y_(n-k) = sum_j x_j e^(-2 pi i j (n-k) / n) = sum_j x_j e^(2 pi i j k / n) e^(-2 pi i j) = conj(y_k)`, because `e^(-2 pi i j) = 1` for whole `j`. So the outputs `0` to `n / 2` give all outputs, and the code returns them. The code does not halve the work: it runs the complex transform.

## irfft

**What it calculates.** The real samples from the first half of a spectrum.

**Equation.** `x_j = (1 / n) sum_(k=0)^(n-1) y_k e^(2 pi i j k / n)`, with `y_(n-k) = conj(y_k)`.

**Steps in the code.**

1. Check that `out` is not empty, that `x` has `n / 2 + 1` items and is finite, and the scratch.
2. Build the full spectrum: for `k <= n / 2` take `x_k`; for `k > n / 2` take `conj(x_(n-k))`. For `k = 0` and, for an even `n`, `k = n / 2`, set the imaginary part to 0.
3. Run the unscaled inverse transform (sign `+`).
4. Multiply the real part of each output by `1 / n` and store it.

**Range and errors.** `Error::InvalidInput` named `out` when it is empty, or named `x` when it is not finite. `Error::Length` named `x` or `scratch`. The imaginary parts of `x[0]` and, for an even `n`, of the last item are ignored.

**Derivation.** Start from the forward definition `y_k = sum_j x_j e^(-2 pi i j k / n)`. Then `sum_k y_k e^(2 pi i l k / n) = sum_j x_j sum_k e^(2 pi i (l - j) k / n)`. The inner sum is a geometric series with ratio `e^(2 pi i (l - j) / n)`. It is `n` for `l = j` and `0` for other `l` and `j` in `0 ... n - 1`, because the ratio is then not 1 and its `n`-th power is 1. So the sum is `n x_l`, and `x_l` is the sum divided by `n`. For a real `x`, `y_(n-k) = conj(y_k)` (see `rfft`), so the spectrum is rebuilt from its first half. Then `y_0` and, for an even `n`, `y_(n/2)` are real, which is why the code sets their imaginary parts to 0.
