//! SVERIF checks: fresh oracle points and the edge cases of docs/sverif/dod.md.
//!
//! The crate has no f32 form (PLAN.md, "Limits of the scope"), so each check runs in f64 only.

#[cfg(test)]
mod common;

use ricemath_xprec_fft::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error, convolve, convolve_scratch_len,
    convolve_u, czt, czt_scratch_len, czt_u, deconvolve, deconvolve_scratch_len, deconvolve_u, fft,
    fft_scratch_len, fft_u, irfft, rfft, rfft_u, unit,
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

#[cfg(test)]
fn is_std_dev(r: &Result<(), Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if name.starts_with("std_dev"))
}

#[test]
fn fft_overflow_never_gives_ok_with_nan() {
    let big = DoubleDouble::from(1e308);
    let mark = ComplexDouble {
        re: DoubleDouble::ONE,
        im: -DoubleDouble::ONE,
    };
    for n in [1, 2, 3, 4, 5, 7, 8, 9, 10, 11] {
        for direction in [Direction::Forward, Direction::Inverse] {
            let x = vec![ComplexDouble { re: big, im: big }; n];
            let mut out = vec![mark; n];
            let mut sc = vec![ZERO; fft_scratch_len(n).unwrap()];
            match fft(&x, direction, &mut out, &mut sc) {
                Ok(()) => assert!(
                    out.iter().all(|c| c.re.is_finite() && c.im.is_finite()),
                    "Ok with a non-finite result: n={n}, {direction:?}, {out:?}"
                ),
                Err(e) => {
                    assert_eq!(e, Error::Overflow { function: "fft" });
                    assert!(out.iter().all(|c| *c == mark));
                }
            }
        }
    }
}

#[test]
fn convolve_overflow_never_gives_ok_with_nan() {
    let big = DoubleDouble::from(1e308);
    let a = [big; 4];
    let mut o = [DoubleDouble::ZERO; 7];
    let mut sc = vec![ZERO; convolve_scratch_len(4, 4).unwrap()];
    match convolve(&a, &a, &mut o, &mut sc) {
        Ok(()) => assert!(
            o.iter().all(|v| v.is_finite()),
            "Ok with a non-finite result"
        ),
        Err(e) => assert!(matches!(e, Error::Overflow { .. }), "{e:?}"),
    }
}

#[test]
fn every_u_function_rejects_bad_std_dev() {
    let x = [ZERO; 4];
    let xr = [DoubleDouble::ONE; 4];
    let zv = ComplexVariance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    };
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let sd2 = [[bad, 0.0]; 4];
        let sd1 = [bad; 4];
        let good1 = [0.5; 4];
        let mut out = [ZERO; 4];
        let mut var = [zv; 4];
        let mut sc = vec![ZERO; 128];
        let r = fft_u(&x, Direction::Forward, &sd2, &mut out, &mut var, &mut sc);
        assert!(is_std_dev(&r), "fft_u {bad}: {r:?}");
        let mut out3 = [ZERO; 3];
        let mut var3 = [zv; 3];
        let r = rfft_u(&xr, &sd2, &mut out3, &mut var3, &mut sc);
        assert!(is_std_dev(&r), "rfft_u {bad}: {r:?}");
        let r = czt_u(&x, 0.0, 0.25, &sd2, &mut out, &mut var, &mut sc);
        assert!(is_std_dev(&r), "czt_u {bad}: {r:?}");
        let mut o = [DoubleDouble::ZERO; 7];
        let mut v = [0.0; 7];
        let r = convolve_u(&xr, &xr, &sd1, &good1, &mut o, &mut v, &mut sc);
        assert!(is_std_dev(&r), "convolve_u a {bad}: {r:?}");
        let r = convolve_u(&xr, &xr, &good1, &sd1, &mut o, &mut v, &mut sc);
        assert!(is_std_dev(&r), "convolve_u b {bad}: {r:?}");
        let mut o4 = [DoubleDouble::ZERO; 4];
        let mut v4 = [0.0; 4];
        let h = [
            DoubleDouble::ONE,
            DoubleDouble::ZERO,
            DoubleDouble::ZERO,
            DoubleDouble::ZERO,
        ];
        let r = deconvolve_u(&xr, &h, &sd1, &mut o4, &mut v4, &mut sc).map(|_| ());
        assert!(is_std_dev(&r), "deconvolve_u {bad}: {r:?}");
    }
}

#[test]
fn error_calls_leave_out_unchanged() {
    let mark = DoubleDouble::from(5.0);
    let cmark = ComplexDouble { re: mark, im: mark };
    let x = [ZERO; 4];
    let xr = [DoubleDouble::ONE; 4];
    let mut sc = vec![ZERO; 128];
    // fft: wrong output length, non-finite input
    let mut out = [cmark; 3];
    assert!(fft(&x, Direction::Forward, &mut out, &mut sc).is_err());
    assert!(out.iter().all(|c| *c == cmark));
    let mut bad = x;
    bad[1].re = nan();
    let mut out = [cmark; 4];
    assert!(fft(&bad, Direction::Forward, &mut out, &mut sc).is_err());
    assert!(out.iter().all(|c| *c == cmark));
    // rfft: wrong length
    let mut out = [cmark; 4];
    assert!(rfft(&xr, &mut out, &mut sc).is_err());
    assert!(out.iter().all(|c| *c == cmark));
    // convolve: wrong length, non-finite input
    let mut o = [mark; 3];
    assert!(convolve(&xr, &xr, &mut o, &mut sc).is_err());
    assert!(o.iter().all(|v| *v == mark));
    let mut o = [mark; 7];
    assert!(convolve(&[nan(); 4], &xr, &mut o, &mut sc).is_err());
    assert!(o.iter().all(|v| *v == mark));
    // czt: non-finite start
    let mut out = [cmark; 4];
    assert!(czt(&x, f64::NAN, 0.25, &mut out, &mut sc).is_err());
    assert!(out.iter().all(|c| *c == cmark));
    // deconvolve: zero spectrum, wrong length
    let mut o = [mark; 4];
    assert!(deconvolve(&xr, &[DoubleDouble::ZERO; 4], &mut o, &mut sc).is_err());
    assert!(o.iter().all(|v| *v == mark));
    assert!(deconvolve(&xr, &[DoubleDouble::ONE; 3], &mut o, &mut sc).is_err());
    assert!(o.iter().all(|v| *v == mark));
    // fft_u: bad std_dev
    let mut out = [cmark; 4];
    let mut var = [ComplexVariance {
        re: 9.0,
        im: 9.0,
        cov: 9.0,
    }; 4];
    let r = fft_u(
        &x,
        Direction::Forward,
        &[[-1.0, 0.0]; 4],
        &mut out,
        &mut var,
        &mut sc,
    );
    assert!(r.is_err());
    assert!(out.iter().all(|c| *c == cmark));
    assert!(var.iter().all(|v| v.re.to_bits() == 9.0_f64.to_bits()
        && v.im.to_bits() == 9.0_f64.to_bits()
        && v.cov.to_bits() == 9.0_f64.to_bits()));
}

