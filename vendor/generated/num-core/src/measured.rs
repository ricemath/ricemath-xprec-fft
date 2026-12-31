//! Uncertain-number types: an input with a standard deviation, an output with a warning, and the
//! errors. No propagation code is here. There is no `Plain` error variant: a plain error type
//! belongs to a library. A library may re-export these types later in place of its local type.

use crate::scalar::sealed;
use core::fmt;

/// The sealed bound of [`Measured`]: `f32` and `f64` only.
///
/// Its names all start with `measured_`, so a library trait that has `sqrt`, `zero` or `from_f64`
/// can take it as a supertrait with no ambiguous method name. [`Float`](crate::Float) has it as a
/// supertrait. Outside types cannot implement it.
pub trait MeasuredFloat: sealed::Sealed + Copy + PartialOrd {
    /// The value 0, for the standard deviation of an exact value.
    const MEASURED_ZERO: Self;
    /// Returns `true` when `self` is finite and not negative.
    fn measured_std_dev_is_valid(self) -> bool;
    /// Makes the float nearest to `f`, or `None` when `Fraction::to_float` gives `None`.
    fn measured_from_fraction(f: crate::Fraction) -> Option<Self>;
}

macro_rules! measured_float {
    ($($t:ty),*) => {$(
        impl MeasuredFloat for $t {
            const MEASURED_ZERO: Self = 0.0;
            fn measured_std_dev_is_valid(self) -> bool {
                self.is_finite() && self >= 0.0
            }
            fn measured_from_fraction(f: crate::Fraction) -> Option<Self> {
                f.to_float::<$t>()
            }
        }
    )*};
}
measured_float!(f32, f64);

/// A value with its standard deviation. The fields are private; read them with
/// [`Measured::value`] and [`Measured::std_dev`]. The layout is the C struct `rm_measured`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: MeasuredFloat> Measured<T> {
    /// Makes a measured value. The value is not checked here: the function that receives it checks the range.
    ///
    /// # Usage
    ///
    /// Call it on `f32` or `f64` values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::measured::Measured;
    /// let m = Measured::new(1.5_f64, 0.25).unwrap();
    /// assert_eq!(m.value(), 1.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`]
    ///
    /// # Errors
    ///
    /// Returns `BadStdDev` when `std_dev` is negative, infinite or NaN.
    ///
    /// # References
    ///
    /// Method: docs/methods/measured.md#constructors.
    /// This repository defines it; no outside source is used.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.measured_std_dev_is_valid() {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Makes a measured value with standard deviation 0.
    ///
    /// # Usage
    ///
    /// Call it on `f32` or `f64` values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::measured::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`]
    ///
    /// # References
    ///
    /// Method: docs/methods/measured.md#constructors.
    /// This repository defines it; no outside source is used.
    pub const fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::MEASURED_ZERO,
        }
    }

    /// Makes a measured value from an exact fraction, with standard deviation 0.
    ///
    /// The value is `f.to_float()`, rounded one time to nearest. A `std_dev` of 0 means "no
    /// measurement uncertainty". It does not mean the value equals the fraction: the value can
    /// differ from the fraction by one rounding, for example 1/3.
    ///
    /// # Usage
    ///
    /// Call it on `f32` or `f64` values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::{measured::Measured, Fraction};
    /// let third = Fraction::new(1, 3).unwrap();
    /// let m = Measured::<f64>::from_fraction(third).unwrap();
    /// assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    /// assert_eq!(m.std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`], [`crate::Fraction::to_float`]
    ///
    /// # Errors
    ///
    /// Returns `None` when `to_float` gives `None` for the fraction, for example `1/i128::MAX`,
    /// which is below the smallest normal `f32`. No fraction is above the largest finite `f32`,
    /// because the numerator is an `i128`; `i128::MAX/1` gives `Some` with the correctly rounded
    /// value. It is not a `From`
    /// conversion because this can fail.
    ///
    /// # References
    ///
    /// Method: docs/methods/measured.md#constructors.
    /// This repository defines it; no outside source is used.
    #[must_use]
    pub fn from_fraction(f: crate::Fraction) -> Option<Self> {
        let value = T::measured_from_fraction(f)?;
        Some(Self {
            value,
            std_dev: T::MEASURED_ZERO,
        })
    }
}

