//! Circular deconvolution in double-double.
//!
//! `deconvolve` finds `x` with `h * x = y`, where `*` is the circular convolution. It divides the
//! spectrum of `y` by the spectrum of `h`. The result is exact for exact data, but the spectrum of
//! `h` can be very small at some frequencies. Then the uncertainty of the data grows by the same
//! factor as the result, and more digits do not help against it. The function returns this factor:
//! the largest over the smallest spectral size of `h`.
//!
//! `deconvolve_u` also gives the variances. The map from `y` to `x` is linear, with the circular
//! kernel `g`, the inverse transform of `1 / H`. The errors of the samples are independent, so the
//! variance of `x` is the circular convolution of `g^2` with the variances of `y`. The variances
//! come from one convolution with the FFT, not from an approximation. The data `h` has no
//! uncertainty.

use crate::{ComplexDouble, Direction, DoubleDouble, Error, fft, fft_scratch_len};

const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

fn overflow(function: &'static str) -> Error {
    Error::Overflow { function }
}

fn rd(s: &[ComplexDouble], i: usize) -> ComplexDouble {
    s.get(i).copied().unwrap_or(ZERO)
}

fn real(v: DoubleDouble) -> ComplexDouble {
    ComplexDouble {
        re: v,
        im: DoubleDouble::ZERO,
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

fn check_std(std_dev: &[f64], n: usize) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != n {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: std_dev.len(),
        });
    }
    if std_dev.iter().all(|s| s.is_finite() && *s >= 0.0) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "std_dev",
            reason: "must be finite and not negative",
        })
    }
}

fn check_scratch(n: usize, scratch: &[ComplexDouble]) -> Result<(), Error> {
    let need = deconvolve_scratch_len(n)?;
    if scratch.len() < need {
        return Err(Error::Length {
            name: "scratch",
            expected: need,
            found: scratch.len(),
        });
    }
    Ok(())
}

/// The complex quotient `a / b`, for `b` not zero.
fn cdiv(a: ComplexDouble, b: ComplexDouble) -> ComplexDouble {
    let d = b.re * b.re + b.im * b.im;
    ComplexDouble {
        re: (a.re * b.re + a.im * b.im) / d,
        im: (a.im * b.re - a.re * b.im) / d,
    }
}

/// Tells how long the `scratch` buffer must be for [`deconvolve`] or [`deconvolve_u`], for `n`
/// samples.
///
/// No _f32 form: buffer length uses counts only.
///
/// # How it fits
///
/// Call it before [`deconvolve`] or [`deconvolve_u`]. [`fft_scratch_len`] is its building block.
///
/// # Errors
/// `Error::InvalidInput` named `n` when `n` is 0. `Error::Overflow` for a huge length.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::deconvolve_scratch_len;
/// assert!(deconvolve_scratch_len(8).unwrap() >= 4 * 8);
/// assert!(deconvolve_scratch_len(0).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/unfold.md`, section `deconvolve_scratch_len`.
/// - Status: complete.
pub fn deconvolve_scratch_len(n: usize) -> Result<usize, Error> {
    if n == 0 {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must not be 0",
        });
    }
    n.checked_mul(4)
        .and_then(|v| v.checked_add(fft_scratch_len(n).ok()?))
        .ok_or(overflow("deconvolve_scratch_len"))
}

/// Splits the scratch into four lists of `n` items and the rest.
fn parts(scratch: &mut [ComplexDouble], n: usize) -> Result<[&mut [ComplexDouble]; 5], Error> {
    let fail = overflow("deconvolve");
    let (a, r) = scratch.split_at_mut_checked(n).ok_or(fail)?;
    let (b, r) = r.split_at_mut_checked(n).ok_or(fail)?;
    let (c, r) = r.split_at_mut_checked(n).ok_or(fail)?;
    let (d, r) = r.split_at_mut_checked(n).ok_or(fail)?;
    Ok([a, b, c, d, r])
}

