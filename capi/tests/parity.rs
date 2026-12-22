//! Fixture and uncertainty parity at the C boundary.
extern crate ricemath_xprec_fft as rust;
extern crate self as ricemath_xprec_fft;

use bridge::{
    convolve, convolve_u, czt, czt_u, deconvolve, deconvolve_u, fft, fft_u, irfft, rfft, rfft_u,
};
use rust::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error, convolve_scratch_len,
    czt_scratch_len, deconvolve_scratch_len, fft_scratch_len, unit,
};

#[cfg(test)]
mod bridge;
#[cfg(test)]
#[path = "../../tests/fourier.rs"]
mod fourier;
#[cfg(test)]
#[path = "../../tests/products.rs"]
mod products;
#[cfg(test)]
#[path = "../../tests/unfold.rs"]
mod unfold;

#[test]
fn four_threads_use_independent_buffers() {
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for n in [1, 3, 8, 17] {
                    let zero = ricemath_xprec_fft::ComplexDouble {
                        re: ricemath_xprec_fft::DoubleDouble::ZERO,
                        im: ricemath_xprec_fft::DoubleDouble::ZERO,
                    };
                    let x = vec![zero; n];
                    let mut out = x.clone();
                    let mut scratch = vec![zero; ricemath_xprec_fft::fft_scratch_len(n).unwrap()];
                    let mut variance = vec![
                        ricemath_xprec_fft::ComplexVariance {
                            re: 0.0,
                            im: 0.0,
                            cov: 0.0
                        };
                        n
                    ];
                    bridge::fft_u(
                        &x,
                        ricemath_xprec_fft::Direction::Forward,
                        &[[0.5, 0.25]],
                        &mut out,
                        &mut variance,
                        &mut scratch,
                    )
                    .unwrap();
                }
            });
        }
    });
}
