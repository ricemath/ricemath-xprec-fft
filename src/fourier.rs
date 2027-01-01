//! Complex and real Fourier transforms of any length in double-double.
//!
//! The forward transform is `y_k = sum_j x_j e^(-2 pi i j k / n)`. The inverse has the sign `+` and
//! the factor `1 / n`. A length with only the factors 2, 3 and 5 runs a Stockham transform with
//! radix 2, 3 and 5 steps. Any other length runs Bluestein's method on a power of 2.
//!
//! The `_u` functions also give the variances of the outputs. The errors of the samples are
//! independent. The variances are exact for the linear transform: with `p` and `q` the variances of
//! the real and the imaginary part, `var Re y_k = sum(p + q) / 2 + Re P(2k) / 2`,
//! `var Im y_k = sum(p + q) / 2 - Re P(2k) / 2` and `cov = Im P(2k) / 2`, where `P` is the
//! transform of `p - q` in the same direction.

use crate::turn::fill_roots;
use crate::{ComplexDouble, DoubleDouble, Error, unit};

/// The sign of the exponent of a transform. It tells a transform to go forward (samples to
/// frequencies) or backward (frequencies to samples).
///
/// # How it fits
///
/// [`fft`] and [`fft_u`] take it as an argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// The sign is `-`, with no factor.
    Forward,
    /// The sign is `+`, with the factor `1 / n`.
    Inverse,
}

/// The scatter of one complex output: the variances of its real and imaginary parts, and their
/// [covariance](https://en.wikipedia.org/wiki/Covariance).
///
/// # How it fits
///
/// [`fft_u`], [`rfft_u`] and [`czt_u`](crate::czt_u) fill it. The functions with a real output
/// give one `f64` variance instead.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComplexVariance {
    /// The variance of the real part.
    pub re: f64,
    /// The variance of the imaginary part.
    pub im: f64,
    /// The covariance of the two parts.
    pub cov: f64,
}

const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

fn rd(s: &[ComplexDouble], i: usize) -> ComplexDouble {
    s.get(i).copied().unwrap_or(ZERO)
}

fn wr(s: &mut [ComplexDouble], i: usize, v: ComplexDouble) {
    if let Some(slot) = s.get_mut(i) {
        *slot = v;
    }
}

fn cadd(a: ComplexDouble, b: ComplexDouble) -> ComplexDouble {
    ComplexDouble {
        re: a.re + b.re,
        im: a.im + b.im,
    }
}

fn cmul(a: ComplexDouble, b: ComplexDouble) -> ComplexDouble {
    ComplexDouble {
        re: a.re * b.re - a.im * b.im,
        im: a.re * b.im + a.im * b.re,
    }
}

fn conj(a: ComplexDouble) -> ComplexDouble {
    ComplexDouble {
        re: a.re,
        im: -a.im,
    }
}

fn real(v: DoubleDouble) -> ComplexDouble {
    ComplexDouble {
        re: v,
        im: DoubleDouble::ZERO,
    }
}

fn from_usize(v: usize) -> DoubleDouble {
    let v = u64::try_from(v).unwrap_or(u64::MAX);
    DoubleDouble::from(f64::from(u32::try_from(v >> 32).unwrap_or(0)))
        * DoubleDouble::from(4_294_967_296.0)
        + DoubleDouble::from(f64::from(u32::try_from(v & 0xffff_ffff).unwrap_or(0)))
}

fn is_smooth(mut n: usize) -> bool {
    for r in [2, 3, 5] {
        while n % r == 0 {
            n /= r;
        }
    }
    n == 1
}

/// The power of 2 for Bluestein's method of length `n`.
fn bluestein_size(n: usize) -> Option<usize> {
    n.checked_mul(2)?
        .checked_sub(1)?
        .checked_next_power_of_two()
}

/// The length of the transform part of the scratch.
fn base_len(n: usize) -> Option<usize> {
    if is_smooth(n) {
        n.checked_mul(2)
    } else {
        bluestein_size(n)?.checked_mul(4)
    }
}

