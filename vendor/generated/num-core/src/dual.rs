//! Copy dual numbers with a fixed number of first derivatives.
use crate::{BaseFloat, Real, Scalar, rules, scalar::sealed};
use core::f64::consts::{LN_2, LN_10, PI};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A number that carries its value and `N` slopes (first derivatives) through every calculation.
///
/// Use it when you need the exact slope of a formula, not only its value. Make the inputs with
/// [`Dual::variable`], run the formula with `+ - * /` and the [`Scalar`] functions, then read the
/// result with [`Dual::value`] and [`Dual::parts`]. The type is `Copy`, has no ordering and never
/// allocates. The method is forward-mode
/// [automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation) with
/// [dual numbers](https://en.wikipedia.org/wiki/Dual_number).
///
/// # How it fits
///
/// A dual number is a [`Real`] and a [`Scalar`], but never a [`Float`](crate::Float). A function that is generic
/// over [`Scalar`] or [`Real`] works for `f32`, `f64` and `Dual` with one body.
///
/// ```compile_fail
/// use ricemath_core::{Dual, Float};
/// fn float<T: Float>(_: T) {}
/// float(Dual::<f64, 1>::constant(1.0));
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Dual<T, const N: usize> {
    value: T,
    parts: [T; N],
}

impl<T: BaseFloat, const N: usize> Dual<T, N> {
    /// Builds a dual number from a value and its slopes, when you already know the slopes.
    /// # Usage
    /// Supply one part per independent variable.
    /// # How it fits
    /// For a clean start, [`Self::variable`] and [`Self::constant`] are easier.
    /// Read the result back with [`Self::value`] and [`Self::parts`].
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::new(2.0_f64, [3.0]).parts(), &[3.0]);
    /// ```
    /// # See also
    /// [`Self::constant`], [`Self::variable`].
    /// # References
    /// Method: docs/methods/dual.md#constructors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn new(value: T, parts: [T; N]) -> Self {
        Self { value, parts }
    }
    /// Lifts a plain number into a dual calculation. All slopes are zero.
    /// # Usage
    /// Lift a constant into a dual calculation.
    /// # How it fits
    /// It is the partner of [`Self::variable`], which gives one slope the value one.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::<f32, 2>::constant(2.0).parts(), &[0.0, 0.0]);
    /// ```
    /// # See also
    /// [`Self::new`].
    /// # References
    /// Method: docs/methods/dual.md#constructors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub fn constant(value: T) -> Self {
        Self::new(value, [T::ZERO; N])
    }
    /// Makes a variable: slope number `index` is one and the other slopes are zero.
    /// It returns `None` for an invalid index.
    /// # Usage
    /// Indices must lie in `0..N`, including when `N` is zero.
    /// # How it fits
    /// Use one variable for each input and [`Self::constant`] for fixed numbers.
    /// After the formula, read the slopes with [`Self::parts`].
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::<f64, 1>::variable(2.0, 0), Some(Dual::new(2.0, [1.0])));
    /// ```
    /// # See also
    /// [`Self::constant`].
    /// # References
    /// Method: docs/methods/dual.md#constructors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub fn variable(value: T, index: usize) -> Option<Self> {
        let mut result = Self::constant(value);
        *result.parts.get_mut(index)? = T::ONE;
        Some(result)
    }
    /// Reads the `N` slopes (first derivatives) of the number.
    /// # Usage
    /// Inspect derivatives in seed index order.
    /// # How it fits
    /// The plain value is in [`Self::value`]. The inputs come from [`Self::variable`].
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::new(1.0_f64, [2.0]).parts(), &[2.0]);
    /// ```
    /// # See also
    /// [`Self::value`].
    /// # References
    /// Method: docs/methods/dual.md#accessors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn parts(&self) -> &[T; N] {
        &self.parts
    }
    /// Reads the plain value, without the slopes.
    /// # Usage
    /// Read the plain result of a dual calculation.
    /// # How it fits
    /// It pairs with [`Self::parts`]. The value has the same bits as the same calculation on plain
    /// floats.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::<f64, 0>::constant(2.0).value(), 2.0);
    /// ```
    /// # See also
    /// [`Self::parts`].
    /// # References
    /// Method: docs/methods/dual.md#accessors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub const fn value(self) -> T {
        self.value
    }
    /// Applies the [chain rule](https://en.wikipedia.org/wiki/Chain_rule) for a function of one
    /// number. Use it to add a function that this crate does not have.
    /// # Usage
    /// Supply the function value and its derivative at this value.
    /// Each slope is multiplied by the derivative. Inactive (zero) slopes stay zero.
    /// # How it fits
    /// [`Self::chain2`] does the same for two numbers. The [`Scalar`] functions of a dual number
    /// are built on this rule.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// assert_eq!(Dual::new(2.0_f64, [1.0]).chain(4.0, 4.0).parts(), &[4.0]);
    /// ```
    /// # See also
    /// [`Self::chain2`].
    /// # References
    /// Method: docs/methods/dual.md#chain-rule-for-one-input.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn chain(self, value: T, derivative: T) -> Self {
        Self::new(value, self.parts.map(|p| rules::scale(p, derivative)))
    }
    /// Applies the [chain rule](https://en.wikipedia.org/wiki/Chain_rule) for a function of two
    /// numbers. Use it to add a function of two inputs that this crate does not have.
    /// # Usage
    /// Supply the result value and the left and right partial derivatives.
    /// Inactive (zero) slopes are skipped.
    /// # How it fits
    /// It is the two-input form of [`Self::chain`]. The operators `+ - * /` and the functions
    /// `atan2`, `hypot` and `powf` of [`Scalar`] use it on a dual number.
    /// # Examples
    /// ```
    /// use ricemath_core::Dual;
    /// let a = Dual::new(2.0_f64, [1.0]);
    /// assert_eq!(a.chain2(a, 4.0, 1.0, 1.0).parts(), &[2.0]);
    /// ```
    /// # See also
    /// [`Self::chain`].
    /// # References
    /// Method: docs/methods/dual.md#chain-rule-for-two-inputs.
    /// This repository derives it; no outside source is used.
    #[must_use]
    pub fn chain2(self, other: Self, value: T, left: T, right: T) -> Self {
        let mut parts = self.parts;
        for (part, other) in parts.iter_mut().zip(other.parts) {
            *part = rules::combine(*part, other, left, right);
        }
        Self::new(value, parts)
    }
}

