# Methods of `unfold`

Each section tells what the code of `src/unfold.rs` does. The register is `docs/bibliography/functions.toml`.

## deconvolve_scratch_len

**What it calculates.** The scratch length for `deconvolve` and `deconvolve_u`, for `n` samples.

**Equation.** `4 n + fft_scratch_len(n)`.

**Steps in the code.** Return an error for `n = 0`. Compute the sum with checked arithmetic.

**Range and errors.** `Error::InvalidInput` named `n` when it is 0. `Error::Overflow` when a checked operation overflows.

**Definition.** `deconvolve` splits the scratch into four lists of `n` items and the rest for `fft`; the length is the sum of these parts.

## deconvolve

**What it calculates.** The list `x` with `y[k] = sum_i h[(k - i) mod n] x[i]` (a circular convolution), and the number `big / small`, the largest over the smallest size of the spectrum of `h`.

**Equation.** `X_j = Y_j / H_j`, then `x` is the inverse transform of `X`.

**Steps in the code.**

1. Check that `y` and `h` are not empty and are finite, that `h` and `out` have the length of `y`, and the scratch.
2. Transform `y` (forward) into `Y`, and `h` (forward) into `H`.
3. For each `H_j` find its size `hypot(Re, Im)` from the high parts as `f64`. Return `Error::InvalidInput` named `h` when a size is 0. Keep the largest (`big`) and the smallest (`small`).
4. Divide each `Y_j` by `H_j` with the complex quotient `(a conj(b)) / |b|^2`.
5. Transform the quotients with `fft` (inverse, which divides by `n`). Return `Error::Overflow` when a real part is not finite.
6. Store the real parts in `out` and return `big / small`.

**Range and errors.** `Error::InvalidInput`, `Error::Length`, `Error::Overflow` as the doc comment tells. On an error `out` is unchanged. The spec states an error of `out` below `2^-100` times the returned number times the size of the data; the tests check it and this section does not derive it.

**Derivation.** Start from the circular convolution `y_k = sum_i h_((k-i) mod n) x_i` and the transform `T(u)_j = sum_k u_k w^(j k)`, `w = e^(-2 pi i / n)`. By the convolution step of `convolve` (the same proof with `L = n`), `T(y)_j = T(h)_j T(x)_j`. When no `T(h)_j` is 0, `T(x)_j = T(y)_j / T(h)_j`, and the inverse transform (see `irfft`) gives `x`. A spectral value of `h` that is small makes `1 / H_j` large, so an error `d` in `Y_j` becomes `d / H_j` in `X_j`. The worst ratio between two components is `big / small`; the function returns it as a measure of this growth. The claim that the noise grows by about this factor is a statement of the spec and is not derived.

**Variances (`deconvolve_u`).** The solution is linear in `y`: `x_k = sum_j g_((k-j) mod n) y_j`, where `g` is the inverse transform of `1 / H`. With independent errors `std_dev_j`, `var x_k = sum_j (g_((k-j) mod n) std_dev_j)^2`. Here `h` has no uncertainty.