#[cfg(test)]
fn lcg(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *s >> 11
}

#[cfg(test)]
fn small(v: DoubleDouble) -> f64 {
    (v.hi() + v.lo()).abs()
}

#[test]
fn unit_circle_property_for_2000_random_pairs() {
    let mut s = 0x1234_5678_9abc_def0_u64;
    for _ in 0..2000 {
        let n = lcg(&mut s) % 1_000_000 + 1;
        let k = lcg(&mut s) % (2 * n);
        let u = unit(k, n).unwrap();
        let r = u.re * u.re + u.im * u.im - DoubleDouble::ONE;
        assert!(small(r) < eps(100), "unit({k},{n}): {}", small(r));
    }
}

#[test]
fn unit_symmetry_closure_and_root_sum() {
    let mut s = 0x0fed_cba9_8765_4321_u64;
    for _ in 0..500 {
        let n = (lcg(&mut s) % 1_000_000 + 1) * 2;
        let k = lcg(&mut s) % n;
        let u = unit(k, n).unwrap();
        let c = unit(n - k, n).unwrap();
        assert!(
            small(u.re - c.re) < eps(102) && small(u.im + c.im) < eps(102),
            "conj {k} {n}"
        );
        let h = unit(k + n / 2, n).unwrap();
        assert!(
            small(u.re + h.re) < eps(102) && small(u.im + h.im) < eps(102),
            "half {k} {n}"
        );
        let a = lcg(&mut s) % n;
        let b = lcg(&mut s) % n;
        let (ua, ub, uab) = (
            unit(a, n).unwrap(),
            unit(b, n).unwrap(),
            unit(a + b, n).unwrap(),
        );
        let re = ua.re * ub.re - ua.im * ub.im;
        let im = ua.re * ub.im + ua.im * ub.re;
        assert!(
            small(re - uab.re) < eps(100) && small(im - uab.im) < eps(100),
            "closure {a} {b} {n}"
        );
    }
    for n in [2_u64, 3, 4, 5, 6, 7, 8, 12, 17, 64, 100, 257] {
        let (mut re, mut im) = (DoubleDouble::ZERO, DoubleDouble::ZERO);
        for k in 0..n {
            let u = unit(k, n).unwrap();
            re = re + u.re;
            im = im + u.im;
        }
        let bound = f64::from(u32::try_from(n).unwrap()) * eps(102);
        assert!(small(re) < bound && small(im) < bound, "sum n={n}");
    }
}

// These helpers build property inputs, not oracle fixture values.
#[cfg(test)]
fn samples(n: usize) -> Vec<ComplexDouble> {
    (0..n)
        .map(|j| ComplexDouble {
            re: DoubleDouble::new(as_f64((j * 17 + 3) % 31) / 32.0 - 0.5, eps(60)),
            im: DoubleDouble::new(as_f64((j * 11 + 7) % 29) / 32.0 - 0.5, -eps(61)),
        })
        .collect()
}

#[cfg(test)]
fn transform(x: &[ComplexDouble], direction: Direction) -> Vec<ComplexDouble> {
    let mut out = vec![ZERO; x.len()];
    fft(
        x,
        direction,
        &mut out,
        &mut vec![ZERO; fft_scratch_len(x.len()).unwrap()],
    )
    .unwrap();
    out
}

#[cfg(test)]
fn product(a: &[DoubleDouble], b: &[DoubleDouble]) -> Vec<DoubleDouble> {
    let mut out = vec![DoubleDouble::ZERO; a.len() + b.len() - 1];
    convolve(
        a,
        b,
        &mut out,
        &mut vec![ZERO; convolve_scratch_len(a.len(), b.len()).unwrap()],
    )
    .unwrap();
    out
}

#[cfg(test)]
fn close_real(a: DoubleDouble, b: DoubleDouble, limit: f64) {
    assert!(small(a - b) <= limit, "{a:?} versus {b:?}, bound {limit}");
}

#[cfg(test)]
fn close_complex(a: ComplexDouble, b: ComplexDouble, limit: f64) {
    close_real(a.re, b.re, limit);
    close_real(a.im, b.im, limit);
}

#[cfg(test)]
fn same_bits(a: DoubleDouble, b: DoubleDouble) {
    assert_eq!(a.hi().to_bits(), b.hi().to_bits());
    assert_eq!(a.lo().to_bits(), b.lo().to_bits());
}

#[cfg(test)]
fn normalized(a: DoubleDouble) {
    assert!(a.is_finite());
    let hi = a.hi().abs();
    let ulp = f64::from_bits(hi.to_bits() + 1) - hi;
    assert!(a.lo().abs() <= ulp / 2.0, "{a:?}");
}

// Decode an exact dyadic value in units of 2^-scale. Inputs fit in i128.
#[cfg(test)]
fn dyadic_integer(x: f64, scale: i32) -> i128 {
    if x == 0.0 {
        return 0;
    }
    let bits = x.to_bits();
    let exponent = i32::try_from((bits >> 52) & 0x7ff).unwrap();
    let mantissa = i128::from(bits & ((1_u64 << 52) - 1));
    let (mantissa, shift) = if exponent == 0 {
        (mantissa, scale - 1074)
    } else {
        (mantissa + (1_i128 << 52), exponent - 1075 + scale)
    };
    let value = if shift >= 0 {
        mantissa << shift
    } else {
        assert_eq!(mantissa % (1_i128 << -shift), 0);
        mantissa >> -shift
    };
    if bits >> 63 == 0 { value } else { -value }
}

#[test]
fn new_preserves_exact_dyadic_sum_and_normalizes() {
    let mut seed = 71;
    for _ in 0..2000 {
        let a = i32::try_from(lcg(&mut seed) % 2_000_001).unwrap() - 1_000_000;
        let b = i32::try_from(lcg(&mut seed) % 2_000_001).unwrap() - 1_000_000;
        let hi = f64::from(a) / 64.0;
        let lo = f64::from(b) * eps(60);
        for (hi, lo) in [(hi, lo), (lo, hi), (hi, -hi)] {
            let result = DoubleDouble::new(hi, lo);
            assert_eq!(
                dyadic_integer(result.hi(), 60) + dyadic_integer(result.lo(), 60),
                dyadic_integer(hi, 60) + dyadic_integer(lo, 60)
            );
            normalized(result);
        }
    }
}

#[test]
fn multiplication_underflow_has_measurable_integer_error() {
    // Integer operands give an exact product in units of 2^-1104, near 1e-300.
    let a = (1_u64 << 52) + 1_234_567;
    let b = (1_u64 << 52) + 7_654_321;
    let operand =
        |v: u64| (eps(-52) + f64::from(u32::try_from(v - (1_u64 << 52)).unwrap())) * eps(552);
    let result = DoubleDouble::from(operand(a)) * DoubleDouble::from(operand(b));
    let exact = i128::from(a) * i128::from(b);
    let actual = dyadic_integer(result.hi(), 1104) + dyadic_integer(result.lo(), 1104);
    assert_ne!(actual, exact);
    assert!((actual - exact).abs() <= (1_i128 << 30));
    println!(
        "exact integer error {} / {} near 1e-300",
        (actual - exact).abs(),
        exact
    );
}