impl<T: BaseFloat, const N: usize> Add for Dual<T, N> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        self.chain2(rhs, self.value + rhs.value, T::ONE, T::ONE)
    }
}
impl<T: BaseFloat, const N: usize> Sub for Dual<T, N> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self.chain2(rhs, self.value - rhs.value, T::ONE, -T::ONE)
    }
}
impl<T: BaseFloat, const N: usize> Mul for Dual<T, N> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        self.chain2(rhs, self.value * rhs.value, rhs.value, self.value)
    }
}
impl<T: BaseFloat, const N: usize> Div for Dual<T, N> {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        let value = self.value / rhs.value;
        self.chain2(rhs, value, T::ONE / rhs.value, -value / rhs.value)
    }
}
impl<T: BaseFloat, const N: usize> Neg for Dual<T, N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.value, self.parts.map(Neg::neg))
    }
}

impl<T: BaseFloat<Work = f64>, const N: usize> Dual<T, N> {
    fn to_work(self) -> Dual<f64, N> {
        Dual::new(self.value.to_work(), self.parts.map(T::to_work))
    }
    fn from_work(work: Dual<f64, N>) -> Self {
        Self::new(T::from_work(work.value), work.parts.map(T::from_work))
    }
}

impl<T: BaseFloat<Work = f64>, const N: usize> sealed::Sealed for Dual<T, N> {}
impl<const N: usize> Real for Dual<f32, N> {}
impl<const N: usize> Real for Dual<f64, N> {}

