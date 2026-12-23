//! C parity through the existing unfold tests.
extern crate ricemath_xprec_fft as rust;
extern crate self as ricemath_xprec_fft;

include!("bridge/harness.rs");

#[cfg(test)]
#[path = "../../tests/unfold.rs"]
mod unfold;
