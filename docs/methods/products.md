# Methods of `products`

Each section tells what the code of `src/products.rs` does. The register is `docs/bibliography/functions.toml`.

## convolve_scratch_len

**What it calculates.** The scratch length for `convolve` and `convolve_u`, for lists of `n` and `m` samples.

**Equation.** `len = n + m - 1`; `L` is the smallest power of 2 that is at least `len`; the result is `3 L + fft_scratch_len(L)`.

**Steps in the code.** Return an error for `n = 0` or `m = 0`. Compute `len`, `L` and the result with checked arithmetic.

**Range and errors.** `Error::InvalidInput` named `n` or `m` when it is 0. `Error::Overflow` when a checked operation overflows.

**Definition.** `conv_core` splits the scratch into three lists of `L` items (`pa`, `tmp`, `pb`) and the rest for `fft`; the length is the sum of these parts.

## czt_scratch_len

**What it calculates.** The scratch length for `czt` and `czt_u`, for `n` samples and `count` outputs.

**Equation.** `len = n + count + n - 2`, the length of the convolution that `czt` runs; then as in `convolve_scratch_len`: `3 L + fft_scratch_len(L)` with `L` the smallest power of 2 that is at least `len`.

**Steps in the code.** Return an error for `n = 0` or `count = 0`. Compute with checked arithmetic.

**Range and errors.** `Error::InvalidInput` named `n` or `count` when it is 0. `Error::Overflow` for a huge length.

**Definition.** The chirp z-transform runs one convolution of a list of `n` items with a list of `n + count - 1` items. That convolution has `2 n + count - 2` outputs.

## convolve

**What it calculates.** The linear convolution of two real lists `a` (`n` items) and `b` (`m` items).

**Equation.** `out_k = sum_i a_i b_(k-i)` for `k = 0 ... n + m - 2`, where an index outside its list gives a zero term.

**Steps in the code.**

1. Check that `a` and `b` are not empty and are finite, that `out` has `n + m - 1` items and that `scratch` is long enough.
2. Let `L` be the smallest power of 2 that is at least `n + m - 1`. Copy `a` and `b` into complex lists of `L` items, padded with zeros.
3. Transform the two lists with `fft` (forward). Multiply the two spectra item by item.
4. Transform the product with `fft` (inverse, which divides by `L`).
5. Store the real parts of the first `n + m - 1` items in `out`.

**Range and errors.** `Error::InvalidInput` named `a` or `b`; `Error::Length` named `out` or `scratch`; `Error::Overflow` for a huge length or a value that is not finite. On an error `out` is unchanged. The spec states an error below `2^-100` of the product of the sums of the sizes of `a` and `b`; the tests check it and this section does not derive it.

**Derivation.** Start from the definition `y_j = sum_k u_k w^(j k)` of the transform of length `L`, with `w = e^(-2 pi i / L)`, and from the circular convolution `c_k = sum_i u_i v_((k-i) mod L)`.
First, the circular convolution of the padded lists equals the linear one. A term `u_i v_((k-i) mod L)` with `i < n` and `k < n + m - 1 <= L` has `k - i > -n`. When `k - i < 0`, the index is `k - i + L >= L - n + 1 >= m` because `L >= n + m - 1`. That item of `v` is a padding zero, so the wrapped terms are 0.
Second, the transform of `c` is the product of the transforms. `sum_k c_k w^(j k) = sum_i u_i sum_k v_((k-i) mod L) w^(j k)`. Put `l = (k - i) mod L`. Since `w^L = 1`, `w^(j k) = w^(j i) w^(j l)`, and `l` runs over all residues once. So the sum is `(sum_i u_i w^(j i)) (sum_l v_l w^(j l))`.
Third, the inverse transform (see `irfft`) recovers `c` from its transform. The code takes the real part because `a` and `b` are real.

**Variances (`convolve_u`).** With independent errors, `var(A B) = sa^2 b^2 + a^2 sb^2 + sa^2 sb^2` for a product of independent values with means `a`, `b` and standard deviations `sa`, `sb`. Each output is a sum of such products for different `i`, which are independent, so the variances add: `var = conv(sa^2, b^2) + conv(a^2, sb^2) + conv(sa^2, sb^2)`. The code runs three more convolutions of this form.

## czt

**What it calculates.** The chirp z-transform: the spectrum of `n` complex samples at `count` frequencies on an arithmetic grid.

**Equation.** `out_k = sum_j x_j e^(-2 pi i j (start + k step))` for `k = 0 ... count - 1`. `start` and `step` are in cycles per sample.

**Steps in the code.**

1. Check `x` (not empty, finite), `start` and `step` (finite), `out` (not empty) and the scratch.
2. Define `chirp(m) = e^(-pi i step m^2)` and `shift(j) = e^(-2 pi i j start)`. Each is `expi(t) = e^(2 pi i t)` with a phase `t` in cycles, computed as in step 5.
3. Build `a_j = x_j shift(j) chirp(j)` for `j < n` and `b_t = conj(chirp(|t - (n - 1)|))` for `t < n + count - 1`.
4. Convolve `a` and `b` (the same core as `convolve`, with complex lists). Then `out_k = chirp(k) * conv_(k+n-1)`.
5. `expi(t)`: reduce `t` to `r` in `[0, 1)` in double-double. Take the first 30 bits of `r` as the table index `i`. Take `unit(i, 2^30)` as the base. Put `z = (r - i / 2^30) 2 pi` (below `2^-30` times `2 pi`). Sum the Taylor series of cosine and sine of `z` with 8 terms in each. Multiply the base by `cos z + i sin z`.

**Range and errors.** `Error::InvalidInput` named `x`, `start`, `step` or `out`; `Error::Length` named `scratch`; `Error::Overflow` for a huge length. On an error `out` is unchanged. The spec states an error of about `2^-95` of the sum of the sizes of `x`.

**Derivation of the identity.** Start from `j k step = (j^2 + k^2 - (k - j)^2) step / 2`, which holds because `(k - j)^2 = k^2 - 2 j k + j^2`. Then `e^(-2 pi i j k step) = e^(-pi i step j^2) e^(-pi i step k^2) e^(pi i step (k-j)^2)`. So `out_k = chirp(k) sum_j [x_j shift(j) chirp(j)] conj(chirp(k - j))`, and the sum is a convolution at the index `k + n - 1` of `a` with `b`, where `b` at the index `t` holds `conj(chirp(|t - (n - 1)|))`, because `chirp` depends on the square of its argument.

**Variances (`czt_u`).** The code sums `sr_j^2 + si_j^2` into `s`. It runs `czt` on `sr_j^2 - si_j^2` with `2 start` and `2 step` to get `P`. Then `var Re = (s + Re P) / 2`, `var Im = (s - Re P) / 2` and `cov = Im P / 2`. The formula is the one of the spec; it is not derived here.

**Source.** The constants: the low part of `2 pi` (`2.4492935982947064e-16`) is a stored number. No work that was read gives it, so the function stays in the gap list.
