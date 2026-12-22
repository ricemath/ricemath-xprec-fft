//! A smeared histogram that the same method in f64 cannot recover.

use std::io::Write;

use ricemath_xprec_fft::{ComplexDouble, DoubleDouble, deconvolve, deconvolve_scratch_len};

fn main() {
    let n = 64_usize;
    let width = 3.0_f64;
    let h: Vec<DoubleDouble> = (0..n)
        .map(|i| {
            let d = f64::from(u32::try_from(i.min(n - i)).unwrap_or(0));
            DoubleDouble::from((-d * d / (2.0 * width * width)).exp())
        })
        .collect();
    let truth: Vec<f64> = (0..n)
        .map(|i| if i == 3 || i == 4 { 6.0 } else { 1.0 })
        .collect();
    let y: Vec<DoubleDouble> = (0..n)
        .map(|k| {
            let mut acc = DoubleDouble::ZERO;
            for (i, t) in truth.iter().enumerate() {
                let w = h
                    .get((k + n - i) % n)
                    .copied()
                    .unwrap_or(DoubleDouble::ZERO);
                acc = acc + w * DoubleDouble::from(*t);
            }
            acc
        })
        .collect();
    let zero = ComplexDouble {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    };
    let mut out = vec![DoubleDouble::ZERO; n];
    let mut scratch = vec![zero; deconvolve_scratch_len(n).unwrap_or(0)];
    match deconvolve(&y, &h, &mut out, &mut scratch) {
        Ok(factor) => {
            let worst = out
                .iter()
                .zip(&truth)
                .map(|(v, t)| (v.hi() - t).abs())
                .fold(0.0_f64, f64::max);
            let _ = writeln!(
                std::io::stdout(),
                "spectral size ratio {factor:e}, largest error {worst:e}"
            );
        }
        Err(e) => {
            let _ = writeln!(std::io::stdout(), "error: {e}");
        }
    }
}
