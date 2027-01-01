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
    /// No _f32 form: the function computes in `DoubleDouble`; convert an `f32` input to `f64` without error.
    ///
    /// # How it fits
    ///
    /// It uses the arithmetic of [`DoubleDouble`]. It starts from the `f64` square root and
    /// corrects it with two steps of [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method).
    ///
    /// # Errors
    /// `Error::InvalidInput` with the name `self` when the number is negative or not finite.
    /// `Error::Overflow` when the square of the first estimate does not fit, for a number near `f64::MAX`.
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/turn.md`, section `doubledouble-sqrt`.
    /// - Newton's method (<https://en.wikipedia.org/wiki/Newton%27s_method>): see-also, no locator yet; not read.
    /// - Status: complete.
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
        let y = y + (self - y * y) / (y + y);
        if y.is_finite() {
            Ok(y)
        } else {
            Err(Error::Overflow { function: "sqrt" })
        }
    }
}

/// The point on the unit circle at the angle `2 pi k / n`: its cosine and its sine, with an
/// absolute error of at most `2^-102` for each part. Use it to get
/// [roots of unity](https://en.wikipedia.org/wiki/Root_of_unity) with about 32 digits.
///
/// No _f32 form: `k` and `n` are exact integer counts.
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
///
/// # References
///
/// - Method: `docs/methods/turn.md`, section `unit`.
/// - Taylor series (<https://en.wikipedia.org/wiki/Taylor_series>): algorithm, no locator yet; not read.
/// - Root of unity (<https://en.wikipedia.org/wiki/Root_of_unity>): see-also, no locator yet; not read.
/// - Status: in the gap list: the low part of pi / 4 is a stored number that no read work gives.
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

/// Places the pair `(c, s)` of the first eighth in the octant `octant` of the circle, as
/// [`unit`] does.
fn place(octant: usize, c: DoubleDouble, s: DoubleDouble) -> ComplexDouble {
    let (re, im) = match (octant / 2) % 4 {
        0 => (c, s),
        1 => (-s, c),
        2 => (-c, -s),
        _ => (s, -c),
    };
    ComplexDouble { re, im }
}

/// Fills `tw` with the roots of unity `e^(2 pi i k / n)` for `k` from 0 to `n - 1`, with `n` the
/// length of `tw`. Each entry has the same bits as [`unit`].
///
/// When `n` is a multiple of 8, the series runs only for the first eighth (`k` up to `n / 8`).
/// Every other root is that point moved by an exchange of the parts and a sign, as [`unit`]
/// does for its octants. Other lengths run [`unit`] for every entry.
pub(crate) fn fill_roots(tw: &mut [ComplexDouble]) {
    let len = tw.len();
    let zero = ComplexDouble {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    };
    let n = u64::try_from(len).unwrap_or(1);
    if len % 8 != 0 {
        for (k, slot) in (0_u64..).zip(tw.iter_mut()) {
            *slot = unit(k, n).unwrap_or(zero);
        }
        return;
    }
    let e = len / 8;
    let pi_4 = DoubleDouble::new(PI_4_HI, PI_4_LO);
    // The first eighth: the series at the angle 8 r / n turns of pi / 4, for r from 0 to e.
    for (r, slot) in (0_u64..).zip(tw.iter_mut().take(e + 1)) {
        let (c, s) = taylor(from_u64(8 * r) / from_u64(n) * pi_4);
        *slot = ComplexDouble { re: c, im: s };
    }
    // The other roots read only the first eighth, which the loop above has filled.
    let (first, rest) = tw.split_at_mut(e + 1);
    for (j, slot) in rest.iter_mut().enumerate() {
        let k = e + 1 + j;
        let octant = k / e;
        let r = k % e;
        let (b, negative) = if octant % 2 == 0 {
            (r, false)
        } else {
            (e - r, true)
        };
        let Some(&p) = first.get(b) else {
            continue;
        };
        let s = if negative { -p.im } else { p.im };
        *slot = place(if negative { octant + 1 } else { octant }, p.re, s);
    }
    // The root at k = e is the one of the first octant boundary; it is written last.
    if let Some(last) = first.last_mut() {
        let p = *last;
        *last = place(2, p.re, -p.im);
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::{ComplexDouble, fill_roots, unit};
    use crate::DoubleDouble;

    /// True when both parts of the two numbers have the same bits.
    fn same(a: DoubleDouble, b: DoubleDouble) -> bool {
        a.hi().to_bits() == b.hi().to_bits() && a.lo().to_bits() == b.lo().to_bits()
    }

    /// True when `fill_roots` gives the bits of `unit` for every entry of a table of length `n`.
    fn table_matches_unit(n: usize) -> bool {
        let zero = ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO,
        };
        let mut tw = std::vec![zero; n];
        fill_roots(&mut tw);
        let len = u64::try_from(n).unwrap_or(1);
        (0..n).all(|k| {
            let Ok(want) = unit(u64::try_from(k).unwrap_or(0), len) else {
                return false;
            };
            same(tw[k].re, want.re) && same(tw[k].im, want.im)
        })
    }

    #[test]
    fn fill_roots_has_the_bits_of_unit_up_to_512() {
        assert!((1..=512).all(table_matches_unit));
    }

    #[test]
    fn fill_roots_has_the_bits_of_unit_for_some_larger_lengths() {
        for n in [1000, 1024, 2048, 3000, 4096, 4104] {
            assert!(table_matches_unit(n), "length {n}");
        }
    }

    /// Exhaustive check, run with `--ignored`: every length from 1 to 4096 is compared with `unit`.
    /// Prints each length whose bits differ, so the list of exceptions can be read from the output.
    #[test]
    #[ignore = "about 40 s in release; run by hand with --ignored"]
    fn fill_roots_bits_for_every_length_up_to_4096() {
        let mut differing = std::vec::Vec::new();
        for n in 1..=4096_usize {
            if !table_matches_unit(n) {
                differing.push(n);
            }
        }
        std::println!("differing lengths: {differing:?}");
        assert!(differing.is_empty(), "lengths differ: {differing:?}");
    }
}
