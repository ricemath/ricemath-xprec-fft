//! Exact input numbers for the `_ratio` forms, and the one rounding of the `_f32` and `_ratio` forms.
//! The forms are in `src/generated/`. `tools/gen_number_forms.py` writes them.

use crate::Error;

pub use num_core::Fraction;

mod sealed {
    pub trait Sealed {}
}

/// A number that a `_ratio` form takes: `i32`, `u32`, `i64`, `u64`, a [`Fraction`], or a pair `(numerator, denominator)`
/// of `i64`. One call can mix them. A number above 2147483647 needs its type: `4_000_000_000_000_i64`.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::{ExactNumber, Fraction};
/// assert_eq!((4, 6).to_fraction(), Fraction::new(2, 3));
/// assert_eq!(9_007_199_254_740_992_i64.to_f64(), Some(9_007_199_254_740_992.0));
/// assert_eq!(9_007_199_254_740_993_i64.to_f64(), None); // f64 has no such number: refused, not rounded
/// ```
pub trait ExactNumber: sealed::Sealed + Copy {
    /// The exact value. `None` for a pair with the denominator 0.
    fn to_fraction(self) -> Option<Fraction>;

    /// The `f64` of the number. An integer that `f64` cannot hold gives `None`; a ratio is rounded one time.
    fn to_f64(self) -> Option<f64> {
        self.to_fraction().map(nearest)
    }
}

macro_rules! integers {
    ($($t:ty),*) => {$(
        impl sealed::Sealed for $t {}
        impl ExactNumber for $t {
            fn to_fraction(self) -> Option<Fraction> {
                Some(Fraction::from_int(self.into()))
            }
            fn to_f64(self) -> Option<f64> {
                let size = i128::from(self).unsigned_abs();
                let bits = 128 - size.leading_zeros();
                (bits <= 53 + size.trailing_zeros()).then(|| nearest(Fraction::from_int(self.into())))
            }
        }
    )*};
}
integers!(i32, u32, i64, u64);

impl sealed::Sealed for Fraction {}
impl ExactNumber for Fraction {
    fn to_fraction(self) -> Option<Fraction> {
        Some(self)
    }
}

impl sealed::Sealed for (i64, i64) {}
impl ExactNumber for (i64, i64) {
    fn to_fraction(self) -> Option<Fraction> {
        Fraction::new(self.0.into(), self.1.into())
    }
}

// Helpers of the generated forms.

/// The error of an input that is not an exact number for `f64`.
pub(crate) fn refused(input: &'static str) -> Error {
    Error::InvalidInput {
        name: input,
        reason: "must be an integer that `f64` holds, or a ratio with a denominator other than 0",
    }
}

pub(crate) fn real<T: ExactNumber>(x: T, input: &'static str) -> Result<f64, Error> {
    x.to_f64().ok_or(refused(input))
}

pub(crate) fn ratio<T: ExactNumber>(x: T, input: &'static str) -> Result<Fraction, Error> {
    x.to_fraction().ok_or(refused(input))
}

pub(crate) fn whole<T: TryInto<i128>>(x: T) -> Option<Fraction> {
    x.try_into().ok().map(Fraction::from_int)
}

pub(crate) fn nearest(x: Fraction) -> f64 {
    // An i128 fraction is always in the range of f64.
    x.to_float::<f64>().unwrap_or(f64::NAN)
}

/// The end of an exact formula.
pub(crate) fn exact(x: Option<Fraction>) -> Result<Fraction, Error> {
    x.ok_or(Error::Overflow {
        function: "exact ratio",
    })
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Rust has no From<f64> for f32; this cast performs the required rounding of a `_f32` form."
)]
pub(crate) const fn rounded(x: f64) -> f32 {
    x as f32
}

pub(crate) fn single(x: f64) -> Result<f32, Error> {
    let y = rounded(x);
    if y.is_finite() || !x.is_finite() {
        Ok(y)
    } else {
        Err(Error::Overflow {
            function: "`f32` result",
        })
    }
}

/// A part of the work memory with numbers in it, and the rest of the work memory.
type Parts<'a> = Result<(&'a mut [f64], &'a mut [f64]), Error>;

fn part(work: &mut [f64], len: usize) -> Parts<'_> {
    work.split_at_mut_checked(len).ok_or(Error::InvalidInput {
        name: "work",
        reason: "must have a place for each number of the lists",
    })
}

pub(crate) fn widen<'a>(from: &[f32], work: &'a mut [f64]) -> Parts<'a> {
    let (to, rest) = part(work, from.len())?;
    for (y, x) in to.iter_mut().zip(from) {
        *y = f64::from(*x);
    }
    Ok((to, rest))
}

