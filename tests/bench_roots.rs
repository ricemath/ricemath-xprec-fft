//! Times the forward transform of 4,096 points. Run with
//! `cargo test --release --test bench_roots -- --ignored --nocapture`. It is not a pass/fail test.

use ricemath_xprec_fft::{ComplexDouble, Direction, DoubleDouble, fft, fft_scratch_len};
use std::io::Write;
use std::time::Instant;

#[test]
#[ignore = "timing run; prints the time per call"]
fn bench_forward_4096() {
    let n: usize = 4096;
    let zero = ComplexDouble {
        re: DoubleDouble::from(0.0),
        im: DoubleDouble::from(0.0),
    };
    let mut x = vec![zero; n];
    for (j, v) in x.iter_mut().enumerate() {
        let j = u32::try_from(j).unwrap_or(0);
        v.re = DoubleDouble::from(f64::from(j % 17) - 8.0);
        v.im = DoubleDouble::from(f64::from(j % 5));
    }
    let mut out = vec![zero; n];
    let Ok(len) = fft_scratch_len(n) else {
        return;
    };
    let mut scratch = vec![zero; len];
    let rounds: u32 = 50;
    let start = Instant::now();
    for _ in 0..rounds {
        if fft(&x, Direction::Forward, &mut out, &mut scratch).is_err() {
            return;
        }
    }
    let per = start.elapsed().as_secs_f64() / f64::from(rounds);
    let _ = writeln!(
        std::io::stdout(),
        "fft n = {n}: {:.3} ms per call over {rounds} calls",
        per * 1e3
    );
}
