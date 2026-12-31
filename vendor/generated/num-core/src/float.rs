//! The trait [`Float`]: the permanent bound for `f32` and `f64` only.
//!
//! It adds bit, exponent and next-float tools to [`BaseFloat`] and [`Real`]. A dual number never
//! has it.
use crate::{
    BaseFloat, Real, Scalar,
    scalar::{operations, sealed},
};
/// A marker for `f32` and `f64` only, with tools for the inside of a float: bits, exponent and
/// the next float.
///
/// This set never grows. Use it when a function cannot work with dual numbers. A
/// [`Dual`](crate::Dual) is never a `Float`.
///
/// # How it fits
///
/// It is [`BaseFloat`] plus [`Real`], so it also has everything in [`Scalar`]. The method
/// `mul_add` is a
/// [fused multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation#Fused_multiply%E2%80%93add)
/// and `ln_gamma` is the logarithm of the [gamma function](https://en.wikipedia.org/wiki/Gamma_function).
///
pub trait Float: BaseFloat + Real + crate::measured::MeasuredFloat {
    operations!(to_f64(self) -> f64: "Converts exactly to f64.");
    /// Converts an index, rounding to the target precision.
    fn from_usize(x: usize) -> Self {
        let n = x
            .to_be_bytes()
            .into_iter()
            .fold(0_u64, |v, b| (v << 8) | u64::from(b));
        let shift = (64 - n.leading_zeros()).saturating_sub(Self::MANTISSA_DIGITS);
        let mut significand = n >> shift;
        if shift > 0 {
            let tail = n & ((1_u64 << shift) - 1);
            let half = 1_u64 << (shift - 1);
            significand += u64::from(tail > half || (tail == half && significand & 1 != 0));
        }
        let mut value = significand
            .to_be_bytes()
            .into_iter()
            .fold(Self::ZERO, |v, b| {
                v * Self::from_u32(256) + Self::from(u16::from(b))
            });
        for _ in 0..shift {
            value *= Self::TWO;
        }
        value
    }
    operations!(mul_add(self, a: Self, b: Self) -> Self: "Fused multiply and add with one rounding.");
    operations!(ln_gamma(self) -> Self: "Natural logarithm of the absolute gamma function.");
    operations!(frexp(self) -> (Self, i32): "Splits a value into a significand and a power-of-two exponent.");
    operations!(ldexp(self, exponent: i32) -> Self: "Multiplies by a power of two.");
    operations!(next_up(self) -> Self: "Next representable value toward positive infinity.");
    operations!(next_down(self) -> Self: "Next representable value toward negative infinity.");
    operations!(to_bits_u64(self) -> u64: "Raw bits, zero-extended for f32.");
    operations!(from_bits_u64(bits: u64) -> Self: "Reconstructs raw bits; f32 uses the low 32 bits.");
}
/// Rounds to the nearest f32, ties to even, overflowing to infinity.
///
/// The bits are those of an f64-to-f32 cast. Integer narrowing keeps that
/// result without a truncating cast: a NaN keeps its sign and high payload
/// bits and is quiet; a subnormal f64 is too small and becomes a signed zero.
#[must_use]
fn round_to_f32(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = u32::from((bits >> 63) != 0) << 31;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    f32::from_bits(match exponent {
        0 => sign,
        0x7ff => sign | 0x7f80_0000 | nan_or_inf_mantissa(fraction),
        _ => finite_bits(sign, exponent, fraction),
    })
}
/// An all-ones exponent is infinity when the fraction is zero, otherwise a quiet NaN.
#[must_use]
fn nan_or_inf_mantissa(fraction: u64) -> u32 {
    if fraction == 0 {
        return 0;
    }
    let high = fraction >> 29;
    (u32::try_from(high).unwrap_or(0) & 0x007f_ffff) | 0x0040_0000
}
/// A finite normal f64, shifted into an f32 field.
#[must_use]
fn finite_bits(sign: u32, exponent: u64, fraction: u64) -> u32 {
    let unbiased = i32::from(u16::try_from(exponent).unwrap_or(0)) - 1023;
    if unbiased > 127 {
        return sign | 0x7f80_0000;
    }
    let significand = (1_u64 << 52) | fraction;
    if unbiased >= -126 {
        return normal_bits(sign, unbiased, significand);
    }
    let rounded = round_ties_even(significand, -unbiased - 97);
    if rounded >= (1_u64 << 23) {
        return sign | (1_u32 << 23);
    }
    sign | u32::try_from(rounded).unwrap_or(0)
}
/// Normal f32 field, including a carry into the next exponent.
#[must_use]
fn normal_bits(sign: u32, unbiased: i32, significand: u64) -> u32 {
    let mut rounded = round_ties_even(significand, 29);
    let mut biased = unbiased + 127;
    if rounded >= (1_u64 << 24) {
        rounded >>= 1;
        biased += 1;
    }
    if biased >= 255 {
        return sign | 0x7f80_0000;
    }
    let mantissa = u32::try_from(rounded & 0x007f_ffff).unwrap_or(0);
    let exponent = u32::try_from(biased).unwrap_or(0) << 23;
    sign | exponent | mantissa
}
/// Shift right and round ties to even. A shift of 64 or more is below a half ulp.
#[must_use]
fn round_ties_even(value: u64, shift: i32) -> u64 {
    if !(1..64).contains(&shift) {
        return u64::from(shift <= 0) * value;
    }
    let shift_u = u32::try_from(shift).unwrap_or(63);
    let main = value >> shift_u;
    let lost = value & ((1_u64 << shift_u) - 1);
    let half = 1_u64 << (shift_u - 1);
    let increment = u64::from(lost > half || (lost == half && (main & 1) == 1));
    main + increment
}
fn identity(x: f64) -> f64 {
    x
}
macro_rules! unary {
    ($($name:ident => $lib:ident),* $(,)?) => {$(fn $name(self) -> Self { libm::$lib(self) })*};
}
macro_rules! primitive {
    ($t:ident, $narrow:ident, $bits:ty, [$atan2:ident, $hypot:ident, $pow:ident, $copysign:ident, $floor:ident, $ceil:ident, $round:ident, $fma:ident, $lgamma:ident, $frexp:ident, $ldexp:ident, $nextafter:ident], $($name:ident => $lib:ident),*) => {
        impl sealed::Sealed for $t {}
        impl Real for $t {}
        impl Scalar for $t {
            type Base = Self;
            type Work = f64;
            const ZERO: Self = 0.0; const ONE: Self = 1.0; const TWO: Self = 2.0;
            const HALF: Self = 0.5; const PI: Self = core::$t::consts::PI;
            fn from_f64(x: f64) -> Self { $narrow(x) }
            fn from_base(x: Self) -> Self { x }
            fn value(self) -> Self { self }
            fn to_work(self) -> f64 { f64::from(self) }
            fn from_work(x: f64) -> Self { $narrow(x) }
            fn chain(self, value: Self, _: Self) -> Self { value }
            fn chain2(self, _: Self, value: Self, _: Self, _: Self) -> Self { value }
            unary!($($name => $lib),*);
            fn atan2(self, other: Self) -> Self { libm::$atan2(self, other) }
            fn hypot(self, other: Self) -> Self { libm::$hypot(self, other) }
            fn powf(self, other: Self) -> Self { libm::$pow(self, other) }
        }
        impl BaseFloat for $t {
            const EPSILON: Self = Self::EPSILON; const MAX: Self = Self::MAX;
            const MIN_POSITIVE: Self = Self::MIN_POSITIVE; const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;
            const NAN: Self = Self::NAN; const INFINITY: Self = Self::INFINITY;
            const NEG_INFINITY: Self = Self::NEG_INFINITY; const TAU: Self = core::$t::consts::TAU;
            const FRAC_PI_2: Self = core::$t::consts::FRAC_PI_2; const LN_10: Self = core::$t::consts::LN_10;
            fn from_u32(x: u32) -> Self { let [a,b,c,d] = x.to_be_bytes();
                Self::from(u16::from_be_bytes([a,b])) * 65536.0 + Self::from(u16::from_be_bytes([c,d])) }
            fn is_nan(self) -> bool { self.is_nan() }
            fn is_finite(self) -> bool { self.is_finite() }
            fn is_sign_negative(self) -> bool { self.is_sign_negative() }
            fn copysign(self, other: Self) -> Self { libm::$copysign(self, other) }
            fn floor(self) -> Self { libm::$floor(self) }
            fn ceil(self) -> Self { libm::$ceil(self) }
            fn round(self) -> Self { libm::$round(self) }
            fn min(self, other: Self) -> Self { if self < other { self } else { other } }
            fn max(self, other: Self) -> Self { if self > other { self } else { other } }
        }
        impl Float for $t {
            fn to_f64(self) -> f64 { f64::from(self) }
            fn mul_add(self, a: Self, b: Self) -> Self { libm::$fma(self, a, b) }
            fn ln_gamma(self) -> Self { libm::$lgamma(self) }
            fn frexp(self) -> (Self, i32) { libm::$frexp(self) }
            fn ldexp(self, exponent: i32) -> Self { libm::$ldexp(self, exponent) }
            fn next_up(self) -> Self { libm::$nextafter(self, Self::INFINITY) }
            fn next_down(self) -> Self { libm::$nextafter(self, Self::NEG_INFINITY) }
            fn to_bits_u64(self) -> u64 { u64::from(self.to_bits()) }
            fn from_bits_u64(bits: u64) -> Self { let bytes = bits.to_le_bytes();
                let mut raw = [0; core::mem::size_of::<$bits>()];
                for (out, byte) in raw.iter_mut().zip(bytes) { *out = byte; }
                Self::from_bits(<$bits>::from_le_bytes(raw)) }
        }
    };
}
primitive!(f32, round_to_f32, u32, [atan2f, hypotf, powf, copysignf, floorf, ceilf, roundf, fmaf, lgammaf, frexpf, ldexpf, nextafterf],
    abs => fabsf, sqrt => sqrtf, cbrt => cbrtf, exp => expf, exp_m1 => expm1f, ln => logf, ln_1p => log1pf, log2 => log2f, log10 => log10f, sin => sinf, cos => cosf, tan => tanf, asin => asinf, acos => acosf, atan => atanf, sinh => sinhf, cosh => coshf, tanh => tanhf, asinh => asinhf, acosh => acoshf, atanh => atanhf, erf => erff, erfc => erfcf
);
primitive!(f64, identity, u64, [atan2, hypot, pow, copysign, floor, ceil, round, fma, lgamma, frexp, ldexp, nextafter],
    abs => fabs, sqrt => sqrt, cbrt => cbrt, exp => exp, exp_m1 => expm1, ln => log, ln_1p => log1p, log2 => log2, log10 => log10, sin => sin, cos => cos, tan => tan, asin => asin, acos => acos, atan => atan, sinh => sinh, cosh => cosh, tanh => tanh, asinh => asinh, acosh => acosh, atanh => atanh, erf => erf, erfc => erfc
);
