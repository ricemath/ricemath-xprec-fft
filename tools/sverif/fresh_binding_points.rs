//! Generate fresh binding inputs and exact Rust output bits.
//! Run from the repository root with:
//! `cargo run --offline --locked -q -p ricemath-xprec-fft-wasm --example fresh_binding_points`
//! Store stdout in `tests/sverif/generated/binding_points.jsonl`.
use ricemath_xprec_fft::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, convolve, convolve_scratch_len,
    convolve_u, czt, czt_scratch_len, czt_u, deconvolve, deconvolve_scratch_len, deconvolve_u, fft,
    fft_scratch_len, fft_u, irfft, rfft, rfft_u, unit,
};
use std::io::Write as _;

type Res<T> = Result<T, Box<dyn core::error::Error>>;
const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};
const NO_VAR: ComplexVariance = ComplexVariance {
    re: 0.0,
    im: 0.0,
    cov: 0.0,
};

fn flat_dd(v: &[DoubleDouble]) -> Vec<f64> {
    v.iter().flat_map(|d| [d.hi(), d.lo()]).collect()
}
fn flat_cx(v: &[ComplexDouble]) -> Vec<f64> {
    v.iter()
        .flat_map(|z| [z.re.hi(), z.re.lo(), z.im.hi(), z.im.lo()])
        .collect()
}
fn flat_var(v: &[ComplexVariance]) -> Vec<f64> {
    v.iter().flat_map(|v| [v.re, v.im, v.cov]).collect()
}
fn bits(v: &[f64]) -> String {
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn emit(
    out: &mut impl std::io::Write,
    name: &str,
    args: &str,
    v: &[f64],
    python: &[f64],
) -> Res<()> {
    writeln!(
        out,
        "{{\"function\":\"{name}\",\"args\":{args},\"bits\":\"{}\",\"python_bits\":\"{}\"}}",
        bits(v),
        bits(python)
    )?;
    Ok(())
}
fn same(out: &mut impl std::io::Write, name: &str, args: &str, v: &[f64]) -> Res<()> {
    emit(out, name, args, v, v)
}
// Integer arithmetic produces exact binary fractions and nonzero low parts.
fn sample(i: u32, j: u32) -> DoubleDouble {
    let hi = 0.5 + f64::from((i * 7919 + j * 104_729 + 173) % 65521) / 8192.0;
    let lo = f64::from((i * 13 + j * 7 + 1) % 31 + 1) * 2.0_f64.powi(-60);
    DoubleDouble::new(if j.is_multiple_of(3) { -hi } else { hi }, lo)
}
fn scalars(out: &mut impl std::io::Write, i: u32) -> Res<()> {
    let a = sample(i, 1);
    let b = sample(i, 2);
    let aa = flat_dd(&[a]);
    let bb = flat_dd(&[b]);
    same(out, "new", &format!("{aa:?}"), &aa)?;
    same(
        out,
        "from_float",
        &format!("[{}]", a.hi()),
        &flat_dd(&[DoubleDouble::from(a.hi())]),
    )?;
    let unary = format!("[{aa:?}]");
    same(out, "hi", &unary, &[a.hi()])?;
    same(out, "lo", &unary, &[a.lo()])?;
    same(
        out,
        "is_finite",
        &unary,
        &[f64::from(u8::from(a.is_finite()))],
    )?;
    same(out, "neg", &unary, &flat_dd(&[-a]))?;
    same(out, "sqrt", &unary, &flat_dd(&[a.sqrt()?]))?;
    for (name, result) in [
        ("add", a + b),
        ("sub", a - b),
        ("mul", a * b),
        ("div", a / b),
    ] {
        same(out, name, &format!("[{aa:?},{bb:?}]"), &flat_dd(&[result]))?;
    }
    let (k, n) = (u64::from(i) * 7919 + 13, u64::from(i) * 104_729 + 65537);
    same(out, "unit", &format!("[{k},{n}]"), &flat_cx(&[unit(k, n)?]))?;
    let z = ComplexDouble { re: a, im: b };
    let var = ComplexVariance {
        re: f64::from(i + 1) / 1_048_576.0,
        im: 0.000_003,
        cov: 0.0,
    };
    let vr = DoubleDouble::from(var.re);
    let vi = DoubleDouble::from(var.im);
    let norm = a * a + b * b;
    let amplitude = ((a * a * vr + b * b * vi) / norm).sqrt()?.hi();
    let phase = ((b * b * vr + a * a * vi) / (norm * norm)).sqrt()?.hi();
    let p = (amplitude, phase);
    same(
        out,
        "amplitude_phase_uncertainty",
        &format!("[{:?},{:?}]", flat_cx(&[z]), flat_var(&[var])),
        &[p.0, p.1],
    )?;
    Ok(())
}
fn lengths(out: &mut impl std::io::Write, i: u32) -> Res<()> {
    let n = usize::try_from(i + 1)?;
    let m = n + 3;
    for (name, args, result) in [
        ("fft_scratch_len", format!("[{n}]"), fft_scratch_len(n)?),
        (
            "convolve_scratch_len",
            format!("[{n},{m}]"),
            convolve_scratch_len(n, m)?,
        ),
        (
            "czt_scratch_len",
            format!("[{n},{m}]"),
            czt_scratch_len(n, m)?,
        ),
        (
            "deconvolve_scratch_len",
            format!("[{n}]"),
            deconvolve_scratch_len(n)?,
        ),
    ] {
        // The C boundary reserves two complex slots per output to stage values and variances.
        // wasm calls the Rust slice API without this C staging reserve.
        let count = match name {
            "convolve_scratch_len" => n + m - 1,
            "czt_scratch_len" => m,
            _ => n,
        };
        emit(
            out,
            name,
            &args,
            &[f64::from(u32::try_from(result)?)],
            &[f64::from(u32::try_from(result + 2 * count)?)],
        )?;
    }
    Ok(())
}
fn transforms(out: &mut impl std::io::Write, i: u32) -> Res<()> {
    let n = usize::try_from(2 + i % 15)?;
    let x: Vec<ComplexDouble> = (0..u32::try_from(n)?)
        .map(|j| ComplexDouble {
            re: sample(i, j + 1),
            im: sample(i + 50, j + 1),
        })
        .collect();
    let real: Vec<DoubleDouble> = x.iter().map(|z| z.re).collect();
    let sd: Vec<[f64; 2]> = (0..u32::try_from(n)?)
        .map(|j| {
            if i.is_multiple_of(10) {
                [0.0, 0.0]
            } else {
                [f64::from(i + j + 1) / 1024.0, 0.03125]
            }
        })
        .collect();
    let sr: Vec<f64> = sd.iter().map(|s| s[0]).collect();
    let complex_sd: Vec<f64> = sd.iter().flat_map(|s| *s).collect();
    let dir = if i.is_multiple_of(2) {
        Direction::Forward
    } else {
        Direction::Inverse
    };
    let sign = if i.is_multiple_of(2) { -1 } else { 1 };
    let mut work = vec![ZERO; fft_scratch_len(n)?];
    let mut value = vec![ZERO; n];
    fft(&x, dir, &mut value, &mut work)?;
    let args = format!("[{:?},{sign}]", flat_cx(&x));
    same(out, "fft", &args, &flat_cx(&value))?;
    let mut var = vec![NO_VAR; n];
    fft_u(&x, dir, &sd, &mut value, &mut var, &mut work)?;
    let mut all = flat_cx(&value);
    all.extend(flat_var(&var));
    same(
        out,
        "fft_u",
        &format!("[{:?},{sign},{complex_sd:?}]", flat_cx(&x)),
        &all,
    )?;
    let mut spectrum = vec![ZERO; n / 2 + 1];
    rfft(&real, &mut spectrum, &mut work)?;
    same(
        out,
        "rfft",
        &format!("[{:?}]", flat_dd(&real)),
        &flat_cx(&spectrum),
    )?;
    let mut restored = vec![DoubleDouble::ZERO; n];
    irfft(&spectrum, &mut restored, &mut work)?;
    same(
        out,
        "irfft",
        &format!("[{:?},{n}]", flat_cx(&spectrum)),
        &flat_dd(&restored),
    )?;
    let mut rv = vec![NO_VAR; spectrum.len()];
    let real_sd: Vec<[f64; 2]> = sr.iter().map(|s| [*s, 0.0]).collect();
    rfft_u(&real, &real_sd, &mut spectrum, &mut rv, &mut work)?;
    let mut all = flat_cx(&spectrum);
    all.extend(flat_var(&rv));
    same(
        out,
        "rfft_u",
        &format!("[{:?},{sr:?}]", flat_dd(&real)),
        &all,
    )?;
    chirps(out, i, &x, &sd, &complex_sd)?;
    products(out, i, &real, &sr)
}
fn chirps(
    out: &mut impl std::io::Write,
    i: u32,
    x: &[ComplexDouble],
    sd: &[[f64; 2]],
    complex_sd: &[f64],
) -> Res<()> {
    let n = x.len();
    let count = 3 + usize::try_from(i % 7)?;
    let start = f64::from(i + 1) / 2048.0;
    let step = if i.is_multiple_of(2) {
        0.0625
    } else {
        -0.03125
    };
    let mut work = vec![ZERO; czt_scratch_len(n, count)?];
    let mut value = vec![ZERO; count];
    let args = format!("[{:?},{start:?},{step:?},{count}]", flat_cx(x));
    czt(x, start, step, &mut value, &mut work)?;
    same(out, "czt", &args, &flat_cx(&value))?;
    let mut var = vec![NO_VAR; count];
    czt_u(x, start, step, sd, &mut value, &mut var, &mut work)?;
    let mut all = flat_cx(&value);
    all.extend(flat_var(&var));
    same(
        out,
        "czt_u",
        &format!(
            "[{:?},{start:?},{step:?},{count},{complex_sd:?}]",
            flat_cx(x)
        ),
        &all,
    )?;
    Ok(())
}
fn products(out: &mut impl std::io::Write, i: u32, a: &[DoubleDouble], sd: &[f64]) -> Res<()> {
    let b: Vec<DoubleDouble> = (0..3).map(|j| sample(i + 100, j)).collect();
    let n = a.len();
    let count = n + b.len() - 1;
    let mut work = vec![ZERO; convolve_scratch_len(n, b.len())?];
    let mut value = vec![DoubleDouble::ZERO; count];
    let args = format!("[{:?},{:?}]", flat_dd(a), flat_dd(&b));
    convolve(a, &b, &mut value, &mut work)?;
    same(out, "convolve", &args, &flat_dd(&value))?;
    let mut var = vec![0.0; count];
    let sb = [0.015_625];
    convolve_u(a, &b, sd, &sb, &mut value, &mut var, &mut work)?;
    let mut all = flat_dd(&value);
    let mut python = all.clone();
    all.extend(&var);
    python.extend(var.iter().map(|v| v.sqrt()));
    emit(
        out,
        "convolve_u",
        &format!("[{:?},{:?},[{sd:?},{sb:?}]]", flat_dd(a), flat_dd(&b)),
        &all,
        &python,
    )?;
    let mut h = vec![DoubleDouble::ZERO; n];
    if let Some(v) = h.first_mut() {
        *v = DoubleDouble::from(2.0 + f64::from(i) / 128.0);
    }
    if let Some(v) = h.get_mut(1) {
        *v = DoubleDouble::from(0.125);
    }
    let mut work = vec![ZERO; deconvolve_scratch_len(n)?];
    let mut value = vec![DoubleDouble::ZERO; n];
    let args = format!("[{:?},{:?}]", flat_dd(a), flat_dd(&h));
    let factor = deconvolve(a, &h, &mut value, &mut work)?;
    let mut all = flat_dd(&value);
    all.push(factor);
    same(out, "deconvolve", &args, &all)?;
    let mut var = vec![0.0; n];
    let factor = deconvolve_u(a, &h, sd, &mut value, &mut var, &mut work)?;
    let mut all = flat_dd(&value);
    all.push(factor);
    let mut python = all.clone();
    all.extend(&var);
    python.extend(var.iter().map(|v| v.sqrt()));
    emit(
        out,
        "deconvolve_u",
        &format!("[{:?},{:?},{sd:?}]", flat_dd(a), flat_dd(&h)),
        &all,
        &python,
    )
}
fn main() -> Res<()> {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for i in 0..50 {
        scalars(&mut out, i)?;
        lengths(&mut out, i)?;
        transforms(&mut out, i)?;
    }
    out.flush()?;
    Ok(())
}