#[test]
fn real_round_trips_and_czt_fft_identity() {
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    let started = std::time::Instant::now();
    for n in 1..=30 {
        let x: Vec<_> = samples(n).iter().map(|v| v.re).collect();
        let mut spectrum = vec![ZERO; n / 2 + 1];
        let mut scratch = vec![ZERO; fft_scratch_len(n).unwrap()];
        rfft(&x, &mut spectrum, &mut scratch).unwrap();
        let mut out = vec![DoubleDouble::ZERO; n];
        irfft(&spectrum, &mut out, &mut scratch).unwrap();
        for (a, b) in x.iter().zip(&out) {
            close_real(*a, *b, x.iter().map(|v| small(*v)).sum::<f64>() * eps(95));
        }
    }
    // Powers of two make 1/n exact as an f64 input to czt.
    for n in [1, 2, 4, 8, 16, 32, 64, 128] {
        let x = samples(n);
        let expected = transform(&x, Direction::Forward);
        let mut out = vec![ZERO; n];
        let mut scratch = vec![ZERO; czt_scratch_len(n, n).unwrap()];
        czt(&x, 0.0, 1.0 / as_f64(n), &mut out, &mut scratch).unwrap();
        for (a, b) in out.iter().zip(expected) {
            close_complex(*a, b, signal_size(&x) * eps(94));
        }
    }
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    assert!(started.elapsed().as_secs_f64() < 5.0);
}

#[cfg(test)]
fn check_fft_round_trips(lengths: impl Iterator<Item = usize>) {
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    let started = std::time::Instant::now();
    for n in lengths {
        let x = samples(n);
        let out = transform(&transform(&x, Direction::Forward), Direction::Inverse);
        let tolerance = signal_size(&x) * eps(95);
        for (a, b) in x.iter().zip(out) {
            close_complex(*a, b, tolerance);
        }
    }
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    assert!(started.elapsed().as_secs_f64() < 5.0);
}

#[test]
fn fft_round_trips_lengths_1_to_100() {
    check_fft_round_trips(1..=100);
}

#[test]
fn fft_round_trips_lengths_101_to_125() {
    check_fft_round_trips(101..=125);
}

#[test]
fn fft_round_trips_lengths_126_to_150() {
    check_fft_round_trips(126..=150);
}

#[test]
fn fft_round_trips_lengths_151_to_175() {
    check_fft_round_trips(151..=175);
}

#[test]
fn fft_round_trips_lengths_176_to_200() {
    check_fft_round_trips(176..=200);
}

#[test]
fn fft_round_trips_large_lengths() {
    check_fft_round_trips([1009, 4096].into_iter());
}

#[test]
fn fft_parseval_linearity_shift_and_real_symmetry() {
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    let started = std::time::Instant::now();
    for n in (1..=64).chain([97]) {
        let x = samples(n);
        let y = transform(&x, Direction::Forward);
        let energy = |v: &[ComplexDouble]| {
            v.iter()
                .fold(DoubleDouble::ZERO, |s, z| s + z.re * z.re + z.im * z.im)
        };
        let expected = energy(&x) * DoubleDouble::from(as_f64(n));
        close_real(energy(&y), expected, small(expected) * eps(93));
        let other: Vec<_> = x.iter().rev().copied().collect();
        let other_fft = transform(&other, Direction::Forward);
        let combined: Vec<_> = x
            .iter()
            .zip(other)
            .map(|(a, b)| ComplexDouble {
                re: a.re * DoubleDouble::from(0.5) - b.re,
                im: a.im * DoubleDouble::from(0.5) - b.im,
            })
            .collect();
        for ((a, b), c) in transform(&combined, Direction::Forward)
            .iter()
            .zip(&y)
            .zip(other_fft)
        {
            close_complex(
                *a,
                ComplexDouble {
                    re: b.re * DoubleDouble::from(0.5) - c.re,
                    im: b.im * DoubleDouble::from(0.5) - c.im,
                },
                as_f64(n) * eps(95),
            );
        }
        let mut shifted = x.clone();
        shifted.rotate_right(1);
        for (k, (a, b)) in transform(&shifted, Direction::Forward)
            .iter()
            .zip(&y)
            .enumerate()
        {
            let u = unit(u64::try_from(k).unwrap(), u64::try_from(n).unwrap()).unwrap();
            close_complex(
                *a,
                ComplexDouble {
                    re: b.re * u.re + b.im * u.im,
                    im: b.im * u.re - b.re * u.im,
                },
                as_f64(n) * eps(95),
            );
        }
    }
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    assert!(started.elapsed().as_secs_f64() < 5.0);
}

#[test]
fn fft_real_symmetry_and_half_spectrum() {
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    let started = std::time::Instant::now();
    for n in (1..=64).chain([97]) {
        let x = samples(n);
        let real: Vec<_> = x.iter().map(|z| z.re).collect();
        let complex: Vec<_> = real
            .iter()
            .map(|re| ComplexDouble {
                re: *re,
                im: DoubleDouble::ZERO,
            })
            .collect();
        let full = transform(&complex, Direction::Forward);
        // Finding F8: the Bluestein DC bin is real only up to roundoff.
        if n == 7 {
            assert!(small(full[0].im) > 0.0);
        }
        close_real(full[0].im, DoubleDouble::ZERO, as_f64(n) * eps(95));
        for k in 1..n {
            close_complex(
                full[k],
                ComplexDouble {
                    re: full[n - k].re,
                    im: -full[n - k].im,
                },
                as_f64(n) * eps(95),
            );
        }
        let mut half = vec![ZERO; n / 2 + 1];
        rfft(
            &real,
            &mut half,
            &mut vec![ZERO; fft_scratch_len(n).unwrap()],
        )
        .unwrap();
        for (a, b) in half.iter().zip(full) {
            close_complex(*a, b, as_f64(n) * eps(95));
        }
    }
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    assert!(started.elapsed().as_secs_f64() < 5.0);
}

