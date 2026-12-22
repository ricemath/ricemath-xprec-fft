//! Scalar operations: double-double arithmetic, scratch lengths and the polar uncertainty.
use crate::{Call, bad, op_unit};
use ricemath_xprec_fft::{
    DoubleDouble, Error, convolve_scratch_len, czt_scratch_len, deconvolve_scratch_len,
    fft_scratch_len,
};

fn pair(c: &Call<'_>, i: usize) -> DoubleDouble {
    DoubleDouble::new(c.float(i), c.float(i + 1))
}

fn arithmetic(op: u32, a: DoubleDouble, b: DoubleDouble) -> Result<DoubleDouble, Error> {
    match op {
        20 => Ok(a),
        21 => Ok(DoubleDouble::from(a.hi())),
        22 => Ok(a + b),
        23 => Ok(a - b),
        24 => Ok(a * b),
        25 => Ok(a / b),
        26 => Ok(-a),
        _ => a.sqrt(),
    }
}

fn count(c: &mut Call<'_>, len: Result<usize, Error>) -> Result<(), Error> {
    let n = u32::try_from(len?).map_err(|_| bad("n", "the value does not fit"))?;
    c.put_one(2, f64::from(n))
}

fn scratch_len(op: u32, c: &mut Call<'_>) -> Result<(), Error> {
    let (n, m) = (c.int(0)?, c.int(1)?);
    let len = match op {
        30 => fft_scratch_len(n),
        31 => convolve_scratch_len(n, m),
        32 => czt_scratch_len(n, m),
        _ => deconvolve_scratch_len(n),
    };
    count(c, len)
}

/// The first-derivative uncertainty of amplitude and phase. Slots 0..7 hold `re`, `im` (hi, lo),
/// then the variances `re`, `im` and `cov`. The output has two slots.
fn polar(c: &mut Call<'_>) -> Result<(), Error> {
    let (re, im) = (pair(c, 0), pair(c, 2));
    let vr = DoubleDouble::from(c.float(4));
    let vi = DoubleDouble::from(c.float(5));
    let cov = DoubleDouble::from(c.float(6));
    let norm = re * re + im * im;
    if !re.is_finite() || !im.is_finite() || !norm.is_finite() {
        return Err(bad("value", "must be finite and within range"));
    }
    if !(vr.is_finite() && vi.is_finite() && cov.is_finite())
        || vr < DoubleDouble::ZERO
        || vi < DoubleDouble::ZERO
        || cov * cov > vr * vi
    {
        return Err(bad(
            "variance",
            "must be a finite positive semidefinite matrix",
        ));
    }
    if norm <= vr + vi {
        return Err(bad("value", "zero within uncertainty"));
    }
    let cross = DoubleDouble::from(2.0) * re * im * cov;
    let amplitude = ((re * re * vr + im * im * vi + cross) / norm).sqrt()?.hi();
    let phase = ((im * im * vr + re * re * vi - cross) / (norm * norm))
        .sqrt()?
        .hi();
    if !amplitude.is_finite() || !phase.is_finite() {
        return Err(Error::Overflow {
            function: "amplitude_phase_uncertainty",
        });
    }
    c.put_real(7, 8, &[amplitude, phase])
}

pub(crate) fn dispatch(op: u32, c: &mut Call<'_>) -> Result<(), Error> {
    match op {
        20..=27 => {
            let r = arithmetic(op, pair(c, 0), pair(c, 2))?;
            c.put_dd(4, 5, &[r])
        }
        28 => c.put_one(4, f64::from(u8::from(pair(c, 0).is_finite()))),
        30..=33 => scratch_len(op, c),
        34 => op_unit(c),
        40 => polar(c),
        _ => Err(bad("op", "unknown operation")),
    }
}
