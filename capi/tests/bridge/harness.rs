extern crate ricemath_xprec_fft as rust;
extern crate self as ricemath_xprec_fft;

pub use bridge::{
    convolve, convolve_u, czt, czt_u, deconvolve, deconvolve_u, fft, fft_u, irfft, rfft, rfft_u,
};
pub use rust::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error, convolve_scratch_len,
    czt_scratch_len, deconvolve_scratch_len, fft_scratch_len, unit,
};

/// Calls the C exports and checks their results against Rust.
#[cfg(test)]
#[path = "mod.rs"]
pub mod bridge;
