//! Quick start: add a tiny number to one and read it back.

use std::io::Write;

use ricemath_xprec_fft::DoubleDouble;

fn main() {
    let x = DoubleDouble::from(1.0) + DoubleDouble::from(1e-20);
    let tiny = x - DoubleDouble::ONE;
    let _ = writeln!(std::io::stdout(), "{:e}", tiny.hi());
}
