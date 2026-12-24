//! Replays the fixture rows through the crate and writes the measured error of each fixture
//! function as a JSON list. The first argument is the output path; with no argument the list goes to
//! standard output. The error unit is `2^-102`, the relative bound of the number type; the value
//! `worst` is the largest `abs(result - expected) / (eps * scale)` over the rows of one function.

#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "the shared fixture reader; the fixtures are checked by the gate"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use common::Row;
use core::f64::consts::LN_2;
use ricemath_xprec_fft::{
    ComplexDouble, DoubleDouble, Direction, convolve, convolve_scratch_len, czt, czt_scratch_len,
    deconvolve, deconvolve_scratch_len, fft, fft_scratch_len, rfft, unit,
};
use std::io::Write;

/// The unit of error: `2^-102`.
fn eps() -> f64 {
    libm_exp2(-102.0)
}

/// `2^x` for a whole `x`, by repeated halving (no library call needed).
fn libm_exp2(x: f64) -> f64 {
    let mut v = 1.0_f64;
    let mut i = 0.0_f64;
    while i > x {
        v /= 2.0;
        i -= 1.0;
    }
    let _ = LN_2;
    v
}

/// The result of one fixture function.
struct Tally {
    /// Fixture function name.
    name: &'static str,
    /// Rows replayed.
    rows: usize,
    /// Rows whose fixture expects an error.
    error_rows: usize,
    /// The largest error in units of `eps * scale`.
    worst: f64,
}

impl Tally {
    /// A new empty tally.
    const fn new(name: &'static str) -> Self {
        Self {
            name,
            rows: 0,
            error_rows: 0,
            worst: 0.0,
        }
    }

    /// Adds one number: the result against the expected pair, with the error limit size `scale`.
    fn note(&mut self, got: DoubleDouble, hi: f64, lo: f64, scale: f64) -> Result<(), String> {
        let gap = ((got.hi() - hi) + (got.lo() - lo)).abs();
        if scale > 0.0 {
            self.worst = self.worst.max(gap / (eps() * scale));
        } else if gap > 0.0 {
            return Err(format!("{}: a difference where the size is 0", self.name));
        }
        Ok(())
    }
}

/// The item `i` of a list, or 0.
fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(0.0)
}

/// The text of one argument as a list of double-double numbers.
fn reals(text: &str) -> Vec<DoubleDouble> {
    let v: Vec<f64> = common::list(text);
    v.chunks(2)
        .map(|c| DoubleDouble::new(at(c, 0), at(c, 1)))
        .collect()
}

/// The text of one argument as a list of complex numbers.
fn complexes(text: &str) -> Vec<ComplexDouble> {
    let v: Vec<f64> = common::list(text);
    v.chunks(4)
        .map(|c| ComplexDouble {
            re: DoubleDouble::new(at(c, 0), at(c, 1)),
            im: DoubleDouble::new(at(c, 2), at(c, 3)),
        })
        .collect()
}

/// The text of the first argument of a row.
fn arg<'a>(r: &'a Row, i: usize) -> &'a str {
    r.args.get(i).copied().unwrap_or("")
}

/// The size of a row.
fn size(r: &Row) -> Result<f64, String> {
    r.scale.parse().map_err(|_| "bad scale".to_owned())
}

/// The crate error as text.
fn text<E: core::fmt::Debug>(e: E) -> String {
    format!("{e:?}")
}

/// An empty complex number.
const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

/// The four operations of the seed type.
fn operations(name: &'static str) -> Result<Tally, String> {
    let mut t = Tally::new(name);
    for r in common::rows(name) {
        t.rows += 1;
        if !r.error.is_empty() {
            t.error_rows += 1;
            continue;
        }
        let v = reals(arg(&r, 0));
        let (a, b) = (
            v.first().copied().unwrap_or(DoubleDouble::ZERO),
            v.get(1).copied().unwrap_or(DoubleDouble::ZERO),
        );
        let got = match name {
            "add" => a + b,
            "sub" => a - b,
            "mul" => a * b,
            _ => a / b,
        };
        let e: Vec<f64> = common::list(r.value);
        t.note(got, at(&e, 0), at(&e, 1), size(&r)?)?;
    }
    Ok(t)
}

/// The square root.
fn sqrt_rows() -> Result<Tally, String> {
    let mut t = Tally::new("sqrt");
    for r in common::rows("sqrt") {
        t.rows += 1;
        let x = reals(arg(&r, 0)).first().copied().unwrap_or(DoubleDouble::ZERO);
        let e: Vec<f64> = common::list(r.value);
        let got = x.sqrt().map_err(text)?;
        t.note(got, at(&e, 0), at(&e, 1), size(&r)? * at(&e, 0).abs())?;
    }
    Ok(t)
}

/// The roots of unity.
fn unit_rows() -> Result<Tally, String> {
    let mut t = Tally::new("unit");
    for r in common::rows("unit") {
        t.rows += 1;
        let k: u64 = arg(&r, 0).parse().map_err(|_| "bad k".to_owned())?;
        let n: u64 = arg(&r, 1).parse().map_err(|_| "bad n".to_owned())?;
        let e: Vec<f64> = common::list(r.value);
        let w = unit(k, n).map_err(text)?;
        t.note(w.re, at(&e, 0), at(&e, 1), size(&r)?)?;
        t.note(w.im, at(&e, 2), at(&e, 3), size(&r)?)?;
    }
    Ok(t)
}

