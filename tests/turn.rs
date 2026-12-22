//! The functions of `turn` against the fixtures, and properties.

#[cfg(test)]
mod common;

use ricemath_xprec_fft::{DoubleDouble, Error, unit};

#[cfg(test)]
fn close(got: DoubleDouble, hi: f64, lo: f64, scale: f64) -> bool {
    let error = (got.hi() - hi) + (got.lo() - lo);
    error.abs() <= scale * 2.0_f64.powi(-100)
}

#[test]
fn sqrt_replays_the_fixtures() {
    for r in common::rows("sqrt") {
        let v: Vec<f64> = common::list(r.args[0]);
        let e: Vec<f64> = common::list(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let got = DoubleDouble::new(v[0], v[1]).sqrt().unwrap();
        assert!(close(got, e[0], e[1], scale * e[0].abs()), "{v:?} {got:?}");
    }
}

#[test]
fn unit_replays_the_fixtures() {
    let rows = common::rows("unit");
    assert!(rows.len() > 20);
    for r in rows {
        let k: u64 = r.args[0].parse().unwrap();
        let n: u64 = r.args[1].parse().unwrap();
        let e: Vec<f64> = common::list(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let w = unit(k, n).unwrap();
        assert!(close(w.re, e[0], e[1], scale), "re {k} {n} {w:?}");
        assert!(close(w.im, e[2], e[3], scale), "im {k} {n} {w:?}");
    }
}

#[test]
fn unit_circle_property_for_random_sizes() {
    let mut state = 0x1234_5678_9abc_def0_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        state >> 11
    };
    for i in 0..2000_u64 {
        let n = if i % 2 == 0 {
            next() % 5000 + 1
        } else {
            next() + 1
        };
        let k = next();
        let w = unit(k, n).unwrap();
        let sum = w.re * w.re + w.im * w.im - DoubleDouble::ONE;
        assert!(sum.hi().abs() <= 2.0_f64.powi(-100), "{k} {n}");
    }
}

#[test]
fn unit_symmetries_are_exact_at_quarter_turns() {
    let table = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    for (q, expected) in (0_u64..).zip(table) {
        let w = unit(q * 5, 20).unwrap();
        assert_eq!((w.re.hi(), w.im.hi()), expected);
    }
    assert_eq!(unit(u64::MAX, u64::MAX).unwrap().re.hi(), 1.0);
}

#[test]
fn bad_input_gives_an_error_that_names_the_argument() {
    let Err(Error::InvalidInput { name, .. }) = unit(3, 0) else {
        panic!("no error")
    };
    assert_eq!(name, "n");
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let Err(Error::InvalidInput { name, .. }) = DoubleDouble::from(bad).sqrt() else {
            panic!("no error")
        };
        assert_eq!(name, "self");
    }
    assert_eq!(DoubleDouble::ZERO.sqrt().unwrap(), DoubleDouble::ZERO);
}