#[test]
fn convolution_properties_and_circular_deconvolution() {
    for (n, m) in [(1, 1), (1, 5), (5, 1), (7, 13), (8, 9), (13, 17)] {
        let a: Vec<_> = samples(n).iter().map(|z| z.re).collect();
        let b: Vec<_> = samples(m).iter().map(|z| z.im).collect();
        let ab = product(&a, &b);
        assert_eq!(ab.len(), n + m - 1);
        for (x, y) in ab.iter().zip(product(&b, &a)) {
            close_real(*x, y, as_f64(n * m) * eps(100));
        }
        for (x, y) in a.iter().zip(product(&a, &[DoubleDouble::ONE])) {
            close_real(*x, y, as_f64(n) * eps(100));
        }
        let sum = |v: &[DoubleDouble]| v.iter().fold(DoubleDouble::ZERO, |s, x| s + *x);
        close_real(
            sum(&ab),
            sum(&a) * sum(&b),
            a.iter().map(|v| small(*v)).sum::<f64>()
                * b.iter().map(|v| small(*v)).sum::<f64>()
                * eps(100),
        );
        let c = [
            DoubleDouble::from(0.25),
            DoubleDouble::from(-0.5),
            DoubleDouble::ONE,
        ];
        for (x, y) in product(&ab, &c).iter().zip(product(&a, &product(&b, &c))) {
            close_real(*x, y, eps(97));
        }
    }
    for n in 2..=30 {
        let y: Vec<_> = samples(n).iter().map(|z| z.re).collect();
        let mut h = vec![DoubleDouble::ZERO; n];
        h[0] = DoubleDouble::ONE;
        h[1] = DoubleDouble::from(0.25);
        let mut x = vec![DoubleDouble::ZERO; n];
        let factor = deconvolve(
            &y,
            &h,
            &mut x,
            &mut vec![ZERO; deconvolve_scratch_len(n).unwrap()],
        )
        .unwrap();
        let linear = product(&x, &h);
        for j in 0..n {
            let folded = linear[j] + linear.get(j + n).copied().unwrap_or(DoubleDouble::ZERO);
            close_real(folded, y[j], factor * as_f64(n) * eps(100));
        }
        // A zero-padded linear convolution equals its circular FFT product.
        let mut padded_x = vec![ZERO; 2 * n];
        let mut padded_h = padded_x.clone();
        for j in 0..n {
            padded_x[j].re = x[j];
            padded_h[j].re = h[j];
        }
        let a = transform(&padded_x, Direction::Forward);
        let b = transform(&padded_h, Direction::Forward);
        let spectrum: Vec<_> = a
            .iter()
            .zip(b)
            .map(|(a, b)| ComplexDouble {
                re: a.re * b.re - a.im * b.im,
                im: a.re * b.im + a.im * b.re,
            })
            .collect();
        let circular = transform(&spectrum, Direction::Inverse);
        for (a, b) in circular.iter().zip(linear) {
            close_real(a.re, b, as_f64(n) * eps(100));
            close_real(a.im, DoubleDouble::ZERO, as_f64(n) * eps(100));
        }
    }
}

#[test]
fn czt_zero_count_and_zero_step() {
    let x = samples(7);
    assert!(matches!(
        czt(&x, 0.0, 0.25, &mut [], &mut []),
        Err(Error::Length { .. } | Error::InvalidInput { .. })
    ));
    for start in [0.0, 0.125, -0.25] {
        let mut out = [ZERO; 9];
        czt(
            &x,
            start,
            0.0,
            &mut out,
            &mut vec![ZERO; czt_scratch_len(7, 9).unwrap()],
        )
        .unwrap();
        let mut expected = ZERO;
        for (j, z) in x.iter().enumerate() {
            let u = unit(u64::try_from(j).unwrap(), 8).unwrap();
            let u = if start == 0.0 {
                unit(0, 1).unwrap()
            } else if start < 0.0 {
                unit(u64::try_from(j).unwrap() * 3, 4).unwrap()
            } else {
                u
            };
            expected.re = expected.re + z.re * u.re + z.im * u.im;
            expected.im = expected.im + z.im * u.re - z.re * u.im;
        }
        for z in out {
            close_complex(z, expected, 7.0 * eps(95));
        }
    }
}

#[test]
fn arithmetic_properties_and_sorted_square_roots() {
    let mut seed = 93;
    for _ in 0..2000 {
        let a = DoubleDouble::new(
            f64::from(u32::try_from(lcg(&mut seed) % 10000 + 1).unwrap()) / 64.0,
            eps(60),
        );
        let b = DoubleDouble::new(
            f64::from(u32::try_from(lcg(&mut seed) % 10000 + 1).unwrap()) / 64.0,
            -eps(61),
        );
        same_bits(a + b, b + a);
        same_bits(a * b, b * a);
        same_bits(a + DoubleDouble::ZERO, a);
        same_bits(a * DoubleDouble::ONE, a);
        for result in [a + b, a - b, a * b, a / b] {
            normalized(result);
        }
    }
    let mut previous = DoubleDouble::ZERO;
    for j in 1..=1000 {
        let x = DoubleDouble::from(as_f64(j) / 32.0);
        let root = x.sqrt().unwrap();
        assert!(root.hi() >= previous.hi());
        close_real(root * root, x, small(x) * eps(101));
        previous = root;
    }
}

#[cfg(test)]
fn zero_variance() -> ComplexVariance {
    ComplexVariance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    }
}

#[test]
fn all_uncertain_values_match_bits_and_zero_variances() {
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    let started = std::time::Instant::now();
    for n in 1..=30 {
        let x = samples(n);
        let real: Vec<_> = x.iter().map(|z| z.re).collect();
        let mut out = vec![ZERO; n];
        let mut variance = vec![zero_variance(); n];
        let mut scratch = vec![ZERO; fft_scratch_len(n).unwrap()];
        for direction in [Direction::Forward, Direction::Inverse] {
            fft_u(
                &x,
                direction,
                &[[0.0; 2]],
                &mut out,
                &mut variance,
                &mut scratch,
            )
            .unwrap();
            check_uncertain_complex(&out, &transform(&x, direction), &variance);
        }
        let mut half = vec![ZERO; n / 2 + 1];
        let mut half_expected = half.clone();
        let mut half_var = vec![zero_variance(); half.len()];
        rfft_u(&real, &[[0.0; 2]], &mut half, &mut half_var, &mut scratch).unwrap();
        rfft(&real, &mut half_expected, &mut scratch).unwrap();
        check_uncertain_complex(&half, &half_expected, &half_var);
        let mut scratch = vec![ZERO; czt_scratch_len(n, n).unwrap()];
        czt_u(
            &x,
            0.125,
            -0.03125,
            &[[0.0; 2]],
            &mut out,
            &mut variance,
            &mut scratch,
        )
        .unwrap();
        let mut expected = vec![ZERO; n];
        czt(&x, 0.125, -0.03125, &mut expected, &mut scratch).unwrap();
        check_uncertain_complex(&out, &expected, &variance);
        check_uncertain_real(&real);
    }
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    assert!(started.elapsed().as_secs_f64() < 5.0);
}

#[cfg(test)]
fn check_uncertain_complex(
    out: &[ComplexDouble],
    expected: &[ComplexDouble],
    variance: &[ComplexVariance],
) {
    for ((a, b), v) in out.iter().zip(expected).zip(variance) {
        same_bits(a.re, b.re);
        same_bits(a.im, b.im);
        assert!(v.re == 0.0 && v.im == 0.0 && v.cov == 0.0);
    }
}