/// Tells how long the `scratch` buffer must be for a transform of `n` samples. Call it before
/// [`fft`], [`rfft`], [`irfft`], [`fft_u`] or [`rfft_u`].
///
/// No _f32 form: buffer length uses counts only.
///
/// The length is the same for `fft`, `rfft`, `irfft`, `fft_u` and `rfft_u`. For `n` equal to 0 it
/// is 0.
///
/// # How it fits
///
/// Allocate `scratch` with this length for the transform functions of this module.
/// [`convolve_scratch_len`](crate::convolve_scratch_len) is the same idea for convolution.
///
/// # Errors
/// `Error::Overflow` when the length does not fit in `usize`.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::fft_scratch_len;
/// assert!(fft_scratch_len(8).unwrap() >= 8);
/// assert!(fft_scratch_len(usize::MAX).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/fourier.md`, section `fft_scratch_len`.
/// - Status: complete.
pub fn fft_scratch_len(n: usize) -> Result<usize, Error> {
    let overflow = Error::Overflow {
        function: "fft_scratch_len",
    };
    if n == 0 {
        return Ok(0);
    }
    let base = base_len(n).ok_or(overflow)?;
    base.checked_add(n.checked_mul(2).ok_or(overflow)?)
        .ok_or(overflow)
}

/// Fills `tw` with `e^(2 pi i k / n)`.
fn fill_table(tw: &mut [ComplexDouble]) {
    fill_roots(tw);
}

/// The in-place Stockham transform of `data`, with the table `tw` of the same length.
fn stockham(
    data: &mut [ComplexDouble],
    work: &mut [ComplexDouble],
    tw: &[ComplexDouble],
    inverse: bool,
) {
    let big = data.len();
    let at = |k: usize| {
        let k = k % big;
        if inverse {
            rd(tw, k)
        } else {
            rd(tw, (big - k) % big)
        }
    };
    let mut n = big;
    let mut s = 1;
    let mut in_data = true;
    while n > 1 {
        let r = [5, 3, 2]
            .into_iter()
            .find(|r| n % r == 0)
            .unwrap_or(n.min(5));
        let m = n / r;
        let (src, dst): (&[ComplexDouble], &mut [ComplexDouble]) = if in_data {
            (&*data, &mut *work)
        } else {
            (&*work, &mut *data)
        };
        for p in 0..m {
            for q in 0..s {
                let mut v = [ZERO; 5];
                for (i, slot) in v.iter_mut().enumerate().take(r) {
                    *slot = rd(src, q + s * (p + m * i));
                }
                for j in 0..r {
                    let mut acc = ZERO;
                    for (i, &x) in v.iter().enumerate().take(r) {
                        acc = cadd(acc, cmul(x, at(big / r * (i * j % r))));
                    }
                    let t = cmul(acc, at(big / n * p * j));
                    wr(dst, q + s * (r * p + j), t);
                }
            }
        }
        n = m;
        s *= r;
        in_data = !in_data;
    }
    if !in_data {
        for (d, w) in data.iter_mut().zip(work.iter()) {
            *d = *w;
        }
    }
}

/// The unscaled transform of `x` into `out`, for equal lengths and a long enough scratch.
fn transform(
    x: &[ComplexDouble],
    inverse: bool,
    out: &mut [ComplexDouble],
    scratch: &mut [ComplexDouble],
) {
    let n = x.len();
    if is_smooth(n) {
        for (o, v) in out.iter_mut().zip(x) {
            *o = *v;
        }
        let (work, rest) = scratch.split_at_mut_checked(n).unwrap_or_default();
        let tw = rest.get_mut(..n).unwrap_or_default();
        fill_table(tw);
        stockham(out, work, tw, inverse);
        return;
    }
    let m = bluestein_size(n).unwrap_or(0);
    let Some((a, rest)) = scratch.split_at_mut_checked(m) else {
        return;
    };
    let Some((b, rest)) = rest.split_at_mut_checked(m) else {
        return;
    };
    let Some((work, rest)) = rest.split_at_mut_checked(m) else {
        return;
    };
    let tw = rest.get_mut(..m).unwrap_or_default();
    fill_table(tw);
    // The chirp c_k = e^(sign pi i k^2 / n) goes in `out`.
    let n2 = 2 * u128::try_from(n).unwrap_or(1);
    for (k, slot) in (0_u128..).zip(out.iter_mut()) {
        let k2 = u64::try_from((k * k) % n2).unwrap_or(0);
        let c = unit(k2, u64::try_from(n2).unwrap_or(1)).unwrap_or(ZERO);
        *slot = if inverse { c } else { conj(c) };
    }
    a.fill(ZERO);
    b.fill(ZERO);
    for (j, (&xj, &cj)) in x.iter().zip(out.iter()).enumerate() {
        wr(a, j, cmul(xj, cj));
        wr(b, j, conj(cj));
        if j > 0 {
            wr(b, m - j, conj(cj));
        }
    }
    stockham(a, work, tw, false);
    stockham(b, work, tw, false);
    for (u, &v) in a.iter_mut().zip(b.iter()) {
        *u = cmul(*u, v);
    }
    stockham(a, work, tw, true);
    let scale = DoubleDouble::ONE / from_usize(m);
    for (k, slot) in out.iter_mut().enumerate() {
        let v = cmul(rd(a, k), *slot);
        *slot = ComplexDouble {
            re: v.re * scale,
            im: v.im * scale,
        };
    }
}

