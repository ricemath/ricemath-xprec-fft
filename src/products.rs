//! Convolution and chirp z-transform in double-double.
//!
//! `convolve` pads both inputs to a power of 2 and multiplies their spectra. `czt` uses Bluestein's
//! identity `j k = (j^2 + k^2 - (k - j)^2) / 2`, so it is one convolution with a chirp. The phase
//! `step * k^2 / 2` is reduced modulo 1 cycle in double-double before the cosine and sine.
//!
//! The `_u` functions also give the variances of the outputs. The errors of the samples are
//! independent. For the convolution the variances are exact:
//! `var = conv(sa^2, b^2) + conv(a^2, sb^2) + conv(sa^2, sb^2)`. For the chirp z-transform, the
//! squares of the kernel are the kernel at twice `start` and twice `step`, so the variances come
//! from one more chirp z-transform of `p - q`, where `p` and `q` are the variances of the real and
//! the imaginary parts of the samples.

use crate::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error, fft, fft_scratch_len, unit,
};

const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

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

fn from_usize(v: usize) -> DoubleDouble {
    let v = u64::try_from(v).unwrap_or(u64::MAX);
    DoubleDouble::from(f64::from(u32::try_from(v >> 32).unwrap_or(0)))
        * DoubleDouble::from(4_294_967_296.0)
        + DoubleDouble::from(f64::from(u32::try_from(v & 0xffff_ffff).unwrap_or(0)))
}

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

/// `2 pi` as a double-double.
fn two_pi() -> DoubleDouble {
    DoubleDouble::new(core::f64::consts::TAU, 2.449_293_598_294_706_4e-16)
}
/// The number of bits of the table of phases.
const TABLE: u64 = 1 << 30;

type Sample<'a> = &'a dyn Fn(usize) -> ComplexDouble;

fn real(v: DoubleDouble) -> ComplexDouble {
    ComplexDouble {
        re: v,
        im: DoubleDouble::ZERO,
    }
}

fn overflow(function: &'static str) -> Error {
    Error::Overflow { function }
}

fn rd(s: &[ComplexDouble], i: usize) -> ComplexDouble {
    s.get(i).copied().unwrap_or(ZERO)
}

fn put(s: &mut [ComplexDouble], i: usize, v: ComplexDouble) {
    if let Some(slot) = s.get_mut(i) {
        *slot = v;
    }
}

/// The size of the power of 2 for a convolution with `len` outputs.
fn pad_len(len: usize, function: &'static str) -> Result<usize, Error> {
    len.checked_next_power_of_two().ok_or(overflow(function))
}

fn core_scratch(len: usize, function: &'static str) -> Result<usize, Error> {
    let l = pad_len(len, function)?;
    l.checked_mul(3)
        .and_then(|v| v.checked_add(fft_scratch_len(l).ok()?))
        .ok_or(overflow(function))
}

/// Tells how long the `scratch` buffer must be for [`convolve`] or [`convolve_u`], for lists of
/// `n` and `m` samples.
///
/// No _f32 form: buffer length uses counts only.
///
/// # How it fits
///
/// Call it before [`convolve`] or [`convolve_u`]. [`fft_scratch_len`] is the same idea for the
/// transforms.
///
/// # Errors
/// `Error::InvalidInput` named `n` or `m` when one is 0. `Error::Overflow` for a huge length.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::convolve_scratch_len;
/// assert!(convolve_scratch_len(3, 5).unwrap() >= 3 * 8);
/// assert!(convolve_scratch_len(0, 5).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/products.md`, section `convolve_scratch_len`.
/// - Status: complete.
pub fn convolve_scratch_len(n: usize, m: usize) -> Result<usize, Error> {
    if n == 0 {
        return Err(empty("n"));
    }
    if m == 0 {
        return Err(empty("m"));
    }
    let len = n
        .checked_add(m)
        .and_then(|v| v.checked_sub(1))
        .ok_or(overflow("convolve_scratch_len"))?;
    core_scratch(len, "convolve_scratch_len")
}