#[cfg(test)]
fn check_uncertain_real(real: &[DoubleDouble]) {
    let n = real.len();
    let b = [DoubleDouble::ONE, DoubleDouble::from(-0.25)];
    let expected = product(real, &b);
    let mut out = vec![DoubleDouble::ZERO; expected.len()];
    let mut variance = vec![0.0; out.len()];
    convolve_u(
        real,
        &b,
        &[0.0],
        &[0.0],
        &mut out,
        &mut variance,
        &mut vec![ZERO; convolve_scratch_len(n, 2).unwrap()],
    )
    .unwrap();
    for (a, b) in out.iter().zip(expected) {
        same_bits(*a, b);
    }
    assert!(variance.iter().all(|v| *v == 0.0));
    let mut h = vec![DoubleDouble::ZERO; n];
    h[0] = DoubleDouble::from(2.0);
    let mut expected = vec![DoubleDouble::ZERO; n];
    let mut scratch = vec![ZERO; deconvolve_scratch_len(n).unwrap()];
    let factor = deconvolve(real, &h, &mut expected, &mut scratch).unwrap();
    out.resize(n, DoubleDouble::ZERO);
    variance.resize(n, 0.0);
    let uncertain = deconvolve_u(real, &h, &[0.0], &mut out, &mut variance, &mut scratch).unwrap();
    assert_eq!(factor.to_bits(), uncertain.to_bits());
    for (a, b) in out.iter().zip(expected) {
        same_bits(*a, b);
    }
    assert!(variance.iter().all(|v| *v == 0.0));
}

// Direct sums use the published map in spec/dft.yaml; no FFT builds the expectation.
#[cfg(test)]
fn direct_variance(
    n: usize,
    k: usize,
    sd: &[[f64; 2]],
    inverse: bool,
    real: bool,
) -> ComplexVariance {
    let mut re = DoubleDouble::ZERO;
    let mut im = re;
    let mut cov = re;
    for (j, s) in sd.iter().enumerate() {
        let u = unit(u64::try_from(j * k).unwrap(), u64::try_from(n).unwrap()).unwrap();
        let c = u.re;
        let sgn = if inverse { u.im } else { -u.im };
        let p = DoubleDouble::from(s[0]) * DoubleDouble::from(s[0]);
        let q = if real {
            DoubleDouble::ZERO
        } else {
            DoubleDouble::from(s[1]) * DoubleDouble::from(s[1])
        };
        re = re + c * c * p + sgn * sgn * q;
        im = im + sgn * sgn * p + c * c * q;
        cov = cov + c * sgn * (p - q);
    }
    let norm = if inverse {
        DoubleDouble::from(as_f64(n) * as_f64(n))
    } else {
        DoubleDouble::ONE
    };
    ComplexVariance {
        re: (re / norm).hi(),
        im: (im / norm).hi(),
        cov: (cov / norm).hi(),
    }
}

#[cfg(test)]
fn close_variance(a: ComplexVariance, b: ComplexVariance) {
    // Returned variances are f64, so allow eight f64 ulps at this scale.
    let bound = (b.re + b.im).abs().max(1.0) * f64::EPSILON * 8.0;
    assert!(
        (a.re - b.re).abs() <= bound
            && (a.im - b.im).abs() <= bound
            && (a.cov - b.cov).abs() <= bound,
        "{a:?} versus {b:?}"
    );
}

#[test]
fn fft_and_rfft_variances_match_direct_sums() {
    for n in 1..=20 {
        let x = samples(n);
        let sd: Vec<_> = (0..n)
            .map(|j| [as_f64(j + 1) / 32.0, as_f64(n - j) / 64.0])
            .collect();
        let mut out = vec![ZERO; n];
        let mut variance = vec![zero_variance(); n];
        let mut scratch = vec![ZERO; fft_scratch_len(n).unwrap()];
        for inverse in [false, true] {
            let direction = if inverse {
                Direction::Inverse
            } else {
                Direction::Forward
            };
            fft_u(&x, direction, &sd, &mut out, &mut variance, &mut scratch).unwrap();
            for (k, v) in variance.iter().enumerate() {
                close_variance(*v, direct_variance(n, k, &sd, inverse, false));
            }
        }
        out.resize(n / 2 + 1, ZERO);
        variance.resize(n / 2 + 1, zero_variance());
        let real: Vec<_> = x.iter().map(|z| z.re).collect();
        rfft_u(&real, &sd, &mut out, &mut variance, &mut scratch).unwrap();
        for (k, v) in variance.iter().enumerate() {
            close_variance(*v, direct_variance(n, k, &sd, false, true));
        }
    }
}

#[test]
fn uniform_uncertainty_conserves_total_variance() {
    for n in 1..=30 {
        let x = samples(n);
        let mut out = vec![ZERO; n];
        let mut variance = vec![zero_variance(); n];
        let mut scratch = vec![ZERO; fft_scratch_len(n).unwrap()];
        for (sd, multiplier) in [([0.25, 0.0], 1.0), ([0.25, 0.25], 2.0)] {
            fft_u(
                &x,
                Direction::Forward,
                &[sd],
                &mut out,
                &mut variance,
                &mut scratch,
            )
            .unwrap();
            let expected = DoubleDouble::from(as_f64(n) * multiplier / 16.0);
            for v in &variance {
                close_real(
                    DoubleDouble::from(v.re) + DoubleDouble::from(v.im),
                    expected,
                    small(expected) * eps(95),
                );
            }
        }
    }
}

#[test]
fn error_variants_and_failing_format_writer() {
    use core::fmt::Write;
    struct Reject;
    impl Write for Reject {
        fn write_str(&mut self, _: &str) -> core::fmt::Result {
            Err(core::fmt::Error)
        }
    }
    let overflow = fft_scratch_len(usize::MAX).unwrap_err();
    assert!(matches!(overflow, Error::Overflow { .. }));
    let invalid = unit(1, 0).unwrap_err();
    assert!(matches!(invalid, Error::InvalidInput { .. }));
    let length = fft(&[ZERO], Direction::Forward, &mut [], &mut []).unwrap_err();
    assert!(matches!(length, Error::Length { .. }));
    for e in [overflow, invalid, length, Error::Write] {
        assert!(write!(Reject, "{e}").is_err());
        assert!(write!(Reject, "{e:?}").is_err());
    }
}

#[test]
fn czt_variances_match_direct_dyadic_frequency_sums() {
    for n in 1..=20 {
        let x = samples(n);
        let sd: Vec<_> = (0..n)
            .map(|j| [as_f64(j + 1) / 32.0, as_f64(n - j) / 64.0])
            .collect();
        let mut out = vec![ZERO; 9];
        let mut variance = vec![zero_variance(); 9];
        czt_u(
            &x,
            0.125,
            -0.0625,
            &sd,
            &mut out,
            &mut variance,
            &mut vec![ZERO; czt_scratch_len(n, 9).unwrap()],
        )
        .unwrap();
        for (k, v) in variance.iter().enumerate() {
            // start+k*step = (2-k)/16; the forward sign is negative.
            let mut expected = zero_variance();
            for (j, s) in sd.iter().enumerate() {
                let index = (j * ((k + 14) % 16)) % 16;
                let u = unit(u64::try_from(index).unwrap(), 16).unwrap();
                let c = u.re.hi();
                let t = u.im.hi();
                expected.re += c * c * s[0] * s[0] + t * t * s[1] * s[1];
                expected.im += t * t * s[0] * s[0] + c * c * s[1] * s[1];
                expected.cov += c * t * (s[0] * s[0] - s[1] * s[1]);
            }
            close_variance(*v, expected);
        }
    }
}

