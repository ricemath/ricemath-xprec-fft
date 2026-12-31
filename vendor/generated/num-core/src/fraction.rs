//! The type [`Fraction`]: one exact fraction of two `i128` integers.
//!
//! A `Fraction` is always reduced, its denominator is above 0 and zero is `0/1`. An operation
//! gives `None` when the exact reduced result does not fit, or when it divides by 0. It never
//! gives a wrapped or a rounded value. The crate has no error type: a library makes its own error
//! from `None`.
use crate::Float;
use core::cmp::Ordering;
use core::fmt;

/// The magnitude of `i128::MIN`.
const MIN_MAGNITUDE: u128 = i128::MIN.unsigned_abs();
/// The magnitude of `i128::MAX`.
const MAX_MAGNITUDE: u128 = i128::MAX.unsigned_abs();
/// The low 64 bits of a `u128`.
const LOW: u128 = 0xffff_ffff_ffff_ffff;

/// A sign and two coprime magnitudes (denominator above 0).
#[derive(Clone, Copy)]
struct Parts {
    neg: bool,
    n: u128,
    d: u128,
}

/// A 256-bit magnitude as (high, low).
type Wide = (u128, u128);

/// Greatest common divisor; `gcd(0, b)` is `b`.
const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// The exact product of two `u128` values.
const fn mul_wide(a: u128, b: u128) -> Wide {
    let (a1, a0) = (a >> 64, a & LOW);
    let (b1, b0) = (b >> 64, b & LOW);
    let (p00, p01, p10, p11) = (a0 * b0, a0 * b1, a1 * b0, a1 * b1);
    let mid = (p00 >> 64) + (p01 & LOW) + (p10 & LOW);
    (
        p11 + (p01 >> 64) + (p10 >> 64) + (mid >> 64),
        (p00 & LOW) | (mid << 64),
    )
}

/// Sum of two wide values that cannot overflow 256 bits.
fn add_wide(a: Wide, b: Wide) -> Wide {
    let (lo, carry) = a.1.overflowing_add(b.1);
    (a.0 + b.0 + u128::from(carry), lo)
}

/// Difference `a - b` of two wide values with `a >= b`.
fn sub_wide(a: Wide, b: Wide) -> Wide {
    let (lo, borrow) = a.1.overflowing_sub(b.1);
    (a.0 - b.0 - u128::from(borrow), lo)
}

/// A wide value shifted left by `k` bits; the caller keeps the result below 2^256.
const fn shl_wide(n: u128, k: u64) -> Wide {
    if k == 0 {
        (0, n)
    } else if k < 128 {
        (n >> (128 - k), n << k)
    } else {
        (n << (k - 128), 0)
    }
}

/// Divides a wide value by `d` (above 0): the wide quotient and the remainder.
const fn divrem_wide(value: Wide, d: u128) -> (Wide, u128) {
    let (mut qh, mut ql, mut rem) = (0_u128, 0_u128, 0_u128);
    let mut i = 256_u32;
    while i > 0 {
        i -= 1;
        let bit = if i >= 128 {
            (value.0 >> (i - 128)) & 1
        } else {
            (value.1 >> i) & 1
        };
        let carry = rem >> 127;
        rem = (rem << 1) | bit;
        let mut q = 0;
        if carry == 1 || rem >= d {
            rem = rem.wrapping_sub(d);
            q = 1;
        }
        if i >= 128 {
            qh |= q << (i - 128);
        } else {
            ql |= q << i;
        }
    }
    ((qh, ql), rem)
}

/// Compares `a/b` with `c/d` (all above 0) by quotient and remainder steps.
const fn cmp_magnitude(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    loop {
        let (q1, q2) = (a / b, c / d);
        if q1 < q2 {
            return Ordering::Less;
        }
        if q1 > q2 {
            return Ordering::Greater;
        }
        let (r1, r2) = (a % b, c % d);
        if r1 == 0 && r2 == 0 {
            return Ordering::Equal;
        }
        if r1 == 0 {
            return Ordering::Less;
        }
        if r2 == 0 {
            return Ordering::Greater;
        }
        // r1/b < r2/d exactly when d/r2 < b/r1.
        (a, b, c, d) = (d, r2, b, r1);
    }
}