/// Tells how long the `scratch` buffer must be for [`czt`] or [`czt_u`], for `n` samples and
/// `count` outputs.
///
/// No _f32 form: buffer length uses counts only.
///
/// # How it fits
///
/// Call it before [`czt`] or [`czt_u`]. [`convolve_scratch_len`] is the same idea for convolution.
///
/// # Errors
/// `Error::InvalidInput` named `n` or `count` when one is 0. `Error::Overflow` for a huge length.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::czt_scratch_len;
/// assert!(czt_scratch_len(5, 9).unwrap() >= 3 * 16);
/// assert!(czt_scratch_len(5, 0).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/products.md`, section `czt_scratch_len`.
/// - Status: complete.
pub fn czt_scratch_len(n: usize, count: usize) -> Result<usize, Error> {
    if n == 0 {
        return Err(empty("n"));
    }
    if count == 0 {
        return Err(empty("count"));
    }
    let len = n
        .checked_add(count)
        .and_then(|v| v.checked_add(n))
        .and_then(|v| v.checked_sub(2))
        .ok_or(overflow("czt_scratch_len"))?;
    core_scratch(len, "czt_scratch_len")
}

fn empty(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "must not be empty",
    }
}

fn check_scratch(need: usize, scratch: &[ComplexDouble]) -> Result<(), Error> {
    if scratch.len() < need {
        return Err(Error::Length {
            name: "scratch",
            expected: need,
            found: scratch.len(),
        });
    }
    Ok(())
}

fn check_real(name: &'static str, x: &[DoubleDouble]) -> Result<(), Error> {
    if x.is_empty() {
        return Err(empty(name));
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

/// Checks that `std_dev` has 1 or `n` items, each finite and not negative.
fn check_std_real(name: &'static str, std_dev: &[f64], n: usize) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != n {
        return Err(Error::Length {
            name,
            expected: n,
            found: std_dev.len(),
        });
    }
    if std_dev.iter().all(|s| s.is_finite() && *s >= 0.0) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and not negative",
        })
    }
}

fn std_real(std_dev: &[f64], j: usize) -> f64 {
    std_dev
        .get(j)
        .or_else(|| std_dev.first())
        .copied()
        .unwrap_or(0.0)
}

/// The linear convolution of two sample functions. The result is in `scratch[..la + lb - 1]`.
/// `scratch` has at least `core_scratch(la + lb - 1)` items.
fn conv_core(
    la: usize,
    fa: Sample<'_>,
    lb: usize,
    fb: Sample<'_>,
    scratch: &mut [ComplexDouble],
    function: &'static str,
) -> Result<(), Error> {
    let l = pad_len(la + lb - 1, function)?;
    let (pa, rest) = scratch.split_at_mut_checked(l).ok_or(overflow(function))?;
    let (tmp, rest) = rest.split_at_mut_checked(l).ok_or(overflow(function))?;
    let (pb, rest) = rest.split_at_mut_checked(l).ok_or(overflow(function))?;
    for (i, slot) in pa.iter_mut().enumerate() {
        *slot = if i < la { fa(i) } else { ZERO };
    }
    for (i, slot) in pb.iter_mut().enumerate() {
        *slot = if i < lb { fb(i) } else { ZERO };
    }
    let fail = |_| overflow(function);
    fft(pa, Direction::Forward, tmp, rest).map_err(fail)?;
    fft(pb, Direction::Forward, pa, rest).map_err(fail)?;
    for ((p, &u), &v) in pb.iter_mut().zip(tmp.iter()).zip(pa.iter()) {
        *p = cmul(u, v);
    }
    fft(pb, Direction::Inverse, pa, rest).map_err(fail)
}

