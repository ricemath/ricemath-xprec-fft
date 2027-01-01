//! Fourier transform, convolution, chirp z-transform and deconvolution with about 32 decimal digits, in pairs of f64 numbers, for work where f64 loses all digits. With uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! Sample buffers use [`DoubleDouble`]. Number forms convert scalar parameters or results.
//!
//! [`czt_f32`] takes `f32` frequencies; [`deconvolve_f32`] returns an `f32` condition number.
//! [`czt_ratio`] takes integers and exact ratios ([`ExactNumber`]).
//!
//! For a system without the standard library, use this dependency line in `Cargo.toml`:
//!
//! ```toml
//! ricemath-xprec-fft = { version = "0.1.0", default-features = false }
//! ```
//!
//! The `std` feature is an empty marker; this crate uses `no_std` with or without it.
//!
//! The seed has type `DoubleDouble` with `+`, `-`, `*` and `/`. `PLAN.md` lists the functions that follow.
//!
//! # How it fits
//!
//! [`DoubleDouble`] is the number type. [`unit()`] gives roots of unity. [`fft`] is the base of the
//! other transforms: [`convolve`], [`czt`] and [`deconvolve`] call it. Each of them has a `_u`
//! form that adds variances, and a `_scratch_len` function that gives the size of the work buffer.
//! The method names link to the articles on the
//! [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform),
//! [convolution](https://en.wikipedia.org/wiki/Convolution),
//! [chirp Z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform) and
//! [deconvolution](https://en.wikipedia.org/wiki/Deconvolution).
#![no_std]
#![forbid(unsafe_code)]

mod double;
mod error;
mod fourier;
mod number;
mod products;
mod turn;
mod unfold;

pub use double::DoubleDouble;
pub use error::Error;
pub use fourier::{ComplexVariance, Direction, fft, fft_scratch_len, fft_u, irfft, rfft, rfft_u};
pub use number::{ExactNumber, Fraction};
pub use products::{
    convolve, convolve_scratch_len, convolve_u, czt, czt_f32, czt_ratio, czt_scratch_len, czt_u,
};
pub use turn::{ComplexDouble, unit};
pub use unfold::{deconvolve, deconvolve_f32, deconvolve_scratch_len, deconvolve_u};
