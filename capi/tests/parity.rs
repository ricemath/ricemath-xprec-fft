//! Fixture and uncertainty parity at the C boundary.
#[cfg(test)]
mod bridge;
#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;
#[cfg(test)]
#[path = "cases/fourier.rs"]
mod fourier;
#[cfg(test)]
#[path = "cases/products.rs"]
mod products;
#[cfg(test)]
#[path = "cases/unfold.rs"]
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
