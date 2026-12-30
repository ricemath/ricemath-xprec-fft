//! Guide example: the plain call and the call with an uncertainty, side by side.

use std::io::Write;

use ricemath_xprec_fft::{
    fft_scratch_len, rfft, rfft_u, ComplexDouble, ComplexVariance, DoubleDouble,
};

fn main() {
    let mut o = std::io::stdout();
    let zero = ComplexDouble {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    };
    let x = [DoubleDouble::ONE; 4];
    let mut scratch = vec![zero; fft_scratch_len(4).unwrap_or(0)];
    let mut out = [zero; 3];
    let _ = rfft(&x, &mut out, &mut scratch);
    let _ = writeln!(o, "plain: sum = {}", out[0].re.hi());

    let mut var = [ComplexVariance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    }; 3];
    let _ = rfft_u(&x, &[[0.5, 0.0]], &mut out, &mut var, &mut scratch);
    let _ = writeln!(
        o,
        "uncertain: sum = {} std_dev = {}",
        out[0].re.hi(),
        var[0].re.sqrt()
    );
    let _ = rfft_u(&x, &[[0.0, 0.0]], &mut out, &mut var, &mut scratch);
    let _ = writeln!(o, "exact: std_dev = {}", var[0].re.sqrt());
    let bad = rfft_u(&x, &[[-1.0, 0.0]], &mut out, &mut var, &mut scratch);
    if let Err(e) = bad {
        let _ = writeln!(o, "bad std_dev: {e}");
    }
}