#[test]
fn convolution_and_deconvolution_variances_match_direct_sums() {
    for n in 1..=20 {
        let a: Vec<_> = samples(n).iter().map(|z| z.re).collect();
        let b = [
            DoubleDouble::from(0.5),
            DoubleDouble::from(-0.25),
            DoubleDouble::ONE,
        ];
        let sa: Vec<_> = (0..n).map(|j| as_f64(j + 1) / 32.0).collect();
        let sb = [0.125, 0.25, 0.0625];
        let mut out = vec![DoubleDouble::ZERO; n + 2];
        let mut variance = vec![0.0; n + 2];
        convolve_u(
            &a,
            &b,
            &sa,
            &sb,
            &mut out,
            &mut variance,
            &mut vec![ZERO; convolve_scratch_len(n, 3).unwrap()],
        )
        .unwrap();
        let mut expected = vec![0.0; n + 2];
        for (j, a) in a.iter().enumerate() {
            for (k, b) in b.iter().enumerate() {
                expected[j + k] += sa[j] * sa[j] * b.hi() * b.hi()
                    + a.hi() * a.hi() * sb[k] * sb[k]
                    + sa[j] * sa[j] * sb[k] * sb[k];
            }
        }
        for (a, b) in variance.iter().zip(expected) {
            assert!((a - b).abs() <= b.abs().max(1.0) * f64::EPSILON * 8.0);
        }
        // h=2 delta gives an exact circular inverse kernel delta/2.
        let mut h = vec![DoubleDouble::ZERO; n];
        h[0] = DoubleDouble::from(2.0);
        out.resize(n, DoubleDouble::ZERO);
        variance.resize(n, 0.0);
        deconvolve_u(
            &a,
            &h,
            &sa,
            &mut out,
            &mut variance,
            &mut vec![ZERO; deconvolve_scratch_len(n).unwrap()],
        )
        .unwrap();
        for (v, s) in variance.iter().zip(sa) {
            assert!((v - s * s / 4.0).abs() <= f64::EPSILON * 8.0);
        }
    }
    // A nontrivial circular kernel: inverse of [2,1] is [2/3,-1/3].
    let mut out = [DoubleDouble::ZERO; 2];
    let mut variance = [0.0; 2];
    let y = [DoubleDouble::ONE; 2];
    let h = [DoubleDouble::from(2.0), DoubleDouble::ONE];
    let factor = deconvolve_u(
        &y,
        &h,
        &[0.25, 0.5],
        &mut out,
        &mut variance,
        &mut vec![ZERO; deconvolve_scratch_len(2).unwrap()],
    )
    .unwrap();
    assert_eq!(factor.to_bits(), 3.0_f64.to_bits());
    for (v, e) in variance.iter().zip([
        (4.0 / 16.0 + 1.0 / 4.0) / 9.0,
        (1.0 / 16.0 + 4.0 / 4.0) / 9.0,
    ]) {
        assert!((v - e).abs() <= f64::EPSILON);
    }
}

#[test]
fn listed_edge_inputs_do_not_panic_in_debug() {
    // Each called test asserts outcomes; a panic also fails this debug probe.
    unit_edges_and_errors();
    sqrt_and_operator_edges();
    empty_and_wrong_length_inputs_leave_out_unchanged();
    non_finite_inputs_are_rejected();
    scratch_lengths_report_overflow_and_zero();
    real_transform_edges();
    deconvolve_errors();
    every_u_function_rejects_bad_std_dev();
    czt_zero_count_and_zero_step();
    error_variants_and_failing_format_writer();
}

#[test]
fn non_dyadic_czt_step_cannot_represent_exact_fft_grid() {
    let x = samples(3);
    let expected = transform(&x, Direction::Forward);
    let mut out = [ZERO; 3];
    czt(
        &x,
        0.0,
        1.0 / 3.0,
        &mut out,
        &mut vec![ZERO; czt_scratch_len(3, 3).unwrap()],
    )
    .unwrap();
    let error = small(out[1].re - expected[1].re) + small(out[1].im - expected[1].im);
    assert!(error > 3.0 * eps(94));
    assert!(error < 1e-14);
}

#[test]
fn deconvolution_ratio_f64_limits_requested_tolerance() {
    let y = [DoubleDouble::ONE; 2];
    let h = [DoubleDouble::ONE, DoubleDouble::from(0.25)];
    let mut out = [DoubleDouble::ZERO; 2];
    let ratio = deconvolve(
        &y,
        &h,
        &mut out,
        &mut vec![ZERO; deconvolve_scratch_len(2).unwrap()],
    )
    .unwrap();
    // The two spectral magnitudes are exactly 5/4 and 3/4.
    let residual =
        small(DoubleDouble::from(ratio) * DoubleDouble::from(3.0) - DoubleDouble::from(5.0));
    assert!(residual > 5.0 * eps(90));
    assert!(residual <= 5.0 * f64::EPSILON);
}

#[test]
fn round_trip_error_growth_measurement() {
    for n in [1, 8, 64, 128, 512, 1009, 4096] {
        let x = samples(n);
        let out = transform(&transform(&x, Direction::Forward), Direction::Inverse);
        let error = x
            .iter()
            .zip(out)
            .map(|(a, b)| small(a.re - b.re).max(small(a.im - b.im)))
            .fold(0.0, f64::max);
        assert!(error.is_finite());
        println!("round trip n={n}: maximum absolute component error={error:e}");
    }
}

#[cfg(test)]
fn signal_size(x: &[ComplexDouble]) -> f64 {
    x.iter().map(|z| z.re.hi().hypot(z.im.hi())).sum()
}

#[test]
fn document_audit_records_each_command_and_output() {
    let Some(report) = document_audit_report() else {
        return;
    };
    for group in [6, 7] {
        for number in 1..=9 {
            let heading = format!("### D{group}.{number}\n");
            let section = report
                .split_once(&heading)
                .unwrap_or_else(|| panic!("missing audit section {heading}"))
                .1
                .split("\n### ")
                .next()
                .unwrap();
            assert!(section.contains("Command: `"), "{heading}: no command");
            assert!(section.contains("Output: "), "{heading}: no output");
        }
    }
}

#[test]
fn document_audit_outcomes_have_findings_or_skip_reasons() {
    let Some(report) = document_audit_report() else {
        return;
    };
    for group in [6, 7] {
        for number in 1..=9 {
            let prefix = format!("| D{group}.{number} | ");
            let row = report
                .lines()
                .find_map(|line| line.strip_prefix(&prefix))
                .unwrap();
            let (result, evidence) = row.split_once(" | ").unwrap();
            assert_ne!(evidence.trim_matches([' ', '|']), "");
            match result {
                "yes" => assert!(evidence.contains(&format!("D{group}.{number}"))),
                "no" => assert!(evidence.contains("Finding F")),
                "SKIPPED" => assert!(evidence.contains("Reason:")),
                _ => panic!("invalid audit result: {result}"),
            }
        }
    }
}