/// Mixes two lists so that each output is a sum of products: the linear
/// [convolution](https://en.wikipedia.org/wiki/Convolution) of `a` and `b` into `out`. Use it to
/// apply a filter to a signal or to multiply two polynomials.
///
/// No _f32 form: the generator does not convert `DoubleDouble` sample buffers.
///
/// `out` has `a.len() + b.len() - 1` items and `scratch` has at least
/// `convolve_scratch_len(a.len(), b.len())` items. The error is below `2^-100` of the product of
/// the sums of the sizes of `a` and `b`.
///
/// # How it fits
///
/// [`convolve_u`] adds variances. [`convolve_scratch_len`] gives the size of `scratch`. The
/// function calls [`fft`] inside, by the
/// [convolution theorem](https://en.wikipedia.org/wiki/Convolution_theorem). [`czt`] uses the same
/// convolution inside, and [`deconvolve`](crate::deconvolve) undoes a circular convolution.
///
/// # Errors
/// `Error::InvalidInput` named `a` or `b` when it is empty or not finite. `Error::Length` named
/// `out` or `scratch` for a wrong length. `Error::Overflow` for a huge length or an intermediate
/// value that is not finite. On an error `out` is unchanged.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, convolve, convolve_scratch_len};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let a = [DoubleDouble::from(1.0), DoubleDouble::from(2.0)];
/// let b = [DoubleDouble::from(3.0), DoubleDouble::from(4.0), DoubleDouble::from(5.0)];
/// let mut out = [DoubleDouble::ZERO; 4];
/// let mut scratch = vec![z; convolve_scratch_len(2, 3).unwrap()];
/// convolve(&a, &b, &mut out, &mut scratch).unwrap();
/// assert!((out[2].hi() - 13.0).abs() < 1e-30);
/// assert!(convolve(&a, &b, &mut out[..3], &mut scratch).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/products.md`, section `convolve`.
/// - Convolution (<https://en.wikipedia.org/wiki/Convolution>): see-also, no locator yet; not read.
/// - Convolution theorem (<https://en.wikipedia.org/wiki/Convolution_theorem>): see-also, no locator yet; not read.
/// - Status: complete.
pub fn convolve(
    a: &[DoubleDouble],
    b: &[DoubleDouble],
    out: &mut [DoubleDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    check_real("a", a)?;
    check_real("b", b)?;
    let need = convolve_scratch_len(a.len(), b.len())?;
    check_len("out", out.len(), a.len() + b.len() - 1)?;
    check_scratch(need, scratch)?;
    let fa = |i: usize| real(a.get(i).copied().unwrap_or(DoubleDouble::ZERO));
    let fb = |i: usize| real(b.get(i).copied().unwrap_or(DoubleDouble::ZERO));
    conv_core(a.len(), &fa, b.len(), &fb, scratch, "convolve")?;
    for (slot, v) in out.iter_mut().zip(scratch.iter()) {
        *slot = v.re;
    }
    Ok(())
}

/// The same as [`convolve`], and it also gives the uncertainty of each output.
///
/// No _f32 form: the generator does not convert `DoubleDouble` sample buffers; uncertainties use `f64`.
///
/// `std_dev_a` and `std_dev_b` hold one standard uncertainty for each sample, or one for all
/// samples. Each value is finite and not negative. The errors of the samples are independent.
/// The variances are exact: `var = conv(sa^2, b^2) + conv(a^2, sb^2) + conv(sa^2, sb^2)`. The
/// values in `out` have the same bits as those of `convolve`. `variance` has the length of `out`.
///
/// # How it fits
///
/// Use [`convolve`] when you do not need variances.
/// [`deconvolve_u`](crate::deconvolve_u) is the same idea for deconvolution. The rule is the
/// [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// As `convolve`, and `Error::InvalidInput` or `Error::Length` named `std_dev_a` or `std_dev_b`
/// for a bad list, `Error::Length` named `variance` for a wrong length.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, convolve_u, convolve_scratch_len};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let a = [DoubleDouble::from(1.0), DoubleDouble::from(2.0)];
/// let b = [DoubleDouble::from(3.0)];
/// let mut out = [DoubleDouble::ZERO; 2];
/// let mut var = [0.0; 2];
/// let mut scratch = vec![z; convolve_scratch_len(2, 1).unwrap()];
/// convolve_u(&a, &b, &[0.5], &[0.0], &mut out, &mut var, &mut scratch).unwrap();
/// assert!((var[1] - 2.25 * 4.0 * 0.0 - 4.0 * 0.25 * 0.0 - 9.0 * 0.25).abs() < 1e-12);
/// assert!(convolve_u(&a, &b, &[-0.5], &[0.0], &mut out, &mut var, &mut scratch).is_err());
/// ```
///
/// # References
///
/// - Same method as `convolve`.
/// - Status: complete.
pub fn convolve_u(
    a: &[DoubleDouble],
    b: &[DoubleDouble],
    std_dev_a: &[f64],
    std_dev_b: &[f64],
    out: &mut [DoubleDouble],
    variance: &mut [f64],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    check_real("a", a)?;
    check_real("b", b)?;
    let need = convolve_scratch_len(a.len(), b.len())?;
    let total = a.len() + b.len() - 1;
    check_len("out", out.len(), total)?;
    check_len("variance", variance.len(), total)?;
    check_std_real("std_dev_a", std_dev_a, a.len())?;
    check_std_real("std_dev_b", std_dev_b, b.len())?;
    check_scratch(need, scratch)?;
    convolve(a, b, out, scratch)?;
    let sq = |v: DoubleDouble| v * v;
    let get = |s: &[DoubleDouble], i: usize| s.get(i).copied().unwrap_or(DoubleDouble::ZERO);
    let sa = |i: usize| sq(DoubleDouble::from(std_real(std_dev_a, i)));
    let sb = |i: usize| sq(DoubleDouble::from(std_real(std_dev_b, i)));
    variance.fill(0.0);
    let terms: [(Sample<'_>, Sample<'_>); 3] = [
        (&|i| real(sa(i)), &|i| real(sq(get(b, i)))),
        (&|i| real(sq(get(a, i))), &|i| real(sb(i))),
        (&|i| real(sa(i)), &|i| real(sb(i))),
    ];
    for (fa, fb) in terms {
        conv_core(a.len(), fa, b.len(), fb, scratch, "convolve_u")?;
        for (slot, v) in variance.iter_mut().zip(scratch.iter()) {
            *slot += v.re.hi().max(0.0);
        }
    }
    Ok(())
}

/// The double-double of an integer.
fn from_u64(v: u64) -> DoubleDouble {
    from_usize(usize::try_from(v).unwrap_or(usize::MAX))
}

/// `e^(2 pi i t)` for a double-double `t` in cycles.
fn expi(t: DoubleDouble) -> ComplexDouble {
    let whole = libm::floor(t.hi());
    let mut r = t - DoubleDouble::from(whole);
    if r.hi() < 0.0 {
        r = r + DoubleDouble::ONE;
    }
    if r.hi() >= 1.0 {
        r = r - DoubleDouble::ONE;
    }
    // The table index: the first 30 bits of `r`, read exactly.
    let mut bits = r.hi();
    let mut index = 0_u64;
    for _ in 0..30 {
        bits *= 2.0;
        index <<= 1;
        if bits >= 1.0 {
            index |= 1;
            bits -= 1.0;
        }
    }
    let rest = r - from_u64(index) / from_u64(TABLE);
    let base = unit(index, TABLE).unwrap_or(ZERO);
    // Taylor series of e^(i z) with a small z.
    let z = rest * two_pi();
    let z2 = z * z;
    let mut cos = DoubleDouble::ONE;
    let mut sin = z;
    let mut cos_term = DoubleDouble::ONE;
    let mut sin_term = z;
    for i in 1..=8_u32 {
        let c = f64::from((2 * i - 1) * (2 * i));
        let s = f64::from((2 * i) * (2 * i + 1));
        cos_term = -(cos_term * z2) / DoubleDouble::from(c);
        sin_term = -(sin_term * z2) / DoubleDouble::from(s);
        cos = cos + cos_term;
        sin = sin + sin_term;
    }
    cmul(base, ComplexDouble { re: cos, im: sin })
}

/// `e^(-pi i step m^2)`, with `m^2 step / 2` reduced modulo 1.
fn chirp(step: f64, m: usize) -> ComplexDouble {
    let m = from_usize(m);
    let t = (m * m) * DoubleDouble::from(step * 0.5);
    expi(-t)
}

/// `e^(-2 pi i j start)`.
fn shift(start: f64, j: usize) -> ComplexDouble {
    expi(-(from_usize(j) * DoubleDouble::from(start)))
}

/// The chirp z-transform of the sample function `fx` of `n` items. The `count` results are in
/// `scratch[..count]`.
fn czt_core(
    n: usize,
    fx: Sample<'_>,
    start: f64,
    step: f64,
    count: usize,
    scratch: &mut [ComplexDouble],
    function: &'static str,
) -> Result<(), Error> {
    let a = |j: usize| cmul(fx(j), cmul(shift(start, j), chirp(step, j)));
    let b = |t: usize| conj(chirp(step, t.abs_diff(n - 1)));
    conv_core(n, &a, n + count - 1, &b, scratch, function)?;
    for k in 0..count {
        let v = cmul(chirp(step, k), rd(scratch, k + n - 1));
        put(scratch, k, v);
    }
    Ok(())
}

fn check_czt(
    x_len: usize,
    start: f64,
    step: f64,
    out_len: usize,
    scratch: &[ComplexDouble],
) -> Result<(), Error> {
    if !start.is_finite() {
        return Err(Error::InvalidInput {
            name: "start",
            reason: "must be finite",
        });
    }
    if !step.is_finite() {
        return Err(Error::InvalidInput {
            name: "step",
            reason: "must be finite",
        });
    }
    if out_len == 0 {
        return Err(empty("out"));
    }
    check_scratch(czt_scratch_len(x_len, out_len)?, scratch)
}

fn check_complex(x: &[ComplexDouble]) -> Result<(), Error> {
    if x.is_empty() {
        return Err(empty("x"));
    }
    if x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        })
    }
}