// Each function calls the base function once for the value. The derivative is made in f64 and
// rounded once; `chain` keeps inactive parts at zero.
macro_rules! unary {
    ($($name:ident => |$w:ident| $d:expr),* $(,)?) => {$(
        fn $name(self) -> Self {
            let $w = self.value.to_work();
            self.chain(self.value.$name(), T::from_work($d))
        }
    )*};
}
fn nan_at(bad: bool, d: f64) -> f64 {
    if bad { f64::NAN } else { d }
}

impl<T: BaseFloat<Work = f64>, const N: usize> Scalar for Dual<T, N> {
    type Base = T;
    type Work = Dual<f64, N>;
    const ZERO: Self = Self::new(T::ZERO, [T::ZERO; N]);
    const ONE: Self = Self::new(T::ONE, [T::ZERO; N]);
    const TWO: Self = Self::new(T::TWO, [T::ZERO; N]);
    const HALF: Self = Self::new(T::HALF, [T::ZERO; N]);
    const PI: Self = Self::new(T::PI, [T::ZERO; N]);
    fn from_f64(x: f64) -> Self {
        Self::constant(T::from_f64(x))
    }
    fn from_base(x: T) -> Self {
        Self::constant(x)
    }
    fn value(self) -> T {
        self.value
    }
    fn to_work(self) -> Dual<f64, N> {
        Self::to_work(self)
    }
    fn from_work(x: Dual<f64, N>) -> Self {
        Self::from_work(x)
    }
    fn chain(self, value: T, derivative: T) -> Self {
        Self::chain(self, value, derivative)
    }
    fn chain2(self, other: Self, value: T, left: T, right: T) -> Self {
        Self::chain2(self, other, value, left, right)
    }
    unary!(
        abs => |w| if w > 0.0 { 1.0 } else if w < 0.0 { -1.0 } else { f64::NAN },
        sqrt => |w| nan_at(w == 0.0, 0.5 / Scalar::sqrt(w)),
        cbrt => |w| nan_at(w == 0.0, 1.0 / (3.0 * Scalar::cbrt(w * w))),
        exp => |w| Scalar::exp(w),
        exp_m1 => |w| Scalar::exp(w),
        ln => |w| nan_at(w == 0.0 || w == f64::INFINITY, 1.0 / w),
        ln_1p => |w| nan_at(w + 1.0 == 0.0 || w == f64::INFINITY, 1.0 / (1.0 + w)),
        log2 => |w| nan_at(w == 0.0 || w == f64::INFINITY, 1.0 / (w * LN_2)),
        log10 => |w| nan_at(w == 0.0 || w == f64::INFINITY, 1.0 / (w * LN_10)),
        sin => |w| Scalar::cos(w),
        cos => |w| -Scalar::sin(w),
        tan => |w| 1.0 / (Scalar::cos(w) * Scalar::cos(w)),
        asin => |w| nan_at(!(w > -1.0 && w < 1.0), 1.0 / Scalar::sqrt((1.0 - w) * (1.0 + w))),
        acos => |w| nan_at(!(w > -1.0 && w < 1.0), -1.0 / Scalar::sqrt((1.0 - w) * (1.0 + w))),
        atan => |w| 1.0 / (1.0 + w * w),
        sinh => |w| Scalar::cosh(w),
        cosh => |w| Scalar::sinh(w),
        tanh => |w| 1.0 / (Scalar::cosh(w) * Scalar::cosh(w)),
        asinh => |w| 1.0 / Scalar::hypot(1.0, w),
        acosh => |w| nan_at(w <= 1.0, 1.0 / Scalar::sqrt((w - 1.0) * (w + 1.0))),
        atanh => |w| nan_at(!(w > -1.0 && w < 1.0), 1.0 / ((1.0 - w) * (1.0 + w))),
        erf => |w| 2.0 / Scalar::sqrt(PI) * Scalar::exp(-w * w),
        erfc => |w| -2.0 / Scalar::sqrt(PI) * Scalar::exp(-w * w),
    );
    fn atan2(self, other: Self) -> Self {
        let (y, x) = (self.value.to_work(), other.value.to_work());
        let h = Scalar::hypot(x, y);
        let cut = y == 0.0 && x <= 0.0;
        let d = |n: f64| T::from_work(nan_at(cut, n / (h * h)));
        self.chain2(other, self.value.atan2(other.value), d(x), d(-y))
    }
    fn hypot(self, other: Self) -> Self {
        let (x, y) = (self.value.to_work(), other.value.to_work());
        let h = Scalar::hypot(x, y);
        let d = |n: f64| T::from_work(nan_at(h == 0.0, n / h));
        self.chain2(other, self.value.hypot(other.value), d(x), d(y))
    }
    fn powf(self, other: Self) -> Self {
        let (x, y) = (self.value.to_work(), other.value.to_work());
        let constant = other.parts.iter().all(|p| *p == T::ZERO);
        let base = if y == 0.0 {
            0.0
        } else if x != 0.0 || y > 1.0 {
            y * Scalar::powf(x, y - 1.0)
        } else {
            nan_at(!(constant && y - 1.0 == 0.0), 1.0)
        };
        let positive = x > 0.0;
        let exponent = nan_at(!positive, Scalar::powf(x, y) * Scalar::ln(x));
        self.chain2(
            other,
            self.value.powf(other.value),
            T::from_work(base),
            T::from_work(exponent),
        )
    }
}

