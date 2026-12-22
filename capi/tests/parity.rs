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
                    let x = vec![DoubleDouble::ONE; n];
                    let mut out = vec![DoubleDouble::ZERO; n];
                    let mut scratch =
                        vec![unit(0, 1).unwrap(); convolve_scratch_len(n, 1).unwrap()];
                    convolve(&x, &[DoubleDouble::ONE], &mut out, &mut scratch).unwrap();
                    assert_eq!(out, x);
                }
            });
        }
    });
}