pub(crate) fn fill<'a, T: ExactNumber>(
    from: &[T],
    work: &'a mut [f64],
    input: &'static str,
) -> Parts<'a> {
    let (to, rest) = part(work, from.len())?;
    for (y, x) in to.iter_mut().zip(from) {
        *y = real(*x, input)?;
    }
    Ok((to, rest))
}

pub(crate) fn narrow(from: &[f64], to: &mut [f32]) -> Result<(), Error> {
    for (y, x) in to.iter_mut().zip(from) {
        *y = single(*x)?;
    }
    Ok(())
}

/// The test of an exact form: it agrees with the plain form to 12 digits.
#[cfg(test)]
pub(crate) fn agrees(exact: Result<Fraction, Error>, plain: f64) {
    let value = exact.map_or(f64::NAN, nearest);
    assert!(
        (value - plain).abs() <= plain.abs() * 1e-12,
        "exact {value}, plain {plain}"
    );
}

/// Keeps the helpers in use when no function of the library needs one of them.
const _: () = {
    let _ = (
        (widen, narrow, fill::<i64>, single),
        (whole::<i64>, exact, ratio::<i64>, nearest, real::<i64>),
    );
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_at_the_limit_of_f64() {
        let limit = 9_007_199_254_740_992_i64;
        assert_eq!(real(limit, "x"), Ok(9_007_199_254_740_992.0));
        assert_eq!(real(-limit, "x"), Ok(-9_007_199_254_740_992.0));
        assert_eq!(real(limit + 1, "x"), Err(refused("x")));
        assert_eq!(real(-limit - 1, "x"), Err(refused("x")));
        assert_eq!(real(limit + 2, "x"), Ok(9_007_199_254_740_994.0));
        assert_eq!(real(1_u64 << 63, "x"), Ok(9_223_372_036_854_776_000.0));
        assert_eq!(real(u64::MAX, "x"), Err(refused("x")));
        assert_eq!(real(i32::MIN, "x"), Ok(-2_147_483_648.0));
        assert_eq!(real(u32::MAX, "x"), Ok(4_294_967_295.0));
        assert_eq!(real(0, "x").map(f64::to_bits), Ok(0));
        assert_eq!(real((1, 0), "x"), Err(refused("x")));
    }

    #[test]
    fn a_ratio_is_rounded_one_time() {
        // Both integers are exact in f64, so the hardware division is the nearest number.
        for n in -40_i32..40 {
            for d in [1, 3, 7, 10, 49, 1000, 999_983, 2_147_483_647] {
                let expected = f64::from(n) / f64::from(d);
                assert_eq!(real((n.into(), d.into()), "x"), Ok(expected));
                assert_eq!(real((d.into(), 3), "x"), Ok(f64::from(d) / 3.0));
            }
        }
        let tiny = Fraction::new(1, i128::MAX).map(nearest);
        assert_eq!(tiny, Some(f64::from_bits((1023 - 127) << 52)));
        // 2^53 + 1 over 1 is halfway: ties to even. With a small rest it goes up.
        assert_eq!(
            nearest(Fraction::from_int((1 << 53) + 1)),
            9_007_199_254_740_992.0
        );
        let above = Fraction::new((((1 << 53) + 1) << 60) + 1, 1 << 60).map(nearest);
        assert_eq!(above, Some(9_007_199_254_740_994.0));
    }

    #[test]
    fn exact_arithmetic_and_its_limits() {
        let of = |n, d| Fraction::new(n, d).unwrap();
        assert_eq!(of(1, 3).checked_add(of(1, 6)), Some(of(1, 2)));
        assert_eq!(of(1, 3).checked_sub(of(1, 3)), Some(of(0, 1)));
        assert_eq!(of(-2, 3).checked_mul(of(9, -4)), Some(of(3, 2)));
        assert_eq!(of(2, 3).checked_div(of(4, 9)), Some(of(3, 2)));
        assert_eq!(of(2, 3).checked_div(of(0, 9)), None);
        assert_eq!(of(i128::MAX, 1).checked_mul(of(2, 1)), None);
        assert_eq!(of(i128::MAX, 1).checked_add(of(1, 1)), None);
        assert!(exact(None).is_err());
        agrees(Ok(of(1, 3)), 1.0 / 3.0);
    }

    #[test]
    fn lists_and_single_precision() {
        let mut work = [0.0; 3];
        let (list, rest) = widen(&[0.5, 0.25], &mut work).unwrap();
        assert_eq!((list.len(), rest.len()), (2, 1));
        assert!(widen(&[0.0; 4], &mut work).is_err());
        assert!(fill(&[1_i64, (1 << 53) + 1], &mut work, "x").is_err());
        assert_eq!(single(0.1).map(f32::to_bits), Ok(0x3dcc_cccd));
        assert!(single(1e39).is_err());
        assert!(narrow(&[1e39], &mut [0.0]).is_err());
    }
}
