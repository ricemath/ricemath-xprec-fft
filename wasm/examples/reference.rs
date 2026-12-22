//! Prints the Rust results as hexadecimal bit patterns, for the Node replay in `wasm/js/test/`.
//!
//! Lines have the form `name<TAB>index<TAB>hex,hex,...`. The rows of `tests/fixtures/values.tsv`
//! and the generated uncertainty cases are the inputs. The Node script builds the same inputs.
use core::fmt::Write as _;
use ricemath_xprec_fft::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error, convolve, convolve_scratch_len,
    convolve_u, czt, czt_scratch_len, czt_u, deconvolve, deconvolve_scratch_len, deconvolve_u, fft,
    fft_scratch_len, fft_u, rfft, rfft_u,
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

fn at(c: &[f64], i: usize) -> f64 {
    c.get(i).copied().unwrap_or(0.0)
}
fn nums(text: &str) -> Res<Vec<f64>> {
    text.split(',')
        .filter(|t| !t.is_empty())
        .map(|t| Ok(t.parse::<f64>()?))
        .collect()
}
fn dds(v: &[f64]) -> Vec<DoubleDouble> {
    v.chunks(2)
        .map(|c| DoubleDouble::new(at(c, 0), at(c, 1)))
        .collect()
}
fn cxs(v: &[f64]) -> Vec<ComplexDouble> {
    v.chunks(4)
        .map(|c| ComplexDouble {
            re: DoubleDouble::new(at(c, 0), at(c, 1)),
            im: DoubleDouble::new(at(c, 2), at(c, 3)),
        })
        .collect()
}
fn flat_dd(v: &[DoubleDouble]) -> Vec<f64> {
    v.iter().flat_map(|d| [d.hi(), d.lo()]).collect()
}
fn flat_cx(v: &[ComplexDouble]) -> Vec<f64> {
    v.iter()
        .flat_map(|z| [z.re.hi(), z.re.lo(), z.im.hi(), z.im.lo()])
        .collect()
}
fn flat_var(v: &[ComplexVariance]) -> Vec<f64> {
    v.iter().flat_map(|w| [w.re, w.im, w.cov]).collect()
}
fn emit(out: &mut impl std::io::Write, name: &str, index: usize, v: &[f64]) -> Res<()> {
    let mut line = String::new();
    for (i, x) in v.iter().enumerate() {
        write!(
            line,
            "{}{:016x}",
            if i == 0 { "" } else { "," },
            x.to_bits()
        )?;
    }
    writeln!(out, "{name}\t{index}\t{line}")?;
    Ok(())
}
fn err_text(e: &Error) -> Vec<f64> {
    match e {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => {
            name.bytes().map(f64::from).collect()
        }
        _ => Vec::new(),
    }
}

/// The generated samples: the same formula is in the Node script.
fn sample(i: usize, k: usize) -> f64 {
    f64::from(u32::try_from((i * 37 + k * 11 + 5) % 17).unwrap_or(0)) / 8.0 - 1.0
}
fn gen_std(i: usize) -> f64 {
    f64::from(u32::try_from((i * 5 + 3) % 7).unwrap_or(0)) / 16.0
}

fn fixtures(out: &mut impl std::io::Write) -> Res<()> {
    let text = include_str!("../../tests/fixtures/values.tsv");
    let mut index = std::collections::HashMap::<&str, usize>::new();
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        let (name, args) = (*c.first().ok_or("row")?, *c.get(1).ok_or("row")?);
        let a: Vec<&str> = args.split(';').collect();
        let i = index.entry(name).or_insert(0);
        let res = match name {
            "dft" => dft_row(&a)?,
            "rfft" => {
                let x = dds(&nums(a.first().ok_or("arg")?)?);
                let mut o = vec![ZERO; x.len() / 2 + 1];
                rfft(&x, &mut o, &mut vec![ZERO; fft_scratch_len(x.len())?])?;
                flat_cx(&o)
            }
            "convolve" => {
                let x = dds(&nums(a.first().ok_or("arg")?)?);
                let y = dds(&nums(a.get(1).ok_or("arg")?)?);
                let mut o = vec![DoubleDouble::ZERO; x.len() + y.len() - 1];
                convolve(
                    &x,
                    &y,
                    &mut o,
                    &mut vec![ZERO; convolve_scratch_len(x.len(), y.len())?],
                )?;
                flat_dd(&o)
            }
            "czt" => czt_row(&a)?,
            "deconvolve" => {
                let x = dds(&nums(a.first().ok_or("arg")?)?);
                let h = dds(&nums(a.get(1).ok_or("arg")?)?);
                let mut o = vec![DoubleDouble::ZERO; x.len()];
                let f = deconvolve(
                    &x,
                    &h,
                    &mut o,
                    &mut vec![ZERO; deconvolve_scratch_len(x.len())?],
                )?;
                let mut v = flat_dd(&o);
                v.push(f);
                v
            }
            _ => continue,
        };
        emit(out, name, *i, &res)?;
        *i += 1;
    }
    Ok(())
}

fn dft_row(a: &[&str]) -> Res<Vec<f64>> {
    let dir = if a.first() == Some(&"-1") {
        Direction::Forward
    } else {
        Direction::Inverse
    };
    let x = cxs(&nums(a.get(1).ok_or("arg")?)?);
    let mut o = vec![ZERO; x.len()];
    fft(&x, dir, &mut o, &mut vec![ZERO; fft_scratch_len(x.len())?])?;
    Ok(flat_cx(&o))
}

