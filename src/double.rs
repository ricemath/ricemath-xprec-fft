//! Double-double numbers: the exact sum of two `f64`, about 32 decimal digits.

use core::ops::{Add, Div, Mul, Neg, Sub};

/// An unevaluated sum `hi + lo` of two `f64`, where `lo` is at most half a unit in the last place
/// of `hi`.
///
/// Sum, difference, product and quotient have a relative error of at most `2^-102` when no part
/// overflows or underflows. The range is that of `f64`; a result outside it has a part that is not
/// finite. Products below about `1e-290` lose digits.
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

    /// The number `hi + lo`, for any two values.
    ///
    /// # Examples
    /// ```
    /// use ricemath_xprec_fft::DoubleDouble;
    /// let x = DoubleDouble::new(1.0, 1e-20);
    /// assert_eq!((x.hi(), x.lo()), (1.0, 1e-20));
    /// assert_eq!((x - DoubleDouble::ONE).hi(), 1e-20);
    /// ```
    #[must_use]
    pub fn new(hi: f64, lo: f64) -> Self {
        two_sum(hi, lo)
    }

    /// The part with the larger size: the `f64` nearest to the number.
    #[must_use]
    pub const fn hi(self) -> f64 {
        self.hi
    }

    /// The rest.
    #[must_use]
    pub const fn lo(self) -> f64 {
        self.lo
    }

    /// True when both parts are finite.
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