fn check_len(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found == expected {
        Ok(())
    } else {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    }
}

fn check_scratch(n: usize, scratch: &[ComplexDouble]) -> Result<(), Error> {
    let need = fft_scratch_len(n)?;
    if scratch.len() < need {
        return Err(Error::Length {
            name: "scratch",
            expected: need,
            found: scratch.len(),
        });
    }
    Ok(())
}

fn check_finite(name: &'static str, x: &[ComplexDouble]) -> Result<(), Error> {
    if x.is_empty() {
        return Err(Error::InvalidInput {
            name,
            reason: "must not be empty",
        });
    }
    if x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

fn check_real(name: &'static str, x: &[DoubleDouble]) -> Result<(), Error> {
    if x.is_empty() {
        return Err(Error::InvalidInput {
            name,
            reason: "must not be empty",
        });
    }
    if x.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

fn scale_all(out: &mut [ComplexDouble], n: usize) {
    let f = DoubleDouble::ONE / from_usize(n);
    for v in out.iter_mut() {
        *v = ComplexDouble {
            re: v.re * f,
            im: v.im * f,
        };
    }
}

/// Turns a list of complex samples into the list of its frequencies, or back. Use it when you need
/// the [spectrum](https://en.wikipedia.org/wiki/Frequency_spectrum) of a signal with about 32
/// digits.
///
/// No _f32 form: the generator does not convert `ComplexDouble` sample buffers.
///
/// The inverse has the factor `1 / n`. The error is below `2^-95` of the sum of the sizes of `x`.
/// `out` has the length of `x`; `scratch` has at least `fft_scratch_len(x.len())` items.
///
/// # How it fits
///
/// For real samples use [`rfft`]; its output is half as long. [`fft_u`] adds variances.
/// [`convolve`](crate::convolve) and [`deconvolve`](crate::deconvolve) call this function inside.
/// To transform at chosen frequencies use [`czt`](crate::czt). The method is the
/// [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform), with
/// [Bluestein's algorithm](https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm) for the
/// lengths that have other factors than 2, 3 and 5.
///
/// # Errors
/// `Error::InvalidInput` named `x` when `x` is empty or not finite. `Error::Length` named `out`
/// or `scratch` when a buffer has the wrong length. `Error::Overflow` for a huge length or a
/// non-finite computed result. On an error `out` is unchanged.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, Direction, fft, fft_scratch_len};
/// let one = ComplexDouble { re: DoubleDouble::ONE, im: DoubleDouble::ZERO };
/// let x = [one, one, one];
/// let mut out = x;
/// let mut scratch = vec![one; fft_scratch_len(3).unwrap()];
/// fft(&x, Direction::Forward, &mut out, &mut scratch).unwrap();
/// assert!((out[0].re.hi() - 3.0).abs() < 1e-30 && out[1].re.hi().abs() < 1e-30);
/// assert!(fft(&x, Direction::Forward, &mut out[..2], &mut scratch).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/fourier.md`, section `fft`.
/// - Fast Fourier transform (<https://en.wikipedia.org/wiki/Fast_Fourier_transform>): algorithm, no locator yet; not read.
/// - Bluestein's FFT algorithm (<https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm>): algorithm, no locator yet; not read.
/// - Bluestein, 1970, title not recorded: PROVENANCE.md names only the author and the year: algorithm, no locator yet; not read.
/// - Status: in the gap list: no work was read; the algorithms (Stockham, Bluestein) are not derived.
pub fn fft(
    x: &[ComplexDouble],
    direction: Direction,
    out: &mut [ComplexDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    check_finite("x", x)?;
    check_len("out", out.len(), x.len())?;
    check_scratch(x.len(), scratch)?;
    let inverse = direction == Direction::Inverse;
    let (result, work) = scratch.split_at_mut_checked(x.len()).unwrap_or_default();
    transform(x, inverse, result, work);
    if inverse {
        scale_all(result, x.len());
    }
    if result
        .iter()
        .any(|v| !v.re.is_finite() || !v.im.is_finite())
    {
        return Err(Error::Overflow { function: "fft" });
    }
    out.copy_from_slice(result);
    Ok(())
}

/// The checked work of `rfft`.
fn real_spectrum(
    x: &[DoubleDouble],
    out: &mut [ComplexDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let n = x.len();
    let Some((input, rest)) = scratch.split_at_mut_checked(n) else {
        return Ok(());
    };
    let Some((full, rest)) = rest.split_at_mut_checked(n) else {
        return Ok(());
    };
    for (slot, &v) in input.iter_mut().zip(x) {
        *slot = real(v);
    }
    transform(input, false, full, rest);
    if full.iter().any(|v| !v.re.is_finite() || !v.im.is_finite()) {
        return Err(Error::Overflow { function: "rfft" });
    }
    for (slot, &v) in out.iter_mut().zip(full.iter()) {
        *slot = v;
    }
    Ok(())
}

/// The Fourier transform of real samples. It gives the first half of the spectrum, because the
/// second half repeats it: the outputs `0` to `n / 2` of the forward transform.
///
/// No _f32 form: the generator does not convert `DoubleDouble` sample buffers.
///
/// `out` has `x.len() / 2 + 1` items; `scratch` has at least `fft_scratch_len(x.len())` items.
///
/// # How it fits
///
/// [`irfft`] is its inverse. [`rfft_u`] adds variances. For complex samples use [`fft`]. The
/// symmetry that it uses is the
/// [complex conjugate](https://en.wikipedia.org/wiki/Complex_conjugate) of output `n - k` equal to
/// output `k`.
///
/// # Errors
/// As `fft`; the name of the sample argument is `x`.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, fft_scratch_len, rfft};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let x = [DoubleDouble::ONE; 4];
/// let mut out = [z; 3];
/// let mut scratch = vec![z; fft_scratch_len(4).unwrap()];
/// rfft(&x, &mut out, &mut scratch).unwrap();
/// assert!((out[0].re.hi() - 4.0).abs() < 1e-30);
/// ```
///
/// # References
///
/// - Method: `docs/methods/fourier.md`, section `rfft`.
/// - Complex conjugate (<https://en.wikipedia.org/wiki/Complex_conjugate>): see-also, no locator yet; not read.
/// - Status: complete.
pub fn rfft(
    x: &[DoubleDouble],
    out: &mut [ComplexDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    check_real("x", x)?;
    let n = x.len();
    check_len("out", out.len(), n / 2 + 1)?;
    check_scratch(n, scratch)?;
    real_spectrum(x, out, scratch)?;
    Ok(())
}

/// Goes back from the half spectrum of [`rfft`] to the real samples: `x` has `out.len() / 2 + 1`
/// items and `out` has the number of samples.
///
/// No _f32 form: the generator does not convert complex and double-double buffers.
///
/// The imaginary parts of `x[0]` and, for an even length, of the last item are ignored. The
/// factor `1 / n` is included.
///
/// # How it fits
///
/// It undoes [`rfft`]. For complex data use [`fft`] with [`Direction::Inverse`].
///
/// # Errors
/// `Error::InvalidInput` named `out` when `out` is empty; `x` when it is not finite;
/// `Error::Length` named `x` or `scratch` for a wrong length.
/// These input checks leave `out` unchanged. If the internal inverse transform
/// overflows, it returns `Error::Overflow` before copying results into `out`.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, fft_scratch_len, irfft, rfft};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let x = [DoubleDouble::from(1.0), DoubleDouble::from(2.0), DoubleDouble::from(5.0)];
/// let mut spec = [z; 2];
/// let mut scratch = vec![z; fft_scratch_len(3).unwrap()];
/// rfft(&x, &mut spec, &mut scratch).unwrap();
/// let mut back = [DoubleDouble::ZERO; 3];
/// irfft(&spec, &mut back, &mut scratch).unwrap();
/// assert!((back[2].hi() - 5.0).abs() < 1e-30);
/// ```
///
/// # References
///
/// - Method: `docs/methods/fourier.md`, section `irfft`.
/// - Complex conjugate (<https://en.wikipedia.org/wiki/Complex_conjugate>): see-also, no locator yet; not read.
/// - Status: complete.
pub fn irfft(
    x: &[ComplexDouble],
    out: &mut [DoubleDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let n = out.len();
    if n == 0 {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "must not be empty",
        });
    }
    check_len("x", x.len(), n / 2 + 1)?;
    check_finite("x", x)?;
    check_scratch(n, scratch)?;
    let Some((input, rest)) = scratch.split_at_mut_checked(n) else {
        return Ok(());
    };
    let Some((full, rest)) = rest.split_at_mut_checked(n) else {
        return Ok(());
    };
    for k in 0..n {
        let v = if k <= n / 2 {
            rd(x, k)
        } else {
            conj(rd(x, n - k))
        };
        let v = if k == 0 || 2 * k == n { real(v.re) } else { v };
        wr(input, k, v);
    }
    transform(input, true, full, rest);
    let f = DoubleDouble::ONE / from_usize(n);
    if full.iter().any(|v| !(v.re * f).is_finite()) {
        return Err(Error::Overflow { function: "irfft" });
    }
    for (slot, v) in out.iter_mut().zip(full.iter()) {
        *slot = v.re * f;
    }
    Ok(())
}

/// Checks that `std_dev` has 1 or `n` items, each finite and not negative.
fn check_std(std_dev: &[[f64; 2]], n: usize) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != n {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: std_dev.len(),
        });
    }
    if std_dev.iter().flatten().all(|s| s.is_finite() && *s >= 0.0) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "std_dev",
            reason: "must be finite and not negative",
        })
    }
}

