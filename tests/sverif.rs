//! SVERIF checks: fresh oracle points and the edge cases of docs/sverif/dod.md.
//!
//! The crate has no f32 form (PLAN.md, "Limits of the scope"), so each check runs in f64 only.

#[cfg(test)]
mod common;

use ricemath_xprec_fft::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error, convolve, convolve_scratch_len,
    czt, czt_scratch_len, deconvolve, deconvolve_scratch_len, fft, fft_scratch_len, fft_u, irfft,
    rfft, unit,
};

#[cfg(test)]
const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

#[cfg(test)]
struct Point {
    args: Vec<&'static str>,
    value: &'static str,
    scale: f64,
}

#[cfg(test)]
fn points(function: &str) -> Vec<Point> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let found: Vec<Point> = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            (c[0] == function).then(|| Point {
                args: c[1].split(';').collect(),
                value: c[3],
                scale: c[4].parse().unwrap_or(1.0),
            })
        })
        .collect();
    assert!(!found.is_empty(), "no fresh points for {function}");
    found
}

#[cfg(test)]
fn gap(a: DoubleDouble, hi: f64, lo: f64) -> f64 {
    ((a.hi() - hi) + (a.lo() - lo)).abs()
}

#[cfg(test)]
fn dd(v: &[f64]) -> Vec<DoubleDouble> {
    v.chunks(2).map(|c| DoubleDouble::new(c[0], c[1])).collect()
}

#[cfg(test)]
fn cx(v: &[f64]) -> Vec<ComplexDouble> {
    v.chunks(4)
        .map(|c| ComplexDouble {
            re: DoubleDouble::new(c[0], c[1]),
            im: DoubleDouble::new(c[2], c[3]),
        })
        .collect()
}

#[cfg(test)]
fn eps(bits: i32) -> f64 {
    2.0_f64.powi(-bits)
}

#[cfg(test)]
fn as_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

#[cfg(test)]
fn nan() -> DoubleDouble {
    DoubleDouble::new(f64::NAN, 0.0)
}

#[test]
fn fresh_points_of_the_four_operations() {
    type Op = fn(DoubleDouble, DoubleDouble) -> DoubleDouble;
    let ops: [(&str, Op); 4] = [
        ("add", |a, b| a + b),
        ("sub", |a, b| a - b),
        ("mul", |a, b| a * b),
        ("div", |a, b| a / b),
    ];
    for (name, op) in ops {
        for p in points(name) {
            let v = common::list::<f64>(p.args[0]);
            let e = common::list::<f64>(p.value);
            let r = op(DoubleDouble::new(v[0], v[1]), DoubleDouble::new(v[2], v[3]));
            assert!(
                gap(r, e[0], e[1]) <= p.scale * eps(102),
                "{name} {:?}",
                p.args
            );
        }
    }
}

#[test]
fn fresh_points_of_sqrt_and_unit() {
    for p in points("sqrt") {
        let v = common::list::<f64>(p.args[0]);
        let e = common::list::<f64>(p.value);
        let r = DoubleDouble::new(v[0], v[1]).sqrt().unwrap();
        assert!(gap(r, e[0], e[1]) <= (e[0].abs() * eps(102)), "sqrt {v:?}");
    }
    for p in points("unit") {
        let k: u64 = p.args[0].parse().unwrap();
        let n: u64 = p.args[1].parse().unwrap();
        let e = common::list::<f64>(p.value);
        let r = unit(k, n).unwrap();
        assert!(gap(r.re, e[0], e[1]) <= eps(102), "unit re {k} {n}");
        assert!(gap(r.im, e[2], e[3]) <= eps(102), "unit im {k} {n}");
    }
}

