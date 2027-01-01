//! Double-double numbers: the exact sum of two `f64`, about 32 decimal digits.

use core::ops::{Add, Div, Mul, Neg, Sub};

/// A number with about 32 decimal digits: the unevaluated sum `hi + lo` of two `f64`, where `lo`
/// is at most half a unit in the last place of `hi`.
///
/// Use it where an `f64` loses digits. This is the
/// [double-double arithmetic](https://en.wikipedia.org/wiki/Double-double_arithmetic).
///
/// Sum, difference, product and quotient have a relative error of at most `2^-102` when no part
/// overflows or underflows. The range is that of `f64`; a result outside it has a part that is not
/// finite. Products below about `1e-290` lose digits.
///
/// # How it fits
///
/// [`ComplexDouble`](crate::ComplexDouble) pairs two of these numbers. [`DoubleDouble::sqrt`] and
/// [`unit`](crate::unit) add the square root and the roots of unity. Every transform in the crate,
/// such as [`fft`](crate::fft), reads and writes this type.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(C)]
pub struct DoubleDouble {
    hi: f64,
    lo: f64,
}

/// The exact sum of `a` and `b` (Knuth).
fn two_sum(a: f64, b: f64) -> DoubleDouble {
    let hi = a + b;
    let part = hi - a;
    DoubleDouble {
        hi,
        lo: (a - (hi - part)) + (b - part),
    }
}

/// The exact sum when `a` is not smaller in size than `b` (Dekker).
fn quick_two_sum(a: f64, b: f64) -> DoubleDouble {
    let hi = a + b;
    DoubleDouble {
        hi,
        lo: b - (hi - a),
    }
}

/// The exact product.
fn two_product(a: f64, b: f64) -> DoubleDouble {
    let hi = a * b;
    DoubleDouble {
        hi,
        lo: libm::fma(a, b, -hi),
    }
}

impl DoubleDouble {
    /// 0.
    pub const ZERO: Self = Self { hi: 0.0, lo: 0.0 };
    /// 1.
    pub const ONE: Self = Self { hi: 1.0, lo: 0.0 };

    /// Builds the number `hi + lo` from any two `f64` values. Use it when you have the two parts
    /// from another source.
    ///
    /// No _f32 form: the function builds a `DoubleDouble`; convert an `f32` input to `f64` without error.
    ///
    /// # How it fits
    ///
    /// [`DoubleDouble::hi`] and [`DoubleDouble::lo`] read the parts back. The sum is exact: it is
    /// the two-sum step of [error-free transformation](https://en.wikipedia.org/wiki/2Sum).
    ///
    /// # Examples
    /// ```
    /// use ricemath_xprec_fft::DoubleDouble;
    /// let x = DoubleDouble::new(1.0, 1e-20);
    /// assert_eq!((x.hi(), x.lo()), (1.0, 1e-20));
    /// assert_eq!((x - DoubleDouble::ONE).hi(), 1e-20);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/double.md`, section `doubledouble-new`.
    /// - Knuth, The Art of Computer Programming, volume 2: algorithm, no locator yet; not read.
    /// - 2Sum (<https://en.wikipedia.org/wiki/2Sum>): see-also, no locator yet; not read.
    /// - Status: in the gap list: only work named is unread (Knuth, 2Sum); no full derivation of the exactness.
    #[must_use]
    pub fn new(hi: f64, lo: f64) -> Self {
        two_sum(hi, lo)
    }

    /// The part with the larger size: the `f64` nearest to the number. Use it to print a number or
    /// to compare it with an `f64`.
    ///
    /// No _f32 form: the function reads a `DoubleDouble` part as `f64`.
    ///
    /// # How it fits
    ///
    /// [`DoubleDouble::lo`] is the other part. [`DoubleDouble::new`] builds a number from two parts.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/double.md`, section `doubledouble-hi-and-lo`.
    /// - Status: complete.
    #[must_use]
    pub const fn hi(self) -> f64 {
        self.hi
    }

    /// The rest: the digits that the `f64` [`DoubleDouble::hi`] cannot hold.
    ///
    /// No _f32 form: the function reads a `DoubleDouble` part as `f64`.
    ///
    /// # How it fits
    ///
    /// The number is `hi + lo`. [`DoubleDouble::new`] builds a number from two parts.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/double.md`, section `doubledouble-hi-and-lo`.
    /// - Status: complete.
    #[must_use]
    pub const fn lo(self) -> f64 {
        self.lo
    }

    /// True when both parts are finite. Use it to find an overflow in a result.
    ///
    /// No _f32 form: the function tests `DoubleDouble` parts and returns a boolean.
    ///
    /// # How it fits
    ///
    /// The transforms, such as [`fft`](crate::fft), refuse an input that fails this test.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/double.md`, section `doubledouble-is_finite`.
    /// - Status: complete.
    #[must_use]
    pub const fn is_finite(self) -> bool {
        self.hi.is_finite() && self.lo.is_finite()
    }
}

impl From<f64> for DoubleDouble {
    fn from(v: f64) -> Self {
        Self { hi: v, lo: 0.0 }
    }
}

impl Neg for DoubleDouble {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            hi: -self.hi,
            lo: -self.lo,
        }
    }
}

impl Add for DoubleDouble {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        let s = two_sum(self.hi, b.hi);
        let t = two_sum(self.lo, b.lo);
        let s = quick_two_sum(s.hi, s.lo + t.hi);
        quick_two_sum(s.hi, s.lo + t.lo)
    }
}

impl Sub for DoubleDouble {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + -b
    }
}

impl Mul for DoubleDouble {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let p = two_product(self.hi, b.hi);
        quick_two_sum(p.hi, p.lo + (self.hi * b.lo + self.lo * b.hi))
    }
}

impl Div for DoubleDouble {
    type Output = Self;
    fn div(self, b: Self) -> Self {
        let first = self.hi / b.hi;
        let rest = self - b * Self::from(first);
        let second = rest.hi / b.hi;
        let rest = rest - b * Self::from(second);
        let sum = quick_two_sum(first, second);
        sum + Self::from(rest.hi / b.hi)
    }
}