fn std_at(std_dev: &[[f64; 2]], j: usize) -> [f64; 2] {
    std_dev
        .get(j)
        .or_else(|| std_dev.first())
        .copied()
        .unwrap_or([0.0, 0.0])
}

/// Writes the variances of the first `out.len()` outputs of `n` samples. The scratch has
/// `fft_scratch_len(n)` items.
fn variances(
    std_dev: &[[f64; 2]],
    n: usize,
    real_only: bool,
    inverse: bool,
    out: &mut [ComplexVariance],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let Some((diff, rest)) = scratch.split_at_mut_checked(n) else {
        return Ok(());
    };
    let Some((spec, rest)) = rest.split_at_mut_checked(n) else {
        return Ok(());
    };
    let mut sum = DoubleDouble::ZERO;
    for (j, slot) in diff.iter_mut().enumerate() {
        let [sr, si] = std_at(std_dev, j);
        let p = DoubleDouble::from(sr) * DoubleDouble::from(sr);
        let q = if real_only {
            DoubleDouble::ZERO
        } else {
            DoubleDouble::from(si) * DoubleDouble::from(si)
        };
        sum = sum + p + q;
        *slot = real(p - q);
    }
    transform(diff, inverse, spec, rest);
    let half = DoubleDouble::from(0.5);
    let norm = if inverse {
        DoubleDouble::ONE / (from_usize(n) * from_usize(n))
    } else {
        DoubleDouble::ONE
    };
    for (k, slot) in out.iter_mut().enumerate() {
        let pk = rd(spec, 2 * k % n);
        let f = |v: DoubleDouble| (v * half * norm).hi().max(0.0);
        *slot = ComplexVariance {
            re: f(sum + pk.re),
            im: f(sum - pk.re),
            cov: (pk.im * half * norm).hi(),
        };
        if !(slot.re.is_finite() && slot.im.is_finite() && slot.cov.is_finite()) {
            return Err(Error::Overflow {
                function: "variances",
            });
        }
    }
    Ok(())
}