#[test]
fn fresh_points_of_dft_and_rfft() {
    for p in points("dft") {
        let dir = if p.args[0] == "-1" {
            Direction::Forward
        } else {
            Direction::Inverse
        };
        let x = cx(&common::list::<f64>(p.args[1]));
        let e = cx(&common::list::<f64>(p.value));
        let n = x.len();
        let mut out = vec![ZERO; n];
        fft(
            &x,
            dir,
            &mut out,
            &mut vec![ZERO; fft_scratch_len(n).unwrap()],
        )
        .unwrap();
        let f = DoubleDouble::from(as_f64(n));
        for (k, (y, w)) in out.iter().zip(&e).enumerate() {
            let (re, im) = if dir == Direction::Inverse {
                (y.re * f, y.im * f)
            } else {
                (y.re, y.im)
            };
            let lim = p.scale * eps(100);
            assert!(gap(re, w.re.hi(), w.re.lo()) <= lim, "dft n {n} k {k}");
            assert!(gap(im, w.im.hi(), w.im.lo()) <= lim, "dft n {n} k {k}");
        }
    }
    for p in points("rfft") {
        let x = dd(&common::list::<f64>(p.args[0]));
        let e = cx(&common::list::<f64>(p.value));
        let mut out = vec![ZERO; x.len() / 2 + 1];
        rfft(
            &x,
            &mut out,
            &mut vec![ZERO; fft_scratch_len(x.len()).unwrap()],
        )
        .unwrap();
        for (y, w) in out.iter().zip(&e) {
            let lim = p.scale * eps(100);
            assert!(gap(y.re, w.re.hi(), w.re.lo()) <= lim, "rfft n {}", x.len());
            assert!(gap(y.im, w.im.hi(), w.im.lo()) <= lim, "rfft n {}", x.len());
        }
    }
}

#[test]
fn fresh_points_of_convolve_czt_and_deconvolve() {
    for p in points("convolve") {
        let a = dd(&common::list::<f64>(p.args[0]));
        let b = dd(&common::list::<f64>(p.args[1]));
        let e = dd(&common::list::<f64>(p.value));
        let mut out = vec![DoubleDouble::ZERO; a.len() + b.len() - 1];
        let mut sc = vec![ZERO; convolve_scratch_len(a.len(), b.len()).unwrap()];
        convolve(&a, &b, &mut out, &mut sc).unwrap();
        for (y, w) in out.iter().zip(&e) {
            assert!(
                gap(*y, w.hi(), w.lo()) <= p.scale * eps(100),
                "convolve {} {}",
                a.len(),
                b.len()
            );
        }
    }
    for p in points("czt") {
        let start: f64 = p.args[0].parse().unwrap();
        let step: f64 = p.args[1].parse().unwrap();
        let count: usize = p.args[2].parse().unwrap();
        let x = cx(&common::list::<f64>(p.args[3]));
        let e = cx(&common::list::<f64>(p.value));
        let mut out = vec![ZERO; count];
        let mut sc = vec![ZERO; czt_scratch_len(x.len(), count).unwrap()];
        czt(&x, start, step, &mut out, &mut sc).unwrap();
        for (y, w) in out.iter().zip(&e) {
            assert!(
                gap(y.re, w.re.hi(), w.re.lo()) <= p.scale * eps(95),
                "czt n {}",
                x.len()
            );
            assert!(
                gap(y.im, w.im.hi(), w.im.lo()) <= p.scale * eps(95),
                "czt n {}",
                x.len()
            );
        }
    }
    for p in points("deconvolve") {
        let y = dd(&common::list::<f64>(p.args[0]));
        let h = dd(&common::list::<f64>(p.args[1]));
        let e = common::list::<f64>(p.value);
        let mut out = vec![DoubleDouble::ZERO; y.len()];
        let mut sc = vec![ZERO; deconvolve_scratch_len(y.len()).unwrap()];
        let factor = deconvolve(&y, &h, &mut out, &mut sc).unwrap();
        for (r, w) in out.iter().zip(&e) {
            let lim = eps(100) * factor * as_f64(y.len()) * 5.0;
            assert!(gap(*r, *w, 0.0) <= lim, "deconvolve n {}", y.len());
        }
    }
}