/// The spectrum of a list at frequencies that you choose: any start and any spacing. Use it to
/// zoom in on a narrow band. This is the
/// [chirp Z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform):
/// `out[k] = sum_j x[j] e^(-2 pi i j (start + k step))`.
///
/// [`czt_f32`] takes `f32` frequencies. [`czt_ratio`] takes integer or exact ratio frequencies.
/// Sample buffers use [`ComplexDouble`].
///
/// `start` and `step` are in cycles per sample. `out` has the number of outputs wanted, one.
/// `scratch` has at least `czt_scratch_len(x.len(), out.len())` items. With `start` 0 and `step`
/// equal to `1 / n`, the result is the forward Fourier transform. The error is about `2^-95` of
/// the sum of the sizes of `x`.
///
/// # How it fits
///
/// For the usual frequency grid use [`fft`]. [`czt_u`] adds variances. [`czt_scratch_len`] gives
/// the size of `scratch`. The method is Bluestein's identity, so the work is one convolution, as
/// in [`convolve`].
///
/// # Errors
/// `Error::InvalidInput` named `x` when it is empty or not finite, named `start` or `step` when it
/// is not finite, named `out` when it is empty. `Error::Length` named `scratch` when it is short.
/// `Error::Overflow` for a huge length. On an error `out` is unchanged.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, czt, czt_scratch_len};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let one = ComplexDouble { re: DoubleDouble::ONE, im: DoubleDouble::ZERO };
/// let x = [one; 4];
/// let mut out = [z; 4];
/// let mut scratch = vec![z; czt_scratch_len(4, 4).unwrap()];
/// czt(&x, 0.0, 0.25, &mut out, &mut scratch).unwrap();
/// assert!((out[0].re.hi() - 4.0).abs() < 1e-30 && out[1].re.hi().abs() < 1e-30);
/// assert!(czt(&x, f64::NAN, 0.25, &mut out, &mut scratch).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/products.md`, section `czt`.
/// - Chirp Z-transform (<https://en.wikipedia.org/wiki/Chirp_Z-transform>): algorithm, no locator yet; not read.
/// - Bluestein, 1970, title not recorded: PROVENANCE.md names only the author and the year: algorithm, no locator yet; not read.
/// - Status: in the gap list: the low part of 2 pi is a stored number that no read work gives.
pub fn czt(
    x: &[ComplexDouble],
    start: f64,
    step: f64,
    out: &mut [ComplexDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    check_complex(x)?;
    check_czt(x.len(), start, step, out.len(), scratch)?;
    let fx = |j: usize| rd(x, j);
    czt_core(x.len(), &fx, start, step, out.len(), scratch, "czt")?;
    for (slot, v) in out.iter_mut().zip(scratch.iter()) {
        *slot = *v;
    }
    Ok(())
}

/// The same as [`czt`], and it also gives the uncertainty of each output.
///
/// No _f32 form: the function computes in `DoubleDouble`; frequencies and uncertainties use `f64`. Convert an `f32` input to `f64` without error.
///
/// `std_dev` has one item `[re, im]` for each sample, or one item for all. Each value is finite
/// and not negative. The errors of the samples are independent. `variance` has the length of
/// `out`. The values in `out` have the same bits as those of `czt`. The variances are exact for
/// the linear transform: with `p` and `q` the variances of the real and the imaginary part,
/// `var Re y = sum(p + q) / 2 + Re P / 2`, `var Im y = sum(p + q) / 2 - Re P / 2` and
/// `cov = Im P / 2`, where `P` is the transform of `p - q` at twice `start` and twice `step`.
///
/// # How it fits
///
/// Use [`czt`] when you do not need variances. [`fft_u`](crate::fft_u) is the same for the usual grid. The type
/// of a variance is [`ComplexVariance`].
///
/// # Errors
/// As `czt`, and `Error::InvalidInput` or `Error::Length` named `std_dev` for a bad `std_dev`,
/// `Error::Length` named `variance` for a wrong length.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ComplexDouble, ComplexVariance, DoubleDouble, czt_u, czt_scratch_len};
/// let z = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
/// let x = [z; 4];
/// let mut out = [z; 4];
/// let mut var = [ComplexVariance { re: 0.0, im: 0.0, cov: 0.0 }; 4];
/// let mut scratch = vec![z; czt_scratch_len(4, 4).unwrap()];
/// czt_u(&x, 0.0, 0.25, &[[0.5, 0.5]], &mut out, &mut var, &mut scratch).unwrap();
/// assert!((var[1].re - 1.0).abs() < 1e-12);
/// assert!(czt_u(&x, 0.0, 0.25, &[[f64::NAN, 0.0]], &mut out, &mut var, &mut scratch).is_err());
/// ```
///
/// # References
///
/// - Same method as `czt`.
/// - Status: in the gap list: same as czt, which is incomplete.
pub fn czt_u(
    x: &[ComplexDouble],
    start: f64,
    step: f64,
    std_dev: &[[f64; 2]],
    out: &mut [ComplexDouble],
    variance: &mut [ComplexVariance],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    check_complex(x)?;
    check_czt(x.len(), start, step, out.len(), scratch)?;
    check_len("variance", variance.len(), out.len())?;
    check_std(std_dev, x.len())?;
    czt(x, start, step, out, scratch)?;
    let n = x.len();
    let mut sum = DoubleDouble::ZERO;
    for j in 0..n {
        let [sr, si] = std_at(std_dev, j);
        sum = sum + DoubleDouble::from(sr) * DoubleDouble::from(sr);
        sum = sum + DoubleDouble::from(si) * DoubleDouble::from(si);
    }
    let diff = |j: usize| {
        let [sr, si] = std_at(std_dev, j);
        real(
            DoubleDouble::from(sr) * DoubleDouble::from(sr)
                - DoubleDouble::from(si) * DoubleDouble::from(si),
        )
    };
    czt_core(
        n,
        &diff,
        2.0 * start,
        2.0 * step,
        out.len(),
        scratch,
        "czt_u",
    )?;
    let half = DoubleDouble::from(0.5);
    for (slot, p) in variance.iter_mut().zip(scratch.iter()) {
        let f = |v: DoubleDouble| (v * half).hi().max(0.0);
        *slot = ComplexVariance {
            re: f(sum + p.re),
            im: f(sum - p.re),
            cov: (p.im * half).hi(),
        };
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/products.rs"]
mod forms;
pub use forms::*;
