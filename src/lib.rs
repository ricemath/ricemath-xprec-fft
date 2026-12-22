//! Fourier transform, convolution, chirp z-transform and deconvolution with about 32 decimal digits, in pairs of f64 numbers, for work where f64 loses all digits. With uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has type `DoubleDouble` with `+`, `-`, `*` and `/`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod double;
mod error;
mod fourier;
mod products;
mod turn;
mod unfold;

pub use double::DoubleDouble;
pub use error::Error;
pub use fourier::{ComplexVariance, Direction, fft, fft_scratch_len, fft_u, irfft, rfft, rfft_u};
pub use products::{convolve, convolve_scratch_len, convolve_u, czt, czt_scratch_len, czt_u};
pub use turn::{ComplexDouble, unit};
pub use unfold::{deconvolve, deconvolve_scratch_len, deconvolve_u};
