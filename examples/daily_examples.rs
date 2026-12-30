//! Three examples from daily work: rain totals, mean power and an unblurred reading.

use std::io::Write;

use ricemath_xprec_fft::{
    ComplexDouble, DoubleDouble, convolve, convolve_scratch_len, deconvolve, deconvolve_scratch_len,
    fft_scratch_len, rfft,
};

const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

fn list<const N: usize>(v: [f64; N]) -> [DoubleDouble; N] {
    v.map(DoubleDouble::from)
}

fn main() {
    let mut o = std::io::stdout();

    // Example 1: rain in mm for six days; the total of each window of three days.
    let rain = list([2.0, 0.0, 5.0, 1.0, 0.0, 3.0]);
    let window = list([1.0, 1.0, 1.0]);
    let mut total = [DoubleDouble::ZERO; 8];
    let mut scratch = vec![ZERO; convolve_scratch_len(6, 3).unwrap_or(0)];
    let _ = convolve(&rain, &window, &mut total, &mut scratch);
    let _ = writeln!(o, "rain totals (mm):");
    for t in &total[2..6] {
        let _ = writeln!(o, "  {:.1}", t.hi());
    }

    // Example 2: power in kW read each hour for eight hours; the mean is the first bin over 8.
    let power = list([1.0, 2.0, 3.0, 4.0, 4.0, 3.0, 2.0, 1.0]);
    let mut spectrum = [ZERO; 5];
    let mut scratch = vec![ZERO; fft_scratch_len(8).unwrap_or(0)];
    let _ = rfft(&power, &mut spectrum, &mut scratch);
    let _ = writeln!(o, "sum of power (kW): {:.1}", spectrum[0].re.hi());
    let _ = writeln!(o, "mean power (kW): {:.3}", spectrum[0].re.hi() / 8.0);

    // Example 3: a sensor mixes each reading (in volts) with the one before; undo it.
    let blurred = list([2.2, 1.6, 2.6, 3.6]);
    let filter = list([0.6, 0.4, 0.0, 0.0]);
    let mut sharp = [DoubleDouble::ZERO; 4];
    let mut scratch = vec![ZERO; deconvolve_scratch_len(4).unwrap_or(0)];
    let growth = deconvolve(&blurred, &filter, &mut sharp, &mut scratch);
    let _ = writeln!(o, "sharp readings (V):");
    for s in &sharp {
        let _ = writeln!(o, "  {:.6}", s.hi());
    }
    let _ = writeln!(o, "noise growth: {}", growth.is_ok());
}