// The published crate omits repository audit documents.
#[cfg(test)]
fn document_audit_report() -> Option<String> {
    // Cargo runs tests at the package root. A cached binary can retain an old
    // compile-time manifest path after a temporary extraction is removed.
    let root = std::env::current_dir().unwrap();
    if root.join("Cargo.toml.orig").is_file() {
        return None;
    }
    Some(std::fs::read_to_string(root.join("docs/sverif/report.md")).unwrap())
}

/// C probe for D5.3 to D5.5: error codes, null pointers and the detail struct.
#[cfg(test)]
const C_PROBE: &str = r#"
#include <stdio.h>
#include <string.h>
#include "ricemath_xprec_fft.h"
typedef rm_xprecfft_double D; typedef rm_xprecfft_complex C;
static int bad = 0;
static void want(const char *what, int32_t got, int32_t expect) {
    if (got != expect) { printf("FAIL %s: got %d expect %d\n", what, got, expect); bad = 1; }
}
#define NULLCASE(name, call) do { rm_xprecfft_detail d; memset(&d, 0, sizeof d); \
    want(name, call, RM_XPRECFFT_NULL_POINTER); } while (0)
int main(void) {
    rm_xprecfft_detail d; D z = {0.0, 0.0}; D one = {1.0, 0.0}; C cz = {{0,0},{0,0}};
    rm_xprecfft_variance vz = {0,0,0};
    D dout; C cout_; size_t sz; double f; int32_t i;
    /* D5.3: codes 1, 2 and 3 from real calls */
    C xs[4]; C os[4]; C sc[64];
    memset(xs, 0, sizeof xs);
    want("convolve_scratch_len 0", rm_xprecfft_convolve_scratch_len(0, 4, &sz, &d), RM_XPRECFFT_INVALID_INPUT);
    want("fft scratch too short", rm_xprecfft_fft(xs, 4, 0, os, 4, sc, 1, &d), RM_XPRECFFT_LENGTH);
    want("fft_scratch_len huge", rm_xprecfft_fft_scratch_len((size_t)-1, &sz, &d), RM_XPRECFFT_OVERFLOW);
    want("ok", rm_xprecfft_from(1.0, &dout, &d), RM_XPRECFFT_SUCCESS);
    /* D5.5: the detail names the argument and gives a reason */
    rm_xprecfft_convolve_scratch_len(0, 4, &sz, &d);
    if (d.kind != RM_XPRECFFT_INVALID_INPUT || d.name[0] == 0 || d.reason[0] == 0) { puts("FAIL detail"); bad = 1; }
    /* D5.4: a null pointer gives code 4 for each of the 28 functions */
    NULLCASE("new", rm_xprecfft_new(1.0, 0.0, NULL, &d));
    NULLCASE("from", rm_xprecfft_from(1.0, NULL, &d));
    NULLCASE("hi", rm_xprecfft_hi(one, NULL, &d));
    NULLCASE("lo", rm_xprecfft_lo(one, NULL, &d));
    NULLCASE("is_finite", rm_xprecfft_is_finite(one, NULL, &d));
    NULLCASE("add", rm_xprecfft_add(one, one, NULL, &d));
    NULLCASE("sub", rm_xprecfft_sub(one, one, NULL, &d));
    NULLCASE("mul", rm_xprecfft_mul(one, one, NULL, &d));
    NULLCASE("div", rm_xprecfft_div(one, one, NULL, &d));
    NULLCASE("neg", rm_xprecfft_neg(one, NULL, &d));
    NULLCASE("sqrt", rm_xprecfft_sqrt(one, NULL, &d));
    NULLCASE("unit", rm_xprecfft_unit(0, 4, NULL, &d));
    NULLCASE("fft_scratch_len", rm_xprecfft_fft_scratch_len(4, NULL, &d));
    NULLCASE("convolve_scratch_len", rm_xprecfft_convolve_scratch_len(4, 4, NULL, &d));
    NULLCASE("czt_scratch_len", rm_xprecfft_czt_scratch_len(4, 4, NULL, &d));
    NULLCASE("deconvolve_scratch_len", rm_xprecfft_deconvolve_scratch_len(4, NULL, &d));
    NULLCASE("fft", rm_xprecfft_fft(NULL, 4, 0, NULL, 4, NULL, 0, &d));
    NULLCASE("rfft", rm_xprecfft_rfft(NULL, 4, NULL, 3, NULL, 0, &d));
    NULLCASE("irfft", rm_xprecfft_irfft(NULL, 3, NULL, 4, NULL, 0, &d));
    NULLCASE("fft_u", rm_xprecfft_fft_u(NULL, 4, 0, NULL, 4, NULL, 4, NULL, 4, NULL, 0, &d));
    NULLCASE("rfft_u", rm_xprecfft_rfft_u(NULL, 4, NULL, 4, NULL, 3, NULL, 3, NULL, 0, &d));
    NULLCASE("convolve", rm_xprecfft_convolve(NULL, 2, NULL, 2, NULL, 3, NULL, 0, &d));
    NULLCASE("convolve_u", rm_xprecfft_convolve_u(NULL, 2, NULL, 2, NULL, 2, NULL, 2, NULL, 3, NULL, 3, NULL, 0, &d));
    NULLCASE("czt", rm_xprecfft_czt(NULL, 4, 0.0, 0.25, NULL, 4, NULL, 0, &d));
    NULLCASE("czt_u", rm_xprecfft_czt_u(NULL, 4, 0.0, 0.25, NULL, 4, NULL, 4, NULL, 4, NULL, 0, &d));
    NULLCASE("deconvolve", rm_xprecfft_deconvolve(NULL, 4, NULL, 2, NULL, 3, NULL, 0, &f, &d));
    NULLCASE("deconvolve_u", rm_xprecfft_deconvolve_u(NULL, 4, NULL, 2, NULL, 4, NULL, 3, NULL, 3, NULL, 0, &f, &d));
    NULLCASE("amplitude_phase_uncertainty", rm_xprecfft_amplitude_phase_uncertainty(cz, vz, NULL, &d));
    (void)z; (void)i;
    if (!bad) puts("PROBE OK");
    return bad;
}
"#;

#[test]
fn c_probe_codes_null_pointers_and_detail() {
    use std::process::Command;
    let root_dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets the manifest folder");
    let root = root_dir.as_str();
    if !std::path::Path::new(&format!("{root}/capi/Cargo.toml")).exists() {
        // The packaged crate does not hold the bindings, so there is nothing to probe.
        return;
    }
    let target = format!("{root}/target/sverif-c-probe");
    let build = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-xprec-fft-capi",
        ])
        .args(["--target-dir", &target])
        .current_dir(root)
        .status()
        .expect("cargo runs");
    assert!(build.success(), "capi build");
    let src = format!("{target}/probe.c");
    std::fs::write(&src, C_PROBE).expect("write probe source");
    let exe = format!("{target}/probe");
    let cc = Command::new("cc")
        .args(["-std=c99", "-I", &format!("{root}/capi/include"), &src])
        .arg(format!("{target}/release/libricemath_xprec_fft_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o", &exe])
        .status()
        .expect("cc runs");
    assert!(cc.success(), "probe compiles");
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    let started = std::time::Instant::now();
    let run = Command::new(&exe).output().expect("probe runs");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "probe failed: {text}");
    assert!(text.contains("PROBE OK"), "{text}");
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    assert!(started.elapsed().as_secs() < 5, "probe is slow");
}

