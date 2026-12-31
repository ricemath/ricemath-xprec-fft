//! The input types: an integer that `f64` cannot hold is refused, and a pair equals its fraction.

use ricemath_xprec_fft::{ExactNumber, Fraction};

#[test]
fn integer_two_pow_53_plus_one_is_refused_for_f64() {
    assert_eq!((9_007_199_254_740_992_i64 + 1).to_f64(), None);
}

#[test]
fn pair_one_third_equals_fraction_one_third() {
    assert_eq!((1_i64, 3_i64).to_fraction(), Fraction::new(1, 3));
}