/// Computes `x` into the first list (`a`), the spectrum of `h` into the third (`c`).
fn core(
    y: &[DoubleDouble],
    h: &[DoubleDouble],
    scratch: &mut [ComplexDouble],
) -> Result<f64, Error> {
    let n = y.len();
    let [a, b, c, _, rest] = parts(scratch, n)?;
    let fail = |_| overflow("deconvolve");
    for (slot, v) in a.iter_mut().zip(y) {
        *slot = real(*v);
    }
    fft(a, Direction::Forward, b, rest).map_err(fail)?;
    for (slot, v) in a.iter_mut().zip(h) {
        *slot = real(*v);
    }
    fft(a, Direction::Forward, c, rest).map_err(fail)?;
    let mut big = 0.0_f64;
    let mut small = f64::INFINITY;
    for &s in c.iter() {
        let size = libm::hypot(s.re.hi(), s.im.hi());
        if size == 0.0 {
            return Err(Error::InvalidInput {
                name: "h",
                reason: "has an exact zero in its spectrum",
            });
        }
        big = big.max(size);
        small = small.min(size);
    }
    for (p, &s) in b.iter_mut().zip(c.iter()) {
        *p = cdiv(*p, s);
    }
    fft(b, Direction::Inverse, a, rest).map_err(fail)?;
    if !a.iter().all(|v| v.re.is_finite()) {
        return Err(overflow("deconvolve"));
    }
    Ok(big / small)
}

/// Undoes a smearing that a known filter caused. You give the smeared list `y` and the filter
/// `h`, and you get the original list in `out`. It also returns how much the noise in the data
/// will grow.
///
/// [`deconvolve_f32`] rounds the returned condition number to `f32`.
/// Sample buffers use [`DoubleDouble`].
///
/// It finds `x` with `x[i]` such that `y[k] = sum over i of h[(k - i) mod n] * x[i]`. The three
/// slices have the same length `n`, and `scratch` has at least `deconvolve_scratch_len(n)` items.
/// The function returns the largest over the smallest spectral size of `h`. The error of `out` is
/// below `2^-100` times this number times the size of the data. The uncertainty of the data grows
/// by about the same factor, and more digits do not help against it.
///
/// # How it fits
///
/// The function calls [`fft`] three times. [`deconvolve_u`] adds variances.
/// [`deconvolve_scratch_len`] gives the size of `scratch`. [`convolve`](crate::convolve) is the
/// forward job, linear instead of circular. The method divides spectra, like
/// [deconvolution](https://en.wikipedia.org/wiki/Deconvolution) in the frequency domain; the
/// returned number is like a [condition number](https://en.wikipedia.org/wiki/Condition_number).
///
/// # Errors
/// `Error::InvalidInput` named `y` or `h` when it is empty or not finite, and named `h` when the
/// spectrum of `h` has an exact zero. `Error::Length` named `h` or `out` when its length is not
/// that of `y`, and named `scratch` when it is too short. `Error::Overflow` for a huge length or
/// a result that is not finite. On an error `out` is unchanged.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, deconvolve, deconvolve_scratch_len};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let d = DoubleDouble::from;
/// let h = [d(3.0), d(1.0), d(0.0), d(1.0)];
/// let y = [d(4.0), d(4.0), d(1.0), d(1.0)];
/// let mut out = [DoubleDouble::ZERO; 4];
/// let mut scratch = vec![z; deconvolve_scratch_len(4).unwrap()];
/// let factor = deconvolve(&y, &h, &mut out, &mut scratch).unwrap();
/// assert!((out[0].hi() - 1.0).abs() < 1e-30 && (out[1].hi() - 1.0).abs() < 1e-30);
/// assert!(factor >= 1.0);
/// assert!(deconvolve(&y, &[d(1.0); 4], &mut out, &mut scratch).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/unfold.md`, section `deconvolve`.
/// - Deconvolution (<https://en.wikipedia.org/wiki/Deconvolution>): see-also, no locator yet; not read.
/// - Condition number (<https://en.wikipedia.org/wiki/Condition_number>): see-also, no locator yet; not read.
/// - Status: complete.
pub fn deconvolve(
    y: &[DoubleDouble],
    h: &[DoubleDouble],
    out: &mut [DoubleDouble],
    scratch: &mut [ComplexDouble],
) -> Result<f64, Error> {
    check_real("y", y)?;
    check_real("h", h)?;
    check_len("h", h.len(), y.len())?;
    check_len("out", out.len(), y.len())?;
    check_scratch(y.len(), scratch)?;
    let factor = core(y, h, scratch)?;
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = rd(scratch, i).re;
    }
    Ok(factor)
}