/// Rounds the positive value `n/d` to `p` significant bits, ties to even.
///
/// Returns the integer `q` (exactly `p` bits), the exponent of the leading bit before rounding and
/// the exponent after rounding (one more when the rounding carries).
fn round_to_bits(n: u128, d: u128, p: u32) -> (u128, i64, i64) {
    let ln = i64::from(128 - n.leading_zeros());
    let ld = i64::from(128 - d.leading_zeros());
    let k = i64::from(p) - (ln - ld);
    let (value, divisor) = if k >= 0 {
        (shl_wide(n, k.unsigned_abs()), d)
    } else {
        ((0, n), d << k.unsigned_abs())
    };
    let ((_, whole), rem) = divrem_wide(value, divisor);
    let extra = i64::from(128 - whole.leading_zeros()) - i64::from(p);
    let (mut q, up) = if extra == 1 {
        let q = whole >> 1;
        (q, whole & 1 == 1 && (rem != 0 || q & 1 == 1))
    } else {
        let half = divisor - rem;
        (whole, rem > half || (rem == half && whole & 1 == 1))
    };
    let before = i64::from(p) - 1 - (k - extra);
    q += u128::from(up);
    if q == 1_u128 << p {
        (q >> 1, before, before + 1)
    } else {
        (q, before, before)
    }
}

/// An exact fraction of two `i128` integers.
///
/// The value is always reduced, the denominator is above 0 and zero is `0/1`. The numerator has
/// the full `i128` range (`i128::MIN` too); the denominator is 1 to `i128::MAX`. There are no
/// operator traits: an overflow must stay visible, so each operation gives an `Option`.
///
/// # How it fits
///
/// `Fraction` is not a [`Scalar`](crate::Scalar), [`Real`](crate::Real) or [`Float`]. It is an
/// exact value that several libraries can pass to each other. Use [`Fraction::to_float`] to leave
/// the exact world, and [`Fraction::from_float_exact`] to enter it.
///
/// # Examples
///
/// ```
/// use ricemath_core::Fraction;
/// let x = Fraction::new(6, -4).unwrap();
/// assert_eq!((x.numer(), x.denom()), (-3, 2));
/// assert_eq!(x.to_string(), "-3/2");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fraction {
    num: i128,
    den: i128,
}

impl Fraction {
    /// The value 0, stored as `0/1`.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// The value 1, stored as `1/1`.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// Makes a fraction from reduced magnitudes, or `None` when a part does not fit.
    const fn build(neg: bool, n: u128, d: u128) -> Option<Self> {
        if n == 0 {
            return Some(Self::ZERO);
        }
        if d > MAX_MAGNITUDE || n > MIN_MAGNITUDE || (n == MIN_MAGNITUDE && !neg) {
            return None;
        }
        let num = if neg {
            0_i128.wrapping_sub_unsigned(n)
        } else {
            0_i128.wrapping_add_unsigned(n)
        };
        Some(Self {
            num,
            den: 0_i128.wrapping_add_unsigned(d),
        })
    }

    /// The sign and the magnitudes of this value.
    const fn parts(self) -> Parts {
        Parts {
            neg: self.num < 0,
            n: self.num.unsigned_abs(),
            d: self.den.unsigned_abs(),
        }
    }

