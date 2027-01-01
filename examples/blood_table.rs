//! Prints the table of Rust results that the Blood replay program compares.
//!
//! Each line has tab separated columns: the case id `NAME#K`, the function name, the inputs and
//! the result. A float is its bits in hexadecimal (16 digits for `f64`, 8 for `f32`), an integer is
//! decimal, a list joins its elements with `,` and an error is `!NAME:` followed by its text.
//! The inputs are in this source (the fixture rows come in at compile time). The results are
//! computed when the example runs; no result is stored.

use ricemath_xprec_fft::{DoubleDouble, Error, unit};
use std::io::Write;

/// The fixture rows that hold inputs for the ported functions.
const FIXTURES: &str = include_str!("../tests/fixtures/values.tsv");

/// The 16 hexadecimal digits of the bits of an `f64`.
fn f(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

/// A double-double as `hi,lo`.
fn d(x: DoubleDouble) -> String {
    format!("{},{}", f(x.hi()), f(x.lo()))
}

/// The inputs of a double-double as `hi,lo` bits.
fn din(hi: f64, lo: f64) -> String {
    format!("{},{}", f(hi), f(lo))
}

/// The text of an error: its name and its message.
fn err(e: Error) -> String {
    let name = match e {
        Error::InvalidInput { .. } => "InvalidInput",
        Error::Length { .. } => "Length",
        Error::Overflow { .. } => "Overflow",
        Error::Write => "Write",
        _ => "Other",
    };
    format!("!{name}:{e}")
}

/// Builds a number from the text `hi,lo` of its bits.
fn parse(s: &str) -> DoubleDouble {
    let mut it = s
        .split(',')
        .map(|h| f64::from_bits(u64::from_str_radix(h, 16).unwrap_or(0)));
    let hi = it.next().unwrap_or(0.0);
    let lo = it.next().unwrap_or(0.0);
    DoubleDouble::new(hi, lo)
}

/// Prints one line.
struct Out {
    counts: std::collections::BTreeMap<String, usize>,
}

impl Out {
    fn line(&mut self, name: &str, inputs: &str, result: &str) {
        let n = self.counts.entry(name.to_string()).or_insert(0);
        let _ = writeln!(std::io::stdout(), "{name}#{n}\t{name}\t{inputs}\t{result}");
        *n += 1;
    }
    /// Emits the result of a function of one number.
    fn one(&mut self, name: &str, a: &str, r: &dyn Fn(DoubleDouble) -> String) {
        self.line(name, a, &r(parse(a)));
    }
    /// Emits the result of a function of two numbers.
    fn two(
        &mut self,
        name: &str,
        a: &str,
        b: &str,
        r: &dyn Fn(DoubleDouble, DoubleDouble) -> String,
    ) {
        self.line(name, &format!("{a};{b}"), &r(parse(a), parse(b)));
    }
}

fn ord(o: Option<core::cmp::Ordering>) -> String {
    match o {
        Some(core::cmp::Ordering::Less) => "Less",
        Some(core::cmp::Ordering::Equal) => "Equal",
        Some(core::cmp::Ordering::Greater) => "Greater",
        None => "None",
    }
    .to_string()
}

fn main() {
    let mut o = Out {
        counts: std::collections::BTreeMap::new(),
    };
    arith_cases(&mut o);
    turn_cases(&mut o);
    error_cases(&mut o);
    fixture_cases(&mut o);
    hypot_cases(&mut o);
}

/// Unit line of the roots of unity.
fn unit_line(k: u64, n: u64) -> String {
    match unit(k, n) {
        Ok(w) => format!("{},{}", d(w.re), d(w.im)),
        Err(e) => err(e),
    }
}

fn arith_cases(o: &mut Out) {
    let inf = f64::INFINITY;
    let nan = f64::NAN;
    let max = f64::MAX;
    // Hand cases: normal values, signs, zeros, large and small sizes, and non-finite parts.
    let nums = [
        din(1.0, 0.0),
        din(1.0, 1e-20),
        din(-2.5, 3e-17),
        din(0.0, 0.0),
        din(-0.0, 0.0),
        din(1e200, 0.0),
        din(max, 0.0),
        din(inf, 0.0),
        din(nan, 0.0),
        din(1.0, nan),
        din(1.0, 2.0),
        din(1e-300, 1e-320),
    ];
    for a in &nums {
        o.one("hi", a, &|x| f(x.hi()));
        o.one("lo", a, &|x| f(x.lo()));
        o.one("is_finite", a, &|x| x.is_finite().to_string());
        o.one("neg", a, &|x| d(-x));
        o.one("new", a, &|x| d(x));
    }
    for v in [0.0, 1.0, -3.5, max, inf, nan] {
        o.line("from", &f(v), &d(DoubleDouble::from(v)));
    }
    o.line("zero", "", &d(DoubleDouble::ZERO));
    o.line("one", "", &d(DoubleDouble::ONE));
    let pairs: [(usize, usize); 12] = [
        (0, 0),
        (0, 1),
        (1, 0),
        (2, 1),
        (3, 4),
        (5, 5),
        (6, 6),
        (1, 5),
        (8, 0),
        (9, 0),
        (3, 3),
        (10, 11),
    ];
    for (i, j) in pairs {
        let (Some(a), Some(b)) = (nums.get(i), nums.get(j)) else {
            continue;
        };
        o.two("add", a, b, &|x, y| d(x + y));
        o.two("sub", a, b, &|x, y| d(x - y));
        o.two("mul", a, b, &|x, y| d(x * y));
        o.two("div", a, b, &|x, y| d(x / y));
        o.two("partial_cmp", a, b, &|x, y| ord(x.partial_cmp(&y)));
        o.two("lt", a, b, &|x, y| (x < y).to_string());
        o.two("le", a, b, &|x, y| (x <= y).to_string());
        o.two("gt", a, b, &|x, y| (x > y).to_string());
        o.two("ge", a, b, &|x, y| (x >= y).to_string());
    }
    // Square root: normal, zero, each error and the range edge.
    for a in [
        din(4.0, 0.0),
        din(2.0, 0.0),
        din(0.0, 0.0),
        din(1e-300, 0.0),
        din(-1.0, 0.0),
        din(nan, 0.0),
        din(inf, 0.0),
        din(1.0, inf),
        din(max, 0.0),
        din(max, 1e292),
    ] {
        o.one("sqrt", &a, &|x| x.sqrt().map_or_else(err, d));
    }
}

fn turn_cases(o: &mut Out) {
    // Roots of unity: the turn reduction, each octant boundary and the largest counts.
    let kn: [(u64, u64); 14] = [
        (0, 1),
        (1, 4),
        (1, 8),
        (3, 8),
        (5, 7),
        (1, 0),
        (0, 0),
        (u64::MAX, u64::MAX),
        (u64::MAX - 1, u64::MAX),
        (7, 1000),
        (u64::MAX / 3, u64::MAX - 2),
        (4, 8),
        (7, 8),
        (1, 3),
    ];
    for (k, n) in kn {
        o.line("unit", &format!("{k};{n}"), &unit_line(k, n));
    }
    // fill_roots is pub(crate): its rule is that every entry has the bits of unit(k, n), so the
    // expected text of a table of length n is the unit line of each k, joined by a semicolon.
    for n in [1_u64, 2, 3, 4, 7, 8, 9, 16, 24, 40, 64, 100] {
        let all: Vec<String> = (0..n).map(|k| unit_line(k, n)).collect();
        o.line("fill_roots", &n.to_string(), &all.join(";"));
    }
}

fn error_cases(o: &mut Out) {
    // Error values and their reason texts.
    let errors: [(&str, Error); 7] = [
        (
            "InvalidInput,self,must be finite",
            Error::InvalidInput {
                name: "self",
                reason: "must be finite",
            },
        ),
        (
            "InvalidInput,self,must not be negative",
            Error::InvalidInput {
                name: "self",
                reason: "must not be negative",
            },
        ),
        (
            "InvalidInput,n,must not be 0",
            Error::InvalidInput {
                name: "n",
                reason: "must not be 0",
            },
        ),
        (
            "Length,x,4,3",
            Error::Length {
                name: "x",
                expected: 4,
                found: 3,
            },
        ),
        (
            "Length,y,0,18446744073709551615",
            Error::Length {
                name: "y",
                expected: 0,
                found: usize::MAX,
            },
        ),
        ("Overflow,sqrt", Error::Overflow { function: "sqrt" }),
        ("Write", Error::Write),
    ];
    for (input, e) in errors {
        o.line("error_message", input, &e.to_string());
    }
}

fn fixture_cases(o: &mut Out) {
    // The fixture rows: the inputs of each ported function.
    for row in FIXTURES.lines().skip(2) {
        let c: Vec<&str> = row.split('\t').collect();
        let (Some(&name), Some(&args)) = (c.first(), c.get(1)) else {
            continue;
        };
        let nums: Vec<f64> = args.split(',').filter_map(|v| v.parse().ok()).collect();
        match (name, nums.as_slice()) {
            ("add" | "sub" | "mul" | "div", [ah, al, bh, bl]) => {
                let (a, b) = (din(*ah, *al), din(*bh, *bl));
                match name {
                    "add" => o.two("add", &a, &b, &|x, y| d(x + y)),
                    "sub" => o.two("sub", &a, &b, &|x, y| d(x - y)),
                    "mul" => o.two("mul", &a, &b, &|x, y| d(x * y)),
                    _ => o.two("div", &a, &b, &|x, y| d(x / y)),
                }
            }
            ("sqrt", [h, l]) => o.one("sqrt", &din(*h, *l), &|x| x.sqrt().map_or_else(err, d)),
            ("unit", _) => {
                let kn: Vec<u64> = args.split(';').filter_map(|v| v.parse().ok()).collect();
                if let [k, n] = kn.as_slice() {
                    o.line("unit", &format!("{k};{n}"), &unit_line(*k, *n));
                }
            }
            _ => {}
        }
    }
}

/// Fixed input bits for libm's magnitude, scaling and exponent-gap branches.
fn hypot_inputs() -> Vec<(u64, u64)> {
    let mut inputs = Vec::new();
    let special = [
        0,
        1 << 63,
        1,
        0x8000_0000_0000_0001,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0xbff0_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0xffef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0000,
        0xfff8_0000_0000_0000,
        0x7ff8_0000_0000_0123,
        0x7ff0_0000_0000_0001,
    ];
    for x in special {
        for y in special {
            inputs.push((x, y));
        }
    }
    // Branches in libm 0.2.16 src/math/hypot.rs: ex > 0x5fd,
    // ey < 0x23d, and ex - ey > 64. Include adjacent representable values.
    for boundary in [
        0x0010_0000_0000_0000u64,
        0x23d0_0000_0000_0000,
        0x5fe0_0000_0000_0000,
        0x3bf0_0000_0000_0000,
        0x3be0_0000_0000_0000,
    ] {
        for x in [boundary - 1, boundary, boundary + 1] {
            for y in [x, boundary, 0x3ff0_0000_0000_0000] {
                hypot_permutations(&mut inputs, x, y);
            }
        }
    }
    // Each finite exponent occurs. Integer arithmetic fixes the mantissas and
    // the second exponent; no platform math or random state supplies inputs.
    for i in 0u64..2048 {
        let exponent = i % 2047;
        let mantissa = i.wrapping_mul(0x9e37_79b9_7f4a_7c15) & 0x000f_ffff_ffff_ffff;
        let x = (exponent << 52) | mantissa;
        let y = (((i * 719 + 37) % 2047) << 52) | (mantissa ^ 0x000a_aaaa_aaaa_aaaa);
        hypot_permutations(&mut inputs, x, y);
        // Nearby magnitudes also exercise the compensated square path across
        // the range instead of taking only the exponent-gap shortcut.
        hypot_permutations(&mut inputs, x, (exponent << 52) | (mantissa >> 1));
    }
    inputs
}

fn hypot_permutations(inputs: &mut Vec<(u64, u64)>, x: u64, y: u64) {
    for sx in [0, 1u64 << 63] {
        for sy in [0, 1u64 << 63] {
            inputs.push((x | sx, y | sy));
            inputs.push((y | sy, x | sx));
        }
    }
}

fn hypot_cases(o: &mut Out) {
    for (x, y) in hypot_inputs() {
        let (a, b) = (f64::from_bits(x), f64::from_bits(y));
        o.line(
            "hypot",
            &format!("{};{}", f(a), f(b)),
            &f(libm::hypot(a, b)),
        );
    }
}

#[cfg(test)]
mod hypot_tests {
    #[test]
    fn replay_uses_the_unchanged_private_source() {
        assert_eq!(
            include_str!("../blood/xprec_fft/math_hypot.blood"),
            include_str!("../blood/check/math_hypot.blood"),
        );
    }

    #[test]
    fn deterministic_hypot_inputs_cover_range_and_boundaries() {
        let inputs = super::hypot_inputs();
        assert_eq!(inputs, super::hypot_inputs());
        assert_eq!(inputs.len(), 33_384);
        let mut exponents = [false; 2047];
        for &(x, _) in &inputs {
            let exponent = ((x & 0x7fff_ffff_ffff_ffff) >> 52) as usize;
            if let Some(present) = exponents.get_mut(exponent) {
                *present = true;
            }
        }
        assert!(exponents.into_iter().all(|present| present));
        for bits in [
            0,
            1 << 63,
            1,
            0x000f_ffff_ffff_ffff,
            0x7fef_ffff_ffff_ffff,
            0x7ff0_0000_0000_0000,
            0xfff0_0000_0000_0000,
            0x7ff8_0000_0000_0000,
        ] {
            assert!(inputs.iter().any(|&(x, _)| x == bits));
        }
        for boundary in [
            0x0010_0000_0000_0000u64,
            0x23d0_0000_0000_0000,
            0x5fe0_0000_0000_0000,
            0x3bf0_0000_0000_0000,
        ] {
            for bits in [boundary - 1, boundary, boundary + 1] {
                assert!(inputs.iter().any(|&(x, y)| x == bits || y == bits));
            }
        }
    }
}