/// The same as [`fft`], and it also gives the uncertainty of each output. Use it when the samples
/// are measurements with known errors.
///
/// No _f32 form: the generator does not convert `ComplexDouble` sample buffers; uncertainties use `f64`.
///
/// `std_dev` has one item `[re, im]` for each sample, or one item for all. Each value is finite
/// and not negative. The errors of the samples are independent. `variance` has the length of `x`.
/// The values in `out` have the same bits as those of `fft`. The inverse variances include the
/// factor `1 / n^2`.
///
/// # How it fits
///
/// Use [`fft`] when you do not need variances. For real samples use [`rfft_u`]. The variances are
/// the exact [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty)
/// of a linear transform. The type of a variance is [`ComplexVariance`].
///
/// # Errors
/// As `fft`, and `Error::InvalidInput` or `Error::Length` named `std_dev` for a bad `std_dev`,
/// `Error::Length` named `variance` for a wrong length.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, ComplexVariance, DoubleDouble, Direction, fft_u, fft_scratch_len};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let x = [z; 4];
/// let mut out = [z; 4];
/// let mut var = [ComplexVariance { re: 0.0, im: 0.0, cov: 0.0 }; 4];
/// let mut scratch = vec![z; fft_scratch_len(4).unwrap()];
/// fft_u(&x, Direction::Forward, &[[0.5, 0.5]], &mut out, &mut var, &mut scratch).unwrap();
/// assert!((var[1].re - 1.0).abs() < 1e-12);
/// assert!(fft_u(&x, Direction::Forward, &[[-1.0, 0.0]], &mut out, &mut var, &mut scratch).is_err());
/// ```
///
/// # References
///
/// - Same method as `fft`.
/// - Status: in the gap list: same as fft, which is incomplete.
pub fn fft_u(
    x: &[ComplexDouble],
    direction: Direction,
    std_dev: &[[f64; 2]],
    out: &mut [ComplexDouble],
    variance: &mut [ComplexVariance],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    check_finite("x", x)?;
    check_len("out", out.len(), x.len())?;
    check_len("variance", variance.len(), x.len())?;
    check_std(std_dev, x.len())?;
    check_scratch(x.len(), scratch)?;
    fft(x, direction, out, scratch)?;
    let inverse = direction == Direction::Inverse;
    variances(std_dev, x.len(), false, inverse, variance, scratch)?;
    Ok(())
}

