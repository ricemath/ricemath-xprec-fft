//! Fixture and uncertainty parity at the C boundary.
extern crate ricemath_xprec_fft as rust;
extern crate self as ricemath_xprec_fft;

include!("bridge/harness.rs");

#[cfg(test)]
#[path = "../../tests/fourier.rs"]
mod fourier;

#[test]
fn four_threads_use_independent_buffers() {
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for n in [1, 3, 8, 17] {
                    let zero = ComplexDouble {
                        re: DoubleDouble::ZERO,
                        im: DoubleDouble::ZERO,
                    };
                    let x = vec![zero; n];
                    let mut out = x.clone();
                    let mut scratch = vec![zero; fft_scratch_len(n).unwrap()];
                    let mut variance = vec![
                        ComplexVariance {
                            re: 0.0,
                            im: 0.0,
                            cov: 0.0
                        };
                        n
                    ];
                    fft_u(
                        &x,
                        Direction::Forward,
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
