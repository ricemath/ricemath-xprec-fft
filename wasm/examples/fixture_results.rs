//! Prints the results of the Rust core for every row of `tests/fixtures/values.tsv`.
//!
//! The replay rows of the other languages read this output and compare their bits with it.
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-xprec-fft-wasm --example fixture_results`
//!
//! Format. One line per fixture row, fields separated by tabs:
//!
//! `R`, type, function number, `name:case`, arguments, results, status, detail field.
//!
//! - Type: `f64`, `f32`, or `text` (a function with text or integers only). Every function of
//!   this library works on `f64` pairs, so every line has `f64`.
//! - Function number: the position of the name in the sorted list of the function names of the
//!   fixture file, from 0.
//! - Case: the fixture file has no case names, so the case is the line number of the row (from 1).
//! - Arguments and results are lists separated by commas. A floating-point number is its bits as
//!   16 (`f64`) or 8 (`f32`) hexadecimal digits. An integer is `i` and its decimal digits. A text
//!   is `t` and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers. An empty
//!   list is `-`. A slice argument is `n` and its length, then its elements.
//! - Status: the C status number (0 is success).
//! - Detail field: the name of the detail field that the C function sets (`name`), or `-`.
//!
//! The last line is `END <number of R lines>`. The program checks each result against the
//! fixture value at the tolerance of the Rust tests and ends with a failure status when one
//! result does not agree.
use core::fmt::Write as _;
use ricemath_xprec_fft::{
    ComplexDouble, Direction, DoubleDouble, Error, convolve, convolve_scratch_len, czt,
    czt_scratch_len, deconvolve, deconvolve_scratch_len, fft, fft_scratch_len, rfft, unit,
};
use std::io::Write as _;
use std::process::ExitCode;

type Res<T> = Result<T, Box<dyn core::error::Error>>;

/// Fixture rows that no public Rust function can run: exact function name and the reason.
/// Every function of the fixture file has a public Rust function, so the list is empty.
pub(crate) const EXCEPTIONS: &[(&str, &str)] = &[];

const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

/// The output text and the rows that do not agree with the fixture.
#[derive(Debug)]
pub(crate) struct Run {
    pub(crate) text: String,
    pub(crate) failures: Vec<String>,
}

/// The fields of one result line, after the case.
struct Outcome {
    args: Vec<String>,
    results: Vec<String>,
    status: i32,
    detail: &'static str,
    /// True when the result agrees with the fixture value at the tolerance of the Rust tests.
    agrees: bool,
}

fn num(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn int(x: impl core::fmt::Display) -> String {
    format!("i{x}")
}
fn slice(v: &[f64]) -> Vec<String> {
    let mut out = vec![format!("n{}", v.len())];
    out.extend(v.iter().map(|x| num(*x)));
    out
}
fn list(v: &[String]) -> String {
    if v.is_empty() {
        "-".to_string()
    } else {
        v.join(",")
    }
}
fn nums(text: &str) -> Res<Vec<f64>> {
    text.split(',')
        .filter(|t| !t.is_empty())
        .map(|t| Ok(t.parse::<f64>()?))
        .collect()
}
fn at<'a>(a: &[&'a str], i: usize) -> Res<&'a str> {
    Ok(a.get(i).ok_or("missing argument")?)
}
fn dds(v: &[f64]) -> Vec<DoubleDouble> {
    v.chunks(2)
        .map(|c| {
            DoubleDouble::new(
                c.first().copied().unwrap_or(0.0),
                c.get(1).copied().unwrap_or(0.0),
            )
        })
        .collect()
}
fn cxs(v: &[f64]) -> Vec<ComplexDouble> {
    v.chunks(4)
        .map(|c| {
            let [a, b, d, e] = [0, 1, 2, 3].map(|i| c.get(i).copied().unwrap_or(0.0));
            ComplexDouble {
                re: DoubleDouble::new(a, b),
                im: DoubleDouble::new(d, e),
            }
        })
        .collect()
}
fn flat_dd(v: &[DoubleDouble]) -> Vec<String> {
    v.iter().flat_map(|d| [num(d.hi()), num(d.lo())]).collect()
}
fn flat_cx(v: &[ComplexDouble]) -> Vec<String> {
    v.iter()
        .flat_map(|z| {
            [
                num(z.re.hi()),
                num(z.re.lo()),
                num(z.im.hi()),
                num(z.im.lo()),
            ]
        })
        .collect()
}
fn gap(a: DoubleDouble, hi: f64, lo: f64) -> f64 {
    ((a.hi() - hi) + (a.lo() - lo)).abs()
}
/// The expected number `i`, or NaN so that a short fixture value never agrees.
fn pick(e: &[f64], i: usize) -> f64 {
    e.get(i).copied().unwrap_or(f64::NAN)
}
fn within(error: f64, limit: f64) -> bool {
    error <= limit
}
/// The C status and the detail field of a Rust error.
fn status(e: &Error) -> (i32, &'static str) {
    match e {
        Error::InvalidInput { .. } => (1, "name"),
        Error::Length { .. } => (2, "name"),
        Error::Overflow { .. } => (3, "name"),
        _ => (5, "-"),
    }
}
fn count(n: usize) -> Res<f64> {
    Ok(f64::from(u32::try_from(n)?))
}

fn failed(args: Vec<String>, e: &Error) -> Outcome {
    let (status, detail) = status(e);
    Outcome {
        args,
        results: Vec::new(),
        status,
        detail,
        agrees: false,
    }
}
fn done(args: Vec<String>, results: Vec<String>, agrees: bool) -> Outcome {
    Outcome {
        args,
        results,
        status: 0,
        detail: "-",
        agrees,
    }
}

/// The complex results against a fixture value with four numbers per item.
fn worst_cx(out: &[ComplexDouble], e: &[f64], scale: f64) -> bool {
    let mut bad = 0.0_f64;
    for (k, y) in out.iter().enumerate() {
        bad = bad.max(gap(y.re, pick(e, 4 * k), pick(e, 4 * k + 1)));
        bad = bad.max(gap(y.im, pick(e, 4 * k + 2), pick(e, 4 * k + 3)));
    }
    e.len() == 4 * out.len() && within(bad, scale * 2.0_f64.powi(-100))
}

fn row(name: &str, a: &[&str], value: &str, scale: &str) -> Res<Outcome> {
    let e = nums(value)?;
    let s: f64 = scale.parse()?;
    match name {
        "add" | "sub" | "mul" | "div" | "sqrt" | "unit" => scalar_row(name, a, &e, s),
        "dft" | "rfft" | "czt" => transform_row(name, a, &e, s),
        _ => product_row(name, a, &e, s),
    }
}

fn scalar_row(name: &str, a: &[&str], e: &[f64], s: f64) -> Res<Outcome> {
    let tiny = 2.0_f64.powi(-100);
    match name {
        "add" | "sub" | "mul" | "div" => {
            let v = nums(at(a, 0)?)?;
            let args: Vec<String> = v.iter().map(|x| num(*x)).collect();
            let [x, y] = dds(&v).try_into().map_err(|_| "four numbers expected")?;
            let got = match name {
                "add" => x + y,
                "sub" => x - y,
                "mul" => x * y,
                _ => x / y,
            };
            let error = gap(got, pick(e, 0), pick(e, 1));
            let limit = pick(e, 0).abs() * 2.0_f64.powi(-102);
            Ok(done(args, flat_dd(&[got]), within(error, limit)))
        }
        "sqrt" => {
            let v = nums(at(a, 0)?)?;
            let args: Vec<String> = v.iter().map(|x| num(*x)).collect();
            let x = *dds(&v).first().ok_or("one number expected")?;
            match x.sqrt() {
                Ok(got) => {
                    let error = gap(got, pick(e, 0), pick(e, 1));
                    let ok = within(error, s * pick(e, 0).abs() * tiny);
                    Ok(done(args, flat_dd(&[got]), ok))
                }
                Err(err) => Ok(failed(args, &err)),
            }
        }
        "unit" => {
            let (k, n): (u64, u64) = (at(a, 0)?.parse()?, at(a, 1)?.parse()?);
            let args = vec![int(k), int(n)];
            match unit(k, n) {
                Ok(w) => {
                    let bad =
                        gap(w.re, pick(e, 0), pick(e, 1)).max(gap(w.im, pick(e, 2), pick(e, 3)));
                    Ok(done(args, flat_cx(&[w]), within(bad, s * tiny)))
                }
                Err(err) => Ok(failed(args, &err)),
            }
        }
        _ => Err(format!("no public function for {name}").into()),
    }
}

fn transform_row(name: &str, a: &[&str], e: &[f64], s: f64) -> Res<Outcome> {
    match name {
        "dft" => {
            let forward = at(a, 0)? == "-1";
            let dir = if forward {
                Direction::Forward
            } else {
                Direction::Inverse
            };
            let v = nums(at(a, 1)?)?;
            let mut args = vec![int(if forward { -1 } else { 1 })];
            args.extend(slice(&v));
            let x = cxs(&v);
            let n = x.len();
            let mut out = vec![ZERO; n];
            let mut scratch = vec![ZERO; fft_scratch_len(n)?];
            if let Err(err) = fft(&x, dir, &mut out, &mut scratch) {
                return Ok(failed(args, &err));
            }
            let results = flat_cx(&out);
            // The fixture has no factor: undo the 1 / n of the inverse.
            if !forward {
                let f = DoubleDouble::from(count(n)?);
                for y in &mut out {
                    *y = ComplexDouble {
                        re: y.re * f,
                        im: y.im * f,
                    };
                }
            }
            Ok(done(args, results, worst_cx(&out, e, s)))
        }
        "rfft" => {
            let v = nums(at(a, 0)?)?;
            let args = slice(&v);
            let x = dds(&v);
            let mut out = vec![ZERO; x.len() / 2 + 1];
            let mut scratch = vec![ZERO; fft_scratch_len(x.len())?];
            if let Err(err) = rfft(&x, &mut out, &mut scratch) {
                return Ok(failed(args, &err));
            }
            Ok(done(args, flat_cx(&out), worst_cx(&out, e, s)))
        }
        "czt" => {
            let start: f64 = at(a, 0)?.parse()?;
            let step: f64 = at(a, 1)?.parse()?;
            let len: usize = at(a, 2)?.parse()?;
            let v = nums(at(a, 3)?)?;
            let mut args = vec![num(start), num(step), int(len)];
            args.extend(slice(&v));
            let x = cxs(&v);
            let mut out = vec![ZERO; len];
            let mut scratch = vec![ZERO; czt_scratch_len(x.len(), len)?];
            if let Err(err) = czt(&x, start, step, &mut out, &mut scratch) {
                return Ok(failed(args, &err));
            }
            Ok(done(args, flat_cx(&out), worst_cx(&out, e, s)))
        }
        _ => Err(format!("no public function for {name}").into()),
    }
}

fn product_row(name: &str, a: &[&str], e: &[f64], s: f64) -> Res<Outcome> {
    let tiny = 2.0_f64.powi(-100);
    match name {
        "convolve" => {
            let (u, w) = (nums(at(a, 0)?)?, nums(at(a, 1)?)?);
            let mut args = slice(&u);
            args.extend(slice(&w));
            let (x, y) = (dds(&u), dds(&w));
            let mut out = vec![DoubleDouble::ZERO; (x.len() + y.len()).saturating_sub(1)];
            let mut scratch = vec![ZERO; convolve_scratch_len(x.len(), y.len())?];
            if let Err(err) = convolve(&x, &y, &mut out, &mut scratch) {
                return Ok(failed(args, &err));
            }
            let mut bad = 0.0_f64;
            for (k, z) in out.iter().enumerate() {
                bad = bad.max(gap(*z, pick(e, 2 * k), pick(e, 2 * k + 1)));
            }
            let ok = e.len() == 2 * out.len() && within(bad, s * tiny);
            Ok(done(args, flat_dd(&out), ok))
        }
        "deconvolve" => {
            let (u, w) = (nums(at(a, 0)?)?, nums(at(a, 1)?)?);
            let mut args = slice(&u);
            args.extend(slice(&w));
            let (y, h) = (dds(&u), dds(&w));
            let mut out = vec![DoubleDouble::ZERO; y.len()];
            let mut scratch = vec![ZERO; deconvolve_scratch_len(y.len())?];
            let factor = match deconvolve(&y, &h, &mut out, &mut scratch) {
                Ok(f) => f,
                Err(err) => return Ok(failed(args, &err)),
            };
            let mut bad = 0.0_f64;
            for (k, z) in out.iter().enumerate() {
                bad = bad.max(gap(*z, pick(e, k), 0.0));
            }
            let mut results = flat_dd(&out);
            results.push(num(factor));
            let ok = (factor / s - 1.0).abs() < 1e-6 && within(bad, s * tiny);
            Ok(done(args, results, ok))
        }
        _ => Err(format!("no public function for {name}").into()),
    }
}

/// The sorted list of the function names of the fixture file.
fn names() -> Vec<&'static str> {
    let mut v: Vec<&str> = FIXTURES
        .lines()
        .skip(2)
        .filter_map(|l| l.split('\t').next())
        .filter(|n| !n.is_empty())
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Runs every fixture row and builds the text of the results file.
pub(crate) fn render() -> Res<Run> {
    let names = names();
    let mut text = String::new();
    let mut failures = Vec::new();
    let mut lines = 0_usize;
    for (number, line) in FIXTURES.lines().enumerate().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        let name = *c.first().ok_or("row without a function")?;
        if name.is_empty() || EXCEPTIONS.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let index = names
            .iter()
            .position(|n| *n == name)
            .ok_or("unknown function")?;
        let args: Vec<&str> = c
            .get(1)
            .ok_or("row without arguments")?
            .split(';')
            .collect();
        let value = c.get(3).copied().unwrap_or("");
        let scale = c.get(4).copied().unwrap_or("");
        let case = number + 1;
        let o = row(name, &args, value, scale)?;
        writeln!(
            text,
            "R\tf64\t{index}\t{name}:{case}\t{}\t{}\t{}\t{}",
            list(&o.args),
            list(&o.results),
            o.status,
            o.detail
        )?;
        lines += 1;
        if !o.agrees {
            failures.push(format!("{name}:{case} differs from the fixture"));
        }
    }
    writeln!(text, "END {lines}")?;
    Ok(Run { text, failures })
}

/// Prints the results file; the status is a failure when a result differs from its fixture.
pub(crate) fn main() -> ExitCode {
    match render() {
        Ok(run) => {
            let mut out = std::io::stdout().lock();
            if out.write_all(run.text.as_bytes()).is_err() {
                return ExitCode::FAILURE;
            }
            for f in &run.failures {
                if writeln!(std::io::stderr(), "{f}").is_err() {
                    break;
                }
            }
            if run.failures.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::FAILURE
        }
    }
}
