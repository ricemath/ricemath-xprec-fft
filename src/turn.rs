//! Square root, complex numbers and roots of unity in double-double.

use crate::{DoubleDouble, Error};

/// The high part of pi / 4.
const PI_4_HI: f64 = core::f64::consts::FRAC_PI_4;
/// The low part of pi / 4.
const PI_4_LO: f64 = 3.061_616_997_868_383e-17;
/// The number of terms of the Taylor series.
const TERMS: u32 = 16;

/// A [complex number](https://en.wikipedia.org/wiki/Complex_number) with double-double parts: the
/// real part `re` and the imaginary part `im`.
///
/// # How it fits
///
/// The transforms [`fft`](crate::fft) and [`czt`](crate::czt) read and write lists of this type.
/// [`unit()`] returns one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComplexDouble {
    /// The real part.
    pub re: DoubleDouble,
    /// The imaginary part.
    pub im: DoubleDouble,
}

/// The exact double-double of an integer.
fn from_u64(v: u64) -> DoubleDouble {
    let high = DoubleDouble::from(f64::from(u32::try_from(v >> 32).unwrap_or(0)))
        * DoubleDouble::from(4_294_967_296.0);
    high + DoubleDouble::from(f64::from(u32::try_from(v & 0xffff_ffff).unwrap_or(0)))
}

/// Cosine and sine of `x`, for `x` from 0 to pi / 4, by the Taylor series.
fn taylor(x: DoubleDouble) -> (DoubleDouble, DoubleDouble) {
    let x2 = x * x;
    let mut cos = DoubleDouble::ONE;
    let mut sin = x;
    let mut cos_term = DoubleDouble::ONE;
    let mut sin_term = x;
    let mut i = 1.0_f64;
    for _ in 0..TERMS {
        cos_term = -(cos_term * x2) / DoubleDouble::from((2.0 * i - 1.0) * (2.0 * i));
        sin_term = -(sin_term * x2) / DoubleDouble::from((2.0 * i) * (2.0 * i + 1.0));
        cos = cos + cos_term;
        sin = sin + sin_term;
        i += 1.0;
    }
    (cos, sin)
}

impl DoubleDouble {
    /// The square root of a number that is not negative, with about 32 digits and a relative error
    /// of at most `2^-102`.
    ///
    /// # How it fits
    ///
    /// It uses the arithmetic of [`DoubleDouble`]. It starts from the `f64` square root and
    /// corrects it with two steps of [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method).
    ///
    /// # Errors
    /// `Error::InvalidInput` with the name `self` when the number is negative or not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_xprec_fft::DoubleDouble;
    /// let two = DoubleDouble::from(2.0);
    /// let r = two.sqrt().unwrap();
    /// let e = r * r - two;
    /// assert!(e.hi().abs() < 1e-30);
    /// assert!(DoubleDouble::from(-1.0).sqrt().is_err());
    /// ```
    pub fn sqrt(self) -> Result<Self, Error> {
        if !self.is_finite() {
            return Err(Error::InvalidInput {
                name: "self",
                reason: "must be finite",
            });
        }
        if self.hi() < 0.0 {
            return Err(Error::InvalidInput {
                name: "self",
                reason: "must not be negative",
            });
        }
        if self.hi() == 0.0 {
            return Ok(Self::ZERO);
        }
        let y = Self::from(libm::sqrt(self.hi()));
        let y = y + (self - y * y) / (y + y);
        Ok(y + (self - y * y) / (y + y))
    }
}

/// The point on the unit circle at the angle `2 pi k / n`: its cosine and its sine, with an
/// absolute error of at most `2^-102` for each part. Use it to get
/// [roots of unity](https://en.wikipedia.org/wiki/Root_of_unity) with about 32 digits.
///
/// The turn `k / n` is reduced to at most one eighth of a turn with integers; then the Taylor
/// series runs in double-double with `pi / 4` as a stored pair.
///
/// # How it fits
///
/// [`fft`](crate::fft) builds its table of roots of unity with this function. The result type is
/// [`ComplexDouble`]. The series is the [Taylor series](https://en.wikipedia.org/wiki/Taylor_series).
///
/// # Errors
/// `Error::InvalidInput` with the name `n` when `n` is 0.
///
/// # Examples
/// ```
/// use ricemath_xprec_fft::unit;
/// let w = unit(1, 4).unwrap();
/// assert_eq!((w.re.hi(), w.im.hi()), (0.0, 1.0));
/// assert!(unit(1, 0).is_err());
/// ```
pub fn unit(k: u64, n: u64) -> Result<ComplexDouble, Error> {
    if n == 0 {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must not be 0",
        });
    }
    let t = u128::from(k % n) * 8;
    let n128 = u128::from(n);
    let mut octant = t / n128;
    let mut r = u64::try_from(t % n128).unwrap_or(0);
    let mut negative = false;
    if octant % 2 == 1 {
        octant += 1;
        r = n - r;
        negative = true;
    }
    let pi_4 = DoubleDouble::new(PI_4_HI, PI_4_LO);
    let x = from_u64(r) / from_u64(n) * pi_4;
    let (c, s) = taylor(x);
    let s = if negative { -s } else { s };
    let (re, im) = match (octant / 2) % 4 {
        0 => (c, s),
        1 => (-s, c),
        2 => (-c, -s),
        _ => (s, -c),
    };
    Ok(ComplexDouble { re, im })
}