fn czt_row(a: &[&str]) -> Res<Vec<f64>> {
    let start: f64 = a.first().ok_or("arg")?.parse()?;
    let step: f64 = a.get(1).ok_or("arg")?.parse()?;
    let count: usize = a.get(2).ok_or("arg")?.parse()?;
    let x = cxs(&nums(a.get(3).ok_or("arg")?)?);
    let mut o = vec![ZERO; count];
    czt(
        &x,
        start,
        step,
        &mut o,
        &mut vec![ZERO; czt_scratch_len(x.len(), count)?],
    )?;
    Ok(flat_cx(&o))
}

fn uncertainty(out: &mut impl std::io::Write) -> Res<()> {
    for (n, one) in [(6_usize, false), (5, false), (4, true)] {
        let x: Vec<ComplexDouble> = (0..n)
            .map(|i| ComplexDouble {
                re: DoubleDouble::from(sample(i, 0)),
                im: DoubleDouble::from(sample(i, 1)),
            })
            .collect();
        let sd: Vec<[f64; 2]> = if one {
            vec![[0.125, 0.25]]
        } else {
            (0..n).map(|i| [gen_std(i), gen_std(i + 3)]).collect()
        };
        for (d, dir) in [Direction::Forward, Direction::Inverse]
            .into_iter()
            .enumerate()
        {
            let (mut o, mut v) = (vec![ZERO; n], vec![NO_VAR; n]);
            fft_u(
                &x,
                dir,
                &sd,
                &mut o,
                &mut v,
                &mut vec![ZERO; fft_scratch_len(n)?],
            )?;
            let mut all = flat_cx(&o);
            all.extend(flat_var(&v));
            emit(out, "fft_u", n * 10 + d, &all)?;
        }
        let r: Vec<DoubleDouble> = (0..n).map(|i| DoubleDouble::from(sample(i, 2))).collect();
        let sr: Vec<[f64; 2]> = sd.iter().map(|p| [p[0], 0.0]).collect();
        let m = n / 2 + 1;
        let (mut o, mut v) = (vec![ZERO; m], vec![NO_VAR; m]);
        rfft_u(
            &r,
            &sr,
            &mut o,
            &mut v,
            &mut vec![ZERO; fft_scratch_len(n)?],
        )?;
        let mut all = flat_cx(&o);
        all.extend(flat_var(&v));
        emit(out, "rfft_u", n, &all)?;
        let mut o = vec![ZERO; 7];
        let mut v = vec![NO_VAR; 7];
        czt_u(
            &x,
            0.125,
            0.0625,
            &sd,
            &mut o,
            &mut v,
            &mut vec![ZERO; czt_scratch_len(n, 7)?],
        )?;
        let mut all = flat_cx(&o);
        all.extend(flat_var(&v));
        emit(out, "czt_u", n, &all)?;
        let bad = [[-1.0, 0.0]];
        let e = fft_u(
            &x,
            Direction::Forward,
            &bad,
            &mut vec![ZERO; n],
            &mut vec![NO_VAR; n],
            &mut vec![ZERO; fft_scratch_len(n)?],
        );
        emit(
            out,
            "fft_u_error",
            n,
            &e.err().map_or_else(Vec::new, |e| err_text(&e)),
        )?;
    }
    products_and_polar(out)
}

fn products_and_polar(out: &mut impl std::io::Write) -> Res<()> {
    let a: Vec<DoubleDouble> = (0..5).map(|i| DoubleDouble::from(sample(i, 3))).collect();
    let b: Vec<DoubleDouble> = (0..3).map(|i| DoubleDouble::from(sample(i, 4))).collect();
    let (sa, sb): (Vec<f64>, Vec<f64>) = ((0..5).map(gen_std).collect(), vec![0.0625]);
    let (mut o, mut v) = (vec![DoubleDouble::ZERO; 7], vec![0.0; 7]);
    convolve_u(
        &a,
        &b,
        &sa,
        &sb,
        &mut o,
        &mut v,
        &mut vec![ZERO; convolve_scratch_len(5, 3)?],
    )?;
    let mut all = flat_dd(&o);
    all.extend(v);
    emit(out, "convolve_u", 0, &all)?;
    let y: Vec<DoubleDouble> = (0..6).map(|i| DoubleDouble::from(sample(i, 5))).collect();
    let h: Vec<DoubleDouble> = [4.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        .iter()
        .map(|&v| DoubleDouble::from(v))
        .collect();
    let s: Vec<f64> = (0..6).map(gen_std).collect();
    let (mut o, mut v) = (vec![DoubleDouble::ZERO; 6], vec![0.0; 6]);
    let f = deconvolve_u(
        &y,
        &h,
        &s,
        &mut o,
        &mut v,
        &mut vec![ZERO; deconvolve_scratch_len(6)?],
    )?;
    let mut all = flat_dd(&o);
    all.extend(v);
    all.push(f);
    emit(out, "deconvolve_u", 0, &all)?;
    let e = convolve_u(
        &a,
        &b,
        &[1.0, 2.0],
        &sb,
        &mut [DoubleDouble::ZERO; 7],
        &mut [0.0; 7],
        &mut vec![ZERO; convolve_scratch_len(5, 3)?],
    );
    emit(
        out,
        "convolve_u_error",
        0,
        &e.err().map_or_else(Vec::new, |e| err_text(&e)),
    )
}

fn main() -> Res<()> {
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    fixtures(&mut out)?;
    uncertainty(&mut out)?;
    out.flush()?;
    Ok(())
}