// Pin both work conversion signatures before the Scalar implementation is added.
const _: fn(Dual<f32, 0>) -> Dual<f64, 0> = Dual::to_work;
const _: fn(Dual<f64, 0>) -> Dual<f32, 0> = Dual::from_work;
const _: fn(Dual<f64, 0>) -> Dual<f64, 0> = Dual::to_work;
const _: fn(Dual<f64, 0>) -> Dual<f64, 0> = Dual::from_work;

#[cfg(test)]
mod tests {
    use super::Dual;
    use crate::Scalar;

    fn polynomial<const N: usize>(x: Dual<f64, N>) -> Dual<f64, N> {
        x * x * Dual::constant(1.000_000_000_000_000_2)
            + x * Dual::constant(-2.0)
            + Dual::constant(1.0)
    }

    #[test]
    fn class_one_widens_value_and_derivatives_then_rounds_once() {
        let x = Dual::new(1.0_f32, [1.0, 0.25, -3.0]);
        let work = x.to_work();
        assert_eq!(work, Dual::new(f64::from(x.value), x.parts.map(f64::from)));
        let actual = Dual::<f32, 3>::from_work(polynomial(work));
        let a = 1.000_000_000_000_000_2;
        let b = -2.0;
        let v = f64::from(x.value);
        let value = v * v * a + v * b + 1.0;
        assert_eq!(actual.value.to_bits(), f32::from_work(value).to_bits());
        assert_ne!(actual.value, 0.0);
        assert!(actual.parts.iter().all(|part| *part != 0.0));
        for (part, seed) in actual.parts.iter().zip(x.parts) {
            let derivative =
                ((f64::from(seed) * v + f64::from(seed) * v) * a) + f64::from(seed) * b;
            assert_eq!(part.to_bits(), f32::from_work(derivative).to_bits());
        }
        let wide = Dual::new(1.5_f64, [f64::from_bits(1), -0.0]);
        let roundtrip = Dual::<f64, 2>::from_work(wide.to_work());
        assert_eq!(wide.value.to_bits(), roundtrip.value.to_bits());
        assert_eq!(
            wide.parts.map(f64::to_bits),
            roundtrip.parts.map(f64::to_bits)
        );
    }
}