    /// Makes the reduced fraction `num/den`.
    ///
    /// # Usage
    ///
    /// The result is `None` when `den` is 0, or when a reduced part does not fit: the
    /// denominator `i128::MIN` is such a case. A negative denominator moves its sign to the
    /// numerator. This function is `const`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// let x = Fraction::new(6, -4).unwrap();
    /// assert_eq!((x.numer(), x.denom()), (-3, 2));
    /// assert!(Fraction::new(1, 0).is_none());
    /// const THIRD: Option<Fraction> = Fraction::new(1, 3);
    /// assert!(THIRD.is_some());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::from_int`], [`Fraction::numer`], [`Fraction::denom`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#construction.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let (n, d) = (num.unsigned_abs(), den.unsigned_abs());
        let g = gcd(n, d);
        Self::build((num < 0) != (den < 0), n / g, d / g)
    }

    /// Makes the fraction `n/1`.
    ///
    /// # Usage
    ///
    /// This always works, also for `i128::MIN`. This function is `const`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert_eq!(Fraction::from_int(-7).denom(), 1);
    /// assert_eq!(Fraction::from_int(0), Fraction::ZERO);
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::new`], [`Fraction::is_integer`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#construction.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn from_int(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    /// The numerator of the reduced value (it has the sign of the value).
    ///
    /// # Usage
    ///
    /// Read this with [`Fraction::denom`]. This function is `const`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert_eq!(Fraction::new(-6, 4).unwrap().numer(), -3);
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::denom`], [`Fraction::new`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#accessors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn numer(self) -> i128 {
        self.num
    }

    /// The denominator of the reduced value (always above 0).
    ///
    /// # Usage
    ///
    /// Read this with [`Fraction::numer`]. This function is `const`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert_eq!(Fraction::new(6, -4).unwrap().denom(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::numer`], [`Fraction::new`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#accessors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn denom(self) -> i128 {
        self.den
    }

    /// Whether the value is 0.
    ///
    /// # Usage
    ///
    /// This function is `const`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert!(Fraction::new(0, -5).unwrap().is_zero());
    /// assert!(!Fraction::ONE.is_zero());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::is_positive`], [`Fraction::ZERO`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#accessors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    /// Whether the value is above 0.
    ///
    /// # Usage
    ///
    /// Zero is not positive. This function is `const`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert!(Fraction::ONE.is_positive());
    /// assert!(!Fraction::ZERO.is_positive());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::is_zero`], [`Fraction::checked_neg`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#accessors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn is_positive(self) -> bool {
        self.num > 0
    }

    /// Whether the value is a whole number.
    ///
    /// # Usage
    ///
    /// This function is `const`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert!(Fraction::new(6, 3).unwrap().is_integer());
    /// assert!(!Fraction::new(1, 3).unwrap().is_integer());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::from_int`], [`Fraction::denom`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#accessors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.den == 1
    }

    /// The exact sum, or `None` when the reduced sum does not fit.
    ///
    /// # Usage
    ///
    /// Common factors of the denominators are cancelled first and the middle values are wide, so
    /// `None` means only that the reduced result does not fit.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// let a = Fraction::new(1, 3).unwrap();
    /// let b = Fraction::new(1, 6).unwrap();
    /// assert_eq!(a.checked_add(b), Fraction::new(1, 2));
    /// assert!(Fraction::from_int(i128::MAX).checked_add(Fraction::ONE).is_none());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::checked_sub`], [`Fraction::checked_mul`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#addition-and-subtraction.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        Self::add_parts(self.parts(), other.parts())
    }

    /// The exact difference, or `None` when the reduced difference does not fit.
    ///
    /// # Usage
    ///
    /// The rules are those of [`Fraction::checked_add`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// let a = Fraction::new(1, 2).unwrap();
    /// let b = Fraction::new(1, 3).unwrap();
    /// assert_eq!(a.checked_sub(b), Fraction::new(1, 6));
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::checked_add`], [`Fraction::checked_neg`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#addition-and-subtraction.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        let b = other.parts();
        Self::add_parts(self.parts(), Parts { neg: !b.neg, ..b })
    }

    /// Adds two values given as sign and magnitudes.
    fn add_parts(a: Parts, b: Parts) -> Option<Self> {
        let g = gcd(a.d, b.d);
        let (a_rest, b_rest) = (a.d / g, b.d / g);
        let p = mul_wide(a.n, b_rest);
        let q = mul_wide(b.n, a_rest);
        let (neg, t) = if a.neg == b.neg {
            (a.neg, add_wide(p, q))
        } else if p >= q {
            (a.neg, sub_wide(p, q))
        } else {
            (b.neg, sub_wide(q, p))
        };
        if t == (0, 0) {
            return Some(Self::ZERO);
        }
        let (_, rem) = divrem_wide(t, g);
        let g2 = gcd(g, rem);
        let ((high, low), _) = divrem_wide(t, g2);
        if high != 0 {
            return None;
        }
        Self::build(neg, low, (a.d / g2).checked_mul(b_rest)?)
    }

    /// The product of `a/b` and `c/d` for magnitudes, cancelling before it multiplies.
    fn mul_parts(neg: bool, (a, b): (u128, u128), (c, d): (u128, u128)) -> Option<Self> {
        let (g1, g2) = (gcd(a, d), gcd(c, b));
        let n = (a / g1).checked_mul(c / g2)?;
        let den = (b / g2).checked_mul(d / g1)?;
        Self::build(neg, n, den)
    }

    /// The exact product, or `None` when the reduced product does not fit.
    ///
    /// # Usage
    ///
    /// Common factors are cancelled before the multiplication, so a product that fits after
    /// reduction is found even when the plain product of the parts would overflow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// let big = i128::MAX;
    /// let a = Fraction::new(big, 3).unwrap();
    /// let b = Fraction::new(3, big).unwrap();
    /// assert_eq!(a.checked_mul(b), Some(Fraction::ONE));
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::checked_div`], [`Fraction::checked_powi`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#multiplication-and-division.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let (a, b) = (self.parts(), other.parts());
        Self::mul_parts(a.neg != b.neg, (a.n, a.d), (b.n, b.d))
    }

    /// The exact quotient, or `None` for a division by 0 or when the reduced quotient does not fit.
    ///
    /// # Usage
    ///
    /// The quotient is worked out directly, not as a product with the reciprocal, so
    /// `i128::MIN / i128::MIN` is 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// let a = Fraction::new(1, 2).unwrap();
    /// let b = Fraction::new(1, 4).unwrap();
    /// assert_eq!(a.checked_div(b), Some(Fraction::from_int(2)));
    /// assert!(a.checked_div(Fraction::ZERO).is_none());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::recip`], [`Fraction::checked_mul`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#multiplication-and-division.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn checked_div(self, other: Self) -> Option<Self> {
        let (a, b) = (self.parts(), other.parts());
        if b.n == 0 {
            return None;
        }
        Self::mul_parts(a.neg != b.neg, (a.n, a.d), (b.d, b.n))
    }

    /// The negative value, or `None` for `i128::MIN` over 1 (its negative does not fit).
    ///
    /// # Usage
    ///
    /// Every other value has a negative.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert_eq!(Fraction::ONE.checked_neg(), Some(Fraction::from_int(-1)));
    /// assert!(Fraction::from_int(i128::MIN).checked_neg().is_none());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::checked_sub`], [`Fraction::recip`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#negation-and-reciprocal.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn checked_neg(self) -> Option<Self> {
        let a = self.parts();
        Self::build(!a.neg, a.n, a.d)
    }

    /// The reciprocal `den/num`, or `None` for 0 or when the result does not fit.
    ///
    /// # Usage
    ///
    /// The sign stays on the numerator. The reciprocal of `i128::MIN` over 1 does not fit.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert_eq!(Fraction::new(-2, 3).unwrap().recip(), Fraction::new(-3, 2));
    /// assert!(Fraction::ZERO.recip().is_none());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::checked_div`], [`Fraction::checked_powi`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#negation-and-reciprocal.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn recip(self) -> Option<Self> {
        let a = self.parts();
        if a.n == 0 {
            return None;
        }
        Self::build(a.neg, a.d, a.n)
    }

    /// The exact power with an `i32` exponent, or `None` when it does not fit or divides by 0.
    ///
    /// # Usage
    ///
    /// The exponent 0 gives 1, also for the value 0. A negative exponent of 0 gives `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// let x = Fraction::new(2, 3).unwrap();
    /// assert_eq!(x.checked_powi(3), Fraction::new(8, 27));
    /// assert_eq!(x.checked_powi(-2), Fraction::new(9, 4));
    /// assert!(Fraction::from_int(10).checked_powi(39).is_none());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::checked_mul`], [`Fraction::recip`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#integer-power.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn checked_powi(self, exp: i32) -> Option<Self> {
        let a = self.parts();
        if exp < 0 && a.n == 0 {
            return None;
        }
        let (mut base_n, mut base_d) = if exp < 0 { (a.d, a.n) } else { (a.n, a.d) };
        let mut left = exp.unsigned_abs();
        let (mut n, mut d) = (1_u128, 1_u128);
        while left > 0 {
            if left & 1 == 1 {
                n = n.checked_mul(base_n)?;
                d = d.checked_mul(base_d)?;
            }
            left >>= 1;
            if left > 0 {
                base_n = base_n.checked_mul(base_n)?;
                base_d = base_d.checked_mul(base_d)?;
            }
        }
        Self::build(a.neg && exp & 1 == 1, n, d)
    }

    /// Rounds the value once to a float: to nearest, ties to even, by integer division.
    ///
    /// # Usage
    ///
    /// The result is `None` below the smallest normal number and above the largest finite number
    /// of `T`; the value 0 gives 0. No two rounded floats are ever divided. For `f32` the small end
    /// can be reached (for example `1/i128::MAX`); the large end cannot, because every `i128`
    /// is below the largest `f32`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// let third = Fraction::new(1, 3).unwrap();
    /// assert_eq!(third.to_float::<f64>(), Some(1.0 / 3.0));
    /// assert_eq!(third.to_float::<f32>(), Some(1.0_f32 / 3.0));
    /// assert_eq!(Fraction::new(1, i128::MAX).unwrap().to_float::<f32>(), None);
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::from_float_exact`], [`Float`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#conversion-to-a-float.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn to_float<T: Float>(self) -> Option<T> {
        if self.num == 0 {
            return Some(T::ZERO);
        }
        let p = T::MANTISSA_DIGITS;
        let exp_bits = if p == 24 { 8_u32 } else { 11 };
        let bias = (1_i64 << (exp_bits - 1)) - 1;
        let a = self.parts();
        let (q, before, after) = round_to_bits(a.n, a.d, p);
        if before < 1 - bias || after > bias {
            return None;
        }
        let biased = u64::try_from(after + bias).ok()?;
        let mantissa = u64::try_from(q - (1_u128 << (p - 1))).ok()?;
        let sign = u64::from(a.neg) << (p - 1 + exp_bits);
        Some(T::from_bits_u64(sign | (biased << (p - 1)) | mantissa))
    }

    /// The exact value of a finite float, or `None` when it does not fit.
    ///
    /// # Usage
    ///
    /// NaN and the infinities give `None`. A value needs a numerator below 2^127 in magnitude
    /// and a denominator that is a power of two up to 2^126. Both zeros give 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::Fraction;
    /// assert_eq!(Fraction::from_float_exact(0.75_f64), Fraction::new(3, 4));
    /// assert_eq!(Fraction::from_float_exact(-2.0_f32), Some(Fraction::from_int(-2)));
    /// assert!(Fraction::from_float_exact(f64::NAN).is_none());
    /// assert!(Fraction::from_float_exact(1.0e-300_f64).is_none());
    /// ```
    ///
    /// # See also
    ///
    /// [`Fraction::to_float`], [`Fraction::new`].
    ///
    /// # References
    ///
    /// Method: docs/methods/fraction.md#conversion-from-a-float.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn from_float_exact<T: Float>(x: T) -> Option<Self> {
        let p = T::MANTISSA_DIGITS;
        let exp_bits = if p == 24 { 8_u32 } else { 11 };
        let bias = (1_i64 << (exp_bits - 1)) - 1;
        let raw = x.to_bits_u64();
        let neg = (raw >> (p - 1 + exp_bits)) & 1 == 1;
        let field = i64::try_from((raw >> (p - 1)) & ((1_u64 << exp_bits) - 1)).ok()?;
        let fraction = raw & ((1_u64 << (p - 1)) - 1);
        if field == (1_i64 << exp_bits) - 1 {
            return None;
        }
        let (mut m, mut e) = if field == 0 {
            (u128::from(fraction), 1 - bias - i64::from(p - 1))
        } else {
            (
                u128::from(fraction | (1_u64 << (p - 1))),
                field - bias - i64::from(p - 1),
            )
        };
        if m == 0 {
            return Some(Self::ZERO);
        }
        if e >= 0 {
            if i64::from(m.leading_zeros()) < e {
                return None;
            }
            return Self::build(neg, m << e, 1);
        }
        let strip = i64::from(m.trailing_zeros()).min(-e);
        m >>= strip;
        e += strip;
        if -e > 126 {
            return None;
        }
        Self::build(neg, m, 1_u128 << (-e))
    }
}

impl Default for Fraction {
    /// The value 0 (`0/1`).
    fn default() -> Self {
        Self::ZERO
    }
}

impl From<i64> for Fraction {
    /// The exact whole number.
    fn from(n: i64) -> Self {
        Self::from_int(i128::from(n))
    }
}

impl Ord for Fraction {
    /// The exact order, by quotient and remainder steps; no product can overflow.
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b) = (self.parts(), other.parts());
        match (self.num.cmp(&0), other.num.cmp(&0)) {
            (x, y) if x != y => x.cmp(&y),
            (Ordering::Equal, _) => Ordering::Equal,
            (Ordering::Less, _) => cmp_magnitude(b.n, b.d, a.n, a.d),
            _ => cmp_magnitude(a.n, a.d, b.n, b.d),
        }
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Fraction {
    /// `p` for a whole number, else `p/q`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}