/// Node probe for D5.8: the error class and kinds of the wasm package.
#[cfg(test)]
const NODE_PROBE: &str = r"
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const [wasmPath, indexPath] = process.argv.slice(2);
const { init, XprecFftError } = await import(indexPath);
const api = await init(readFileSync(wasmPath));
const kind = (f) => {
  try { f(); } catch (e) { assert.ok(e instanceof XprecFftError, String(e)); assert.ok(e instanceof Error); return e.kind; }
  return 'none';
};
const found = {
  invalid_input: kind(() => api.convolveScratchLen(0, 4)),
  overflow: kind(() => api.fftScratchLen(2 ** 31)),
  empty_fft: kind(() => api.fft([], -1)),
  nan_fft: kind(() => api.fft([NaN, 0], -1)),
};
console.log(JSON.stringify(found));
";

#[test]
fn node_probe_wasm_error_kinds() {
    use std::process::Command;
    let root_dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets the manifest folder");
    let root = root_dir.as_str();
    if !std::path::Path::new(&format!("{root}/wasm/js/index.js")).exists() {
        // The packaged crate does not hold the bindings, so there is nothing to probe.
        return;
    }
    let target = format!("{root}/target/sverif-wasm-probe");
    let build = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .args([
            "build",
            "--offline",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .args(["-p", "ricemath-xprec-fft-wasm", "--target-dir", &target])
        .current_dir(root)
        .status()
        .expect("cargo runs");
    assert!(build.success(), "wasm build");
    let script = format!("{target}/probe.mjs");
    std::fs::write(&script, NODE_PROBE).expect("write probe");
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    let started = std::time::Instant::now();
    let run = Command::new("node")
        .arg(&script)
        .arg(format!(
            "{target}/wasm32-unknown-unknown/release/ricemath_xprec_fft_wasm.wasm"
        ))
        .arg(format!("file://{root}/wasm/js/index.js"))
        .output()
        .expect("node runs");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "{text} {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(
        text.contains("\"invalid_input\":\"invalid_input\""),
        "{text}"
    );
    assert!(text.contains("\"overflow\":\"overflow\""), "{text}");
    assert!(text.contains("\"empty_fft\":\"invalid_input\""), "{text}");
    assert!(text.contains("\"nan_fft\":\"invalid_input\""), "{text}");
    // Time limit: checked only on fast hosts; emulated hosts are slow.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    assert!(started.elapsed().as_secs() < 5, "probe is slow");
}

#[test]
fn fresh_scalar_point_counts_meet_the_statements() {
    for function in ["add", "sub", "mul", "div", "unit"] {
        assert!(points(function).len() >= 200, "{function}");
    }
    assert!(points("sqrt").len() >= 100);
}

#[test]
fn subtraction_matches_addition_of_negative_for_1000_pairs() {
    for p in points("sub") {
        let v = common::list::<f64>(p.args[0]);
        let a = DoubleDouble::new(v[0], v[1]);
        let b = DoubleDouble::new(v[2], v[3]);
        for shift in [0.0, 0.125, -0.25, 0.5, -1.0] {
            let b = b + DoubleDouble::from(shift);
            let left = a - b;
            let right = a + (-b);
            assert_eq!(left.hi().to_bits(), right.hi().to_bits());
            assert_eq!(left.lo().to_bits(), right.lo().to_bits());
        }
    }
}

/// Lengths of D2.8 (1 to 64, 97, 128, 210, 1000) and of D2.20 (7, 11, 13, 97, 1009).
#[cfg(test)]
fn needed_fft_lengths() -> Vec<usize> {
    let mut v: Vec<usize> = (1..=64).collect();
    v.extend([97, 128, 210, 1000, 1009]);
    v
}

/// Count the `dft` points of each length in a table text; name the first length that lacks one.
#[cfg(test)]
fn missing_fft_length(text: &str) -> Option<usize> {
    let mut seen = std::collections::BTreeMap::<usize, [bool; 2]>::new();
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[0] != "dft" {
            continue;
        }
        let a: Vec<&str> = c[1].split(';').collect();
        let n = common::list::<f64>(a[1]).len() / 4;
        seen.entry(n).or_default()[usize::from(a[0] == "1")] = true;
    }
    needed_fft_lengths()
        .into_iter()
        .find(|n| seen.get(n) != Some(&[true, true]))
}

#[test]
fn fresh_points_of_fft_lengths_of_d2_8_and_d2_20() {
    let text = include_str!("sverif/generated/fresh_fft_lengths.tsv");
    if let Some(n) = missing_fft_length(text) {
        panic!("no fresh fft point of length {n}");
    }
    for line in text.lines().skip(2) {
        let c: Vec<&str> = line.split('\t').collect();
        let a: Vec<&str> = c[1].split(';').collect();
        let dir = if a[0] == "-1" {
            Direction::Forward
        } else {
            Direction::Inverse
        };
        let x = cx(&common::list::<f64>(a[1]));
        let e = cx(&common::list::<f64>(c[3]));
        let scale: f64 = c[4].parse().unwrap();
        let n = x.len();
        let mut out = vec![ZERO; n];
        let mut scratch = vec![ZERO; fft_scratch_len(n).unwrap()];
        fft(&x, dir, &mut out, &mut scratch).unwrap();
        let f = DoubleDouble::from(as_f64(n));
        let lim = scale * eps(100);
        for (k, (y, w)) in out.iter().zip(&e).enumerate() {
            let (re, im) = if dir == Direction::Inverse {
                (y.re * f, y.im * f)
            } else {
                (y.re, y.im)
            };
            assert!(gap(re, w.re.hi(), w.re.lo()) <= lim, "fft n {n} k {k} re");
            assert!(gap(im, w.im.hi(), w.im.lo()) <= lim, "fft n {n} k {k} im");
        }
    }
}

#[test]
fn fft_length_count_check_names_a_removed_length() {
    let text = include_str!("sverif/generated/fresh_fft_lengths.tsv");
    let kept: Vec<&str> = text
        .lines()
        .enumerate()
        .filter(|(i, line)| {
            if *i < 2 || !line.starts_with("dft\t") {
                return true;
            }
            let a: Vec<&str> = line.split('\t').nth(1).unwrap().split(';').collect();
            common::list::<f64>(a[1]).len() / 4 != 97
        })
        .map(|(_, line)| line)
        .collect();
    assert_eq!(missing_fft_length(&kept.join("\n")), Some(97));
}