macro_rules! measured_constant {
    ($($t:ty),*) => {$(
        impl Measured<$t> {
            /// Makes a measured value in a `const` item. The rule is the same as [`Measured::new`]:
            /// `std_dev` must be finite and not negative.
            ///
            /// A bad `std_dev` panics. In a `const` item this panic is a build error. Use
            /// [`Measured::new`] for numbers that come at run time, because it returns an error.
            /// The value is not checked, as in `new`.
            ///
            /// # Usage
            ///
            /// Call it in a `const` item, with a literal or another constant.
            ///
            /// # Examples
            ///
            /// ```
            /// use ricemath_core::measured::Measured;
            /// const M: Measured<f64> = Measured::<f64>::constant(6.91, 0.02);
            /// assert_eq!(M.std_dev(), 0.02);
            /// ```
            ///
            /// A negative standard deviation is a build error in a `const` item:
            ///
            /// ```compile_fail
            /// use ricemath_core::measured::Measured;
            /// const M: Measured<f64> = Measured::<f64>::constant(1.0, -0.5);
            /// ```
            ///
            /// A NaN standard deviation is a build error in a `const` item:
            ///
            /// ```compile_fail
            /// use ricemath_core::measured::Measured;
            /// const M: Measured<f32> = Measured::<f32>::constant(1.0, f32::NAN);
            /// ```
            ///
            /// # See also
            ///
            /// [`Measured::new`], [`Measured::exact`]
            ///
            /// # Panics
            ///
            /// Panics when `std_dev` is negative, infinite or NaN.
            ///
            /// # References
            ///
            /// Method: docs/methods/measured.md#constructors.
            /// This repository defines it; no outside source is used.
            pub const fn constant(value: $t, std_dev: $t) -> Self {
                if !(std_dev.is_finite() && std_dev >= 0.0) {
                    panic!("Measured::constant: std_dev must be finite and not negative");
                }
                Self { value, std_dev }
            }
        }
    )*};
}
measured_constant!(f32, f64);

impl<T: Copy> Measured<T> {
    /// Returns the value.
    ///
    /// # Usage
    ///
    /// Call it on `f32` or `f64` values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::measured::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`]
    ///
    /// # References
    ///
    /// Method: docs/methods/measured.md#accessors.
    /// This repository defines it; no outside source is used.
    pub const fn value(&self) -> T {
        self.value
    }

    /// Returns the standard deviation.
    ///
    /// # Usage
    ///
    /// Call it on `f32` or `f64` values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::measured::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`]
    ///
    /// # References
    ///
    /// Method: docs/methods/measured.md#accessors.
    /// This repository defines it; no outside source is used.
    pub const fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarningKind {
    /// An input is near the limit of its range.
    NearLimit,
    /// An input is outside the range of the data behind a formula.
    OutsideCalibration,
}

/// A warning on an output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
            WarningKind::OutsideCalibration => write!(f, "outside_calibration: {}", self.input),
        }
    }
}

/// An output with its standard deviation and an optional warning.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The warning, if any.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// The reason an output is not available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

impl core::error::Error for Unavailable {}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error type of the uncertain-number functions.
///
/// There is no variant for a plain error. A library keeps its own error enum and makes it from this
/// one with `From`:
///
/// ```
/// use ricemath_core::measured::{Measured, UncertainError};
///
/// enum LibError {
///     Plain,
///     Uncertain(UncertainError),
/// }
/// impl From<UncertainError> for LibError {
///     fn from(e: UncertainError) -> Self {
///         Self::Uncertain(e)
///     }
/// }
/// fn make(sd: f64) -> Result<Measured<f64>, LibError> {
///     Ok(Measured::new(1.0, sd)?)
/// }
/// assert!(make(0.5).is_ok());
/// assert!(matches!(make(-1.0), Err(LibError::Uncertain(_))));
/// let _ = LibError::Plain;
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The name of the input; empty when not known.
        input: &'static str,
    },
    /// A correlation matrix is not valid.
    BadCorrelation {
        /// Why.
        reason: &'static str,
    },
    /// An output is not available.
    Unavailable(Unavailable),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}