/// The same as [`rfft`], and it also gives the uncertainty of each output.
///
/// No _f32 form: the generator does not convert `DoubleDouble` sample buffers; uncertainties use `f64`.
///
/// `std_dev` has one item `[s, 0]` for each sample, or one for all; only the first number of an
/// item counts. `variance` has `x.len() / 2 + 1` items.
///
/// # How it fits
///
/// Use [`rfft`] when you do not need variances. [`fft_u`] handles complex samples. The type of a
/// variance is [`ComplexVariance`].
///
/// # Errors
/// As `fft_u`.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, ComplexVariance, DoubleDouble, fft_scratch_len, rfft_u};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let x = [DoubleDouble::ONE; 4];
/// let mut out = [z; 3];
/// let mut var = [ComplexVariance { re: 0.0, im: 0.0, cov: 0.0 }; 3];
/// let mut scratch = vec![z; fft_scratch_len(4).unwrap()];
/// rfft_u(&x, &[[1.0, 0.0]], &mut out, &mut var, &mut scratch).unwrap();
/// assert!((var[0].re - 4.0).abs() < 1e-12 && var[0].im.abs() < 1e-12);
/// ```
///
/// # References
///
/// - Same method as `rfft`.
/// - Status: complete.
pub fn rfft_u(
    x: &[DoubleDouble],
    std_dev: &[[f64; 2]],
    out: &mut [ComplexDouble],
    variance: &mut [ComplexVariance],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    check_real("x", x)?;
    let n = x.len();
    check_len("out", out.len(), n / 2 + 1)?;
    check_len("variance", variance.len(), n / 2 + 1)?;
    check_std(std_dev, n)?;
    check_scratch(n, scratch)?;
    real_spectrum(x, out, scratch)?;
    variances(std_dev, n, true, false, variance, scratch)?;
    Ok(())
}