#[test]
fn unit_edges_and_errors() {
    assert!(matches!(
        unit(1, 0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    for (k, n) in [
        (u64::MAX, 7),
        (7, 7),
        (0, 5),
        (3, u64::MAX),
        (u64::MAX, u64::MAX),
    ] {
        let u = unit(k, n).unwrap();
        assert!(u.re.is_finite() && u.im.is_finite());
    }
    let a = unit(u64::MAX, 1_000_003).unwrap();
    let b = unit(u64::MAX % 1_000_003, 1_000_003).unwrap();
    assert_eq!(
        (a.re.hi(), a.re.lo(), a.im.hi(), a.im.lo()),
        (b.re.hi(), b.re.lo(), b.im.hi(), b.im.lo())
    );
    for (k, n, re, im) in [
        (0, 4, 1.0, 0.0),
        (1, 4, 0.0, 1.0),
        (2, 4, -1.0, 0.0),
        (3, 4, 0.0, -1.0),
    ] {
        let u = unit(k, n).unwrap();
        assert_eq!(
            (u.re.hi(), u.re.lo(), u.im.hi(), u.im.lo()),
            (re, 0.0, im, 0.0),
            "unit {k} {n}"
        );
    }
}

#[test]
fn sqrt_and_operator_edges() {
    assert_eq!(DoubleDouble::ZERO.sqrt().unwrap().hi(), 0.0);
    for v in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let r = DoubleDouble::new(v, 0.0).sqrt();
        assert!(matches!(r, Err(Error::InvalidInput { .. })), "sqrt {v}");
    }
    let one = DoubleDouble::ONE;
    assert!(!(nan() + one).is_finite() && !(nan() * one).is_finite());
    assert!(!(one / DoubleDouble::ZERO).is_finite());
    assert_eq!((DoubleDouble::ZERO / one).hi(), 0.0);
    let big = DoubleDouble::new(f64::MAX, 0.0);
    assert!(!(big * big).is_finite() && !(big + big).is_finite());
    assert!(!nan().is_finite());
    let a = DoubleDouble::new(0.3, 1e-18);
    let b = DoubleDouble::new(-0.7, 3e-18);
    let (s, t) = (a - b, a + (-b));
    assert_eq!((s.hi(), s.lo()), (t.hi(), t.lo()));
}

#[test]
fn empty_and_wrong_length_inputs_leave_out_unchanged() {
    let mut out = [ZERO; 2];
    let r = fft(&[], Direction::Forward, &mut out, &mut []);
    assert!(r.is_err());
    assert_eq!(out, [ZERO; 2]);
    let x = [ZERO; 3];
    let mut short = [ZERO; 2];
    let r = fft(&x, Direction::Forward, &mut short, &mut [ZERO; 64]);
    assert!(matches!(r, Err(Error::Length { name: "out", .. })));
    let mut o = [ZERO; 3];
    let r = fft(&x, Direction::Forward, &mut o, &mut []);
    assert!(matches!(
        r,
        Err(Error::Length {
            name: "scratch",
            ..
        })
    ));
    let mut nothing = [DoubleDouble::ZERO; 0];
    assert!(convolve(&[], &[DoubleDouble::ONE], &mut nothing, &mut []).is_err());
    assert!(deconvolve(&[], &[], &mut nothing, &mut []).is_err());
}

#[test]
fn non_finite_inputs_are_rejected() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut x = [ZERO; 4];
        x[2].re = DoubleDouble::new(bad, 0.0);
        let mut out = [ZERO; 4];
        let r = fft(&x, Direction::Forward, &mut out, &mut [ZERO; 64]);
        assert!(matches!(r, Err(Error::InvalidInput { .. })), "fft {bad}");
        let ok = [ZERO; 3];
        let mut o = [ZERO; 2];
        let r = czt(&ok, bad, 0.5, &mut o, &mut [ZERO; 64]);
        assert!(
            matches!(r, Err(Error::InvalidInput { .. })),
            "czt start {bad}"
        );
        let r = czt(&ok, 0.5, bad, &mut o, &mut [ZERO; 64]);
        assert!(
            matches!(r, Err(Error::InvalidInput { .. })),
            "czt step {bad}"
        );
    }
    let mut o = [ZERO; 2];
    assert!(czt(&[ZERO; 3], -0.5, 5e-324, &mut o, &mut [ZERO; 64]).is_ok());
    assert!(czt(&[ZERO; 3], 0.0, 0.0, &mut [], &mut [ZERO; 64]).is_err());
}