/// The complex transform and the real transform.
fn transforms() -> Result<(Tally, Tally), String> {
    let mut d = Tally::new("dft");
    for r in common::rows("dft") {
        d.rows += 1;
        let dir = if arg(&r, 0) == "-1" {
            Direction::Forward
        } else {
            Direction::Inverse
        };
        let x = complexes(arg(&r, 1));
        let e: Vec<f64> = common::list(r.value);
        let n = x.len();
        let mut out = vec![ZERO; n];
        let mut scratch = vec![ZERO; fft_scratch_len(n).map_err(text)?];
        fft(&x, dir, &mut out, &mut scratch).map_err(text)?;
        let f = DoubleDouble::from(f64::from(u32::try_from(n).map_err(text)?));
        for (k, y) in out.iter().enumerate() {
            let (re, im) = if dir == Direction::Inverse {
                (y.re * f, y.im * f)
            } else {
                (y.re, y.im)
            };
            d.note(re, at(&e, 4 * k), at(&e, 4 * k + 1), size(&r)?)?;
            d.note(im, at(&e, 4 * k + 2), at(&e, 4 * k + 3), size(&r)?)?;
        }
    }
    let mut f = Tally::new("rfft");
    for r in common::rows("rfft") {
        f.rows += 1;
        let x = reals(arg(&r, 0));
        let e = complexes(r.value);
        let mut out = vec![ZERO; x.len() / 2 + 1];
        let mut scratch = vec![ZERO; fft_scratch_len(x.len()).map_err(text)?];
        rfft(&x, &mut out, &mut scratch).map_err(text)?;
        for (y, w) in out.iter().zip(&e) {
            f.note(y.re, w.re.hi(), w.re.lo(), size(&r)?)?;
            f.note(y.im, w.im.hi(), w.im.lo(), size(&r)?)?;
        }
    }
    Ok((d, f))
}

/// The convolution, the chirp z-transform and the deconvolution.
fn products() -> Result<(Tally, Tally, Tally), String> {
    let mut c = Tally::new("convolve");
    for r in common::rows("convolve") {
        c.rows += 1;
        let (a, b) = (reals(arg(&r, 0)), reals(arg(&r, 1)));
        let e: Vec<f64> = common::list(r.value);
        let mut out = vec![DoubleDouble::ZERO; a.len() + b.len() - 1];
        let mut scratch = vec![ZERO; convolve_scratch_len(a.len(), b.len()).map_err(text)?];
        convolve(&a, &b, &mut out, &mut scratch).map_err(text)?;
        for (k, y) in out.iter().enumerate() {
            c.note(*y, at(&e, 2 * k), at(&e, 2 * k + 1), size(&r)?)?;
        }
    }
    let mut z = Tally::new("czt");
    for r in common::rows("czt") {
        z.rows += 1;
        let start: f64 = arg(&r, 0).parse().map_err(|_| "bad start".to_owned())?;
        let step: f64 = arg(&r, 1).parse().map_err(|_| "bad step".to_owned())?;
        let count: usize = arg(&r, 2).parse().map_err(|_| "bad count".to_owned())?;
        let x = complexes(arg(&r, 3));
        let e: Vec<f64> = common::list(r.value);
        let mut out = vec![ZERO; count];
        let mut scratch = vec![ZERO; czt_scratch_len(x.len(), count).map_err(text)?];
        czt(&x, start, step, &mut out, &mut scratch).map_err(text)?;
        for (k, y) in out.iter().enumerate() {
            z.note(y.re, at(&e, 4 * k), at(&e, 4 * k + 1), size(&r)?)?;
            z.note(y.im, at(&e, 4 * k + 2), at(&e, 4 * k + 3), size(&r)?)?;
        }
    }
    let mut d = Tally::new("deconvolve");
    for r in common::rows("deconvolve") {
        d.rows += 1;
        let (y, h) = (reals(arg(&r, 0)), reals(arg(&r, 1)));
        let e: Vec<f64> = common::list(r.value);
        let scale = size(&r)?;
        let mut out = vec![DoubleDouble::ZERO; y.len()];
        let mut scratch = vec![ZERO; deconvolve_scratch_len(y.len()).map_err(text)?];
        let factor = deconvolve(&y, &h, &mut out, &mut scratch).map_err(text)?;
        if (factor / scale - 1.0).abs() >= 1e-6 {
            return Err("deconvolve: the size factor differs from the fixture".to_owned());
        }
        for (k, v) in out.iter().enumerate() {
            d.note(*v, at(&e, k), 0.0, scale)?;
        }
    }
    Ok((c, z, d))
}

/// The JSON list of all records.
fn report() -> Result<String, String> {
    let (dft, rfft_t) = transforms()?;
    let (conv, czt_t, dec) = products()?;
    let mut all = vec![
        operations("add")?,
        conv,
        czt_t,
        dec,
        dft,
        operations("div")?,
        operations("mul")?,
        rfft_t,
        sqrt_rows()?,
        operations("sub")?,
        unit_rows()?,
    ];
    all.sort_by_key(|t| t.name);
    let items: Vec<String> = all
        .iter()
        .map(|t| {
            format!(
                "{{\"name\":\"{}\",\"type\":\"f64\",\"rows\":{},\"error_rows\":{},\"worst\":{:e}}}",
                t.name, t.rows, t.error_rows, t.worst
            )
        })
        .collect();
    Ok(format!("[{}]\n", items.join(",\n ")))
}

/// Writes the report to the path of the first argument, or to standard output.
fn main() -> Result<(), String> {
    let json = report()?;
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(path, json).map_err(text),
        None => std::io::stdout().write_all(json.as_bytes()).map_err(text),
    }
}