/// The same as [`deconvolve`], and it also gives the uncertainty of each output. Use it when the
/// smeared data are measurements.
///
/// No _f32 form: the function computes in `DoubleDouble`; uncertainties and the condition number use `f64`.
///
/// `std_dev` has one standard uncertainty for each sample of `y`, or one for all samples. Each
/// value is finite and not negative. The errors of the samples are independent, and `h` has no
/// uncertainty. The variance of `out[k]` is the sum over `j` of `(g[(k - j) mod n] * std_dev[j])^2`,
/// where `g` is the inverse transform of `1 / H`. The values in `out` have the same bits as those
/// of `deconvolve`. `variance` has the length of `y`.
///
/// # How it fits
///
/// Use [`deconvolve`] when you do not need variances. [`convolve_u`](crate::convolve_u) is the
/// same idea for the forward job.
///
/// # Errors
/// As `deconvolve`, and `Error::InvalidInput` or `Error::Length` named `std_dev` for a bad list,
/// `Error::Length` named `variance` for a wrong length.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, deconvolve_scratch_len, deconvolve_u};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let d = DoubleDouble::from;
/// let h = [d(1.0), d(0.0)];
/// let y = [d(3.0), d(4.0)];
/// let mut out = [DoubleDouble::ZERO; 2];
/// let mut var = [0.0; 2];
/// let mut scratch = vec![z; deconvolve_scratch_len(2).unwrap()];
/// deconvolve_u(&y, &h, &[0.5], &mut out, &mut var, &mut scratch).unwrap();
/// assert!((var[0] - 0.25).abs() < 1e-12 && (var[1] - 0.25).abs() < 1e-12);
/// assert!(deconvolve_u(&y, &h, &[-0.5], &mut out, &mut var, &mut scratch).is_err());
/// ```
///
/// # References
///
/// - Same method as `deconvolve`.
/// - Status: complete.
pub fn deconvolve_u(
    y: &[DoubleDouble],
    h: &[DoubleDouble],
    std_dev: &[f64],
    out: &mut [DoubleDouble],
    variance: &mut [f64],
    scratch: &mut [ComplexDouble],
) -> Result<f64, Error> {
    check_real("y", y)?;
    check_real("h", h)?;
    check_len("h", h.len(), y.len())?;
    check_len("out", out.len(), y.len())?;
    check_len("variance", variance.len(), y.len())?;
    check_std(std_dev, y.len())?;
    check_scratch(y.len(), scratch)?;
    let factor = deconvolve(y, h, out, scratch)?;
    let n = y.len();
    let [a, b, c, d, rest] = parts(scratch, n)?;
    let fail = |_| overflow("deconvolve_u");
    // `c` still holds the spectrum of `h`. `b` gets `1 / H`, and `d` the kernel `g`.
    for (p, &s) in b.iter_mut().zip(c.iter()) {
        *p = cdiv(real(DoubleDouble::ONE), s);
    }
    fft(b, Direction::Inverse, d, rest).map_err(fail)?;
    for (slot, g) in a.iter_mut().zip(d.iter()) {
        *slot = real(g.re * g.re);
    }
    for (j, slot) in b.iter_mut().enumerate() {
        let s = std_dev.get(j).or_else(|| std_dev.first()).copied();
        let s = DoubleDouble::from(s.unwrap_or(0.0));
        *slot = real(s * s);
    }
    fft(a, Direction::Forward, c, rest).map_err(fail)?;
    fft(b, Direction::Forward, d, rest).map_err(fail)?;
    for (p, &q) in c.iter_mut().zip(d.iter()) {
        let r = ComplexDouble {
            re: p.re * q.re - p.im * q.im,
            im: p.re * q.im + p.im * q.re,
        };
        *p = r;
    }
    fft(c, Direction::Inverse, a, rest).map_err(fail)?;
    for (slot, v) in variance.iter_mut().zip(a.iter()) {
        let v = v.re.hi().max(0.0);
        if !v.is_finite() {
            return Err(overflow("deconvolve_u"));
        }
        *slot = v;
    }
    Ok(factor)
}

#[rustfmt::skip]
#[path = "generated/unfold.rs"]
mod forms;
pub use forms::*;