#[test]
fn scratch_lengths_report_overflow_and_zero() {
    assert!(matches!(
        fft_scratch_len(usize::MAX),
        Err(Error::Overflow { .. })
    ));
    assert!(convolve_scratch_len(usize::MAX, 2).is_err());
    assert!(czt_scratch_len(usize::MAX, usize::MAX).is_err());
    assert!(deconvolve_scratch_len(usize::MAX).is_err());
}

#[test]
fn deconvolve_errors() {
    let y = [DoubleDouble::ONE; 2];
    let mut out = [DoubleDouble::ZERO; 2];
    let mut sc = vec![ZERO; deconvolve_scratch_len(2).unwrap()];
    for h in [
        [DoubleDouble::ZERO; 2],
        [DoubleDouble::ONE, -DoubleDouble::ONE],
    ] {
        let r = deconvolve(&y, &h, &mut out, &mut sc);
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "h", .. })),
            "{h:?}"
        );
    }
    let r = deconvolve(&y, &[DoubleDouble::ONE; 3], &mut out, &mut sc);
    assert!(matches!(r, Err(Error::Length { .. })));
    let delta = [DoubleDouble::ONE, DoubleDouble::ZERO];
    let f = deconvolve(&y, &delta, &mut out, &mut sc).unwrap();
    assert!((f - 1.0).abs() < 1e-30);
}

#[test]
fn real_transform_edges() {
    for n in 1..=5 {
        let x = vec![DoubleDouble::ONE; n];
        let mut out = vec![ZERO; n / 2 + 1];
        rfft(&x, &mut out, &mut vec![ZERO; fft_scratch_len(n).unwrap()]).unwrap();
        assert_eq!(out.len(), n / 2 + 1);
    }
    let x = [
        ComplexDouble {
            re: DoubleDouble::from(1.0),
            im: DoubleDouble::from(9.0),
        },
        ComplexDouble {
            re: DoubleDouble::from(2.0),
            im: DoubleDouble::from(0.5),
        },
        ComplexDouble {
            re: DoubleDouble::from(3.0),
            im: DoubleDouble::from(7.0),
        },
    ];
    let mut y = x;
    y[0].im = DoubleDouble::from(-4.0);
    y[2].im = DoubleDouble::from(8.0);
    let (mut a, mut b) = ([DoubleDouble::ZERO; 4], [DoubleDouble::ZERO; 4]);
    let mut sc = vec![ZERO; fft_scratch_len(4).unwrap()];
    irfft(&x, &mut a, &mut sc).unwrap();
    irfft(&y, &mut b, &mut sc).unwrap();
    for (p, q) in a.iter().zip(&b) {
        assert_eq!((p.hi(), p.lo()), (q.hi(), q.lo()));
    }
}

#[test]
fn variances_reject_bad_std_dev_and_are_never_negative() {
    let x = [ZERO; 4];
    let mut out = [ZERO; 4];
    let mut var = [ComplexVariance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    }; 4];
    let mut sc = [ZERO; 64];
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let sd = [[bad, 0.0]; 4];
        let r = fft_u(&x, Direction::Forward, &sd, &mut out, &mut var, &mut sc);
        assert!(
            matches!(r, Err(Error::InvalidInput { .. })),
            "std_dev {bad}"
        );
    }
    let r = fft_u(
        &x,
        Direction::Forward,
        &[[0.0; 2]; 3],
        &mut out,
        &mut var,
        &mut sc,
    );
    assert!(matches!(r, Err(Error::Length { .. })));
    let sd = [[0.25, 0.5]; 4];
    fft_u(&x, Direction::Forward, &sd, &mut out, &mut var, &mut sc).unwrap();
    for v in var {
        assert!(v.re >= 0.0 && v.im >= 0.0);
        assert!(v.cov * v.cov <= v.re * v.im * (1.0 + eps(40)));
    }
}

#[test]
fn fresh_points_are_not_fixture_rows() {
    for name in [
        "add",
        "sub",
        "mul",
        "div",
        "sqrt",
        "unit",
        "dft",
        "rfft",
        "convolve",
        "czt",
        "deconvolve",
    ] {
        let fixed = common::rows(name);
        for p in points(name) {
            assert!(
                fixed.iter().all(|r| r.args != p.args),
                "{name} {:?}",
                p.args
            );
        }
    }
}
