//! Replays the fixture rows through the crate and writes the measured error of each fixture
//! function as a JSON list. The first argument is the output path; with no argument the list goes to
//! standard output. The error unit is `2^-102`, the relative bound of the number type; the value
//! `worst` is the largest `abs(result - expected) / (eps * scale)` over the rows of one function.

use ricemath_xprec_fft::{
    ComplexDouble, Direction, DoubleDouble, convolve, convolve_scratch_len, czt, czt_scratch_len,
    deconvolve, deconvolve_scratch_len, fft, fft_scratch_len, rfft, unit,
};
use std::io::Write;

/// One row of `tests/fixtures/values.tsv`.
struct Row {
    /// The arguments.
    args: Vec<&'static str>,
    /// Empty, or the kind of the error.
    error: &'static str,
    /// The expected value.
    value: &'static str,
    /// The size for an error limit, or empty.
    scale: &'static str,
}

/// The rows of one function from `tests/fixtures/values.tsv`.
fn rows(function: &str) -> Result<Vec<Row>, String> {
    let text = include_str!("../tests/fixtures/values.tsv");
    let mut found = Vec::new();
    for line in text.lines().skip(2) {
        let mut cols = line.split('\t');
        let (Some(name), Some(args), Some(error), Some(value), Some(scale)) = (
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
        ) else {
            return Err("short fixture line".to_owned());
        };
        if name == function {
            let row = Row {
                args: args.split(';').collect(),
                error,
                value,
                scale,
            };
            let whole = !row.args.is_empty() && (row.error.is_empty() || row.value.is_empty());
            if !whole || row.scale.contains(';') {
                return Err(format!("malformed fixture row for {function}"));
            }
            found.push(row);
        }
    }
    if found.is_empty() {
        return Err(format!("no fixture rows for {function}"));
    }
    Ok(found)
}

/// The items of a comma-separated number list.
fn list(text: &str) -> Result<Vec<f64>, String> {
    text.split(',')
        .filter(|t| !t.is_empty())
        .map(|t| {
            t.parse::<f64>()
                .map_err(|_| "bad fixture number".to_owned())
        })
        .collect()
}

/// The unit of error: `2^-102`.
fn eps() -> f64 {
    2.0_f64.powi(-102)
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
fn reals(text: &str) -> Result<Vec<DoubleDouble>, String> {
    let v = list(text)?;
    Ok(v.chunks(2)
        .map(|c| DoubleDouble::new(at(c, 0), at(c, 1)))
        .collect())
}

/// The text of one argument as a list of complex numbers.
fn complexes(text: &str) -> Result<Vec<ComplexDouble>, String> {
    let v = list(text)?;
    Ok(v.chunks(4)
        .map(|c| ComplexDouble {
            re: DoubleDouble::new(at(c, 0), at(c, 1)),
            im: DoubleDouble::new(at(c, 2), at(c, 3)),
        })
        .collect())
}

/// The text of the first argument of a row.
fn arg(r: &Row, i: usize) -> &'static str {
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
    for r in rows(name)? {
        t.rows += 1;
        if !r.error.is_empty() {
            t.error_rows += 1;
            continue;
        }
        let v = reals(arg(&r, 0))?;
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
        let e = list(r.value)?;
        t.note(got, at(&e, 0), at(&e, 1), size(&r)?)?;
    }
    Ok(t)
}

/// The square root.
fn sqrt_rows() -> Result<Tally, String> {
    let mut t = Tally::new("sqrt");
    for r in rows("sqrt")? {
        t.rows += 1;
        let x = reals(arg(&r, 0))?
            .first()
            .copied()
            .unwrap_or(DoubleDouble::ZERO);
        let e = list(r.value)?;
        let got = x.sqrt().map_err(text)?;
        t.note(got, at(&e, 0), at(&e, 1), size(&r)? * at(&e, 0).abs())?;
    }
    Ok(t)
}

/// The roots of unity.
fn unit_rows() -> Result<Tally, String> {
    let mut t = Tally::new("unit");
    for r in rows("unit")? {
        t.rows += 1;
        let k: u64 = arg(&r, 0).parse().map_err(|_| "bad k".to_owned())?;
        let n: u64 = arg(&r, 1).parse().map_err(|_| "bad n".to_owned())?;
        let e = list(r.value)?;
        let w = unit(k, n).map_err(text)?;
        t.note(w.re, at(&e, 0), at(&e, 1), size(&r)?)?;
        t.note(w.im, at(&e, 2), at(&e, 3), size(&r)?)?;
    }
    Ok(t)
}

/// The complex transform and the real transform.
fn transforms() -> Result<(Tally, Tally), String> {
    let mut d = Tally::new("dft");
    for r in rows("dft")? {
        d.rows += 1;
        let dir = if arg(&r, 0) == "-1" {
            Direction::Forward
        } else {
            Direction::Inverse
        };
        let x = complexes(arg(&r, 1))?;
        let e = list(r.value)?;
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
    for r in rows("rfft")? {
        f.rows += 1;
        let x = reals(arg(&r, 0))?;
        let e = complexes(r.value)?;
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
    for r in rows("convolve")? {
        c.rows += 1;
        let (a, b) = (reals(arg(&r, 0))?, reals(arg(&r, 1))?);
        let e = list(r.value)?;
        let mut out = vec![DoubleDouble::ZERO; a.len() + b.len() - 1];
        let mut scratch = vec![ZERO; convolve_scratch_len(a.len(), b.len()).map_err(text)?];
        convolve(&a, &b, &mut out, &mut scratch).map_err(text)?;
        for (k, y) in out.iter().enumerate() {
            c.note(*y, at(&e, 2 * k), at(&e, 2 * k + 1), size(&r)?)?;
        }
    }
    let mut z = Tally::new("czt");
    for r in rows("czt")? {
        z.rows += 1;
        let start: f64 = arg(&r, 0).parse().map_err(|_| "bad start".to_owned())?;
        let step: f64 = arg(&r, 1).parse().map_err(|_| "bad step".to_owned())?;
        let count: usize = arg(&r, 2).parse().map_err(|_| "bad count".to_owned())?;
        let x = complexes(arg(&r, 3))?;
        let e = list(r.value)?;
        let mut out = vec![ZERO; count];
        let mut scratch = vec![ZERO; czt_scratch_len(x.len(), count).map_err(text)?];
        czt(&x, start, step, &mut out, &mut scratch).map_err(text)?;
        for (k, y) in out.iter().enumerate() {
            z.note(y.re, at(&e, 4 * k), at(&e, 4 * k + 1), size(&r)?)?;
            z.note(y.im, at(&e, 4 * k + 2), at(&e, 4 * k + 3), size(&r)?)?;
        }
    }
    let mut d = Tally::new("deconvolve");
    for r in rows("deconvolve")? {
        d.rows += 1;
        let (y, h) = (reals(arg(&r, 0))?, reals(arg(&r, 1))?);
        let e = list(r.value)?;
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
