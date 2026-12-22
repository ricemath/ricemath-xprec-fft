//! The functions of `fourier` against the fixtures, and properties.

#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::bridge::{fft, fft_u, irfft, rfft, rfft_u};
use ricemath_xprec_fft::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error, fft_scratch_len, unit,
};

#[cfg(test)]
const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

#[cfg(test)]
const NO_VAR: ComplexVariance = ComplexVariance {
    re: 0.0,
    im: 0.0,
    cov: 0.0,
};

#[cfg(test)]
fn complex_list(v: &[f64]) -> Vec<ComplexDouble> {
    v.chunks(4)
        .map(|c| ComplexDouble {
            re: DoubleDouble::new(c[0], c[1]),
            im: DoubleDouble::new(c[2], c[3]),
        })
        .collect()
}

#[cfg(test)]
fn as_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

#[cfg(test)]
fn gap(a: DoubleDouble, hi: f64, lo: f64) -> f64 {
    ((a.hi() - hi) + (a.lo() - lo)).abs()
}

#[cfg(test)]
fn random(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    f64::from(u32::try_from(*state >> 32).unwrap()) / 4_294_967_296.0 - 0.5
}

#[cfg(test)]
fn samples(n: usize, seed: u64) -> Vec<ComplexDouble> {
    let mut s = seed;
    (0..n)
        .map(|_| ComplexDouble {
            re: DoubleDouble::new(random(&mut s), random(&mut s) * 1e-17),
            im: DoubleDouble::new(random(&mut s), random(&mut s) * 1e-17),
        })
        .collect()
}

#[cfg(test)]
fn scratch_for(n: usize) -> Vec<ComplexDouble> {
    vec![ZERO; fft_scratch_len(n).unwrap()]
}

#[test]
fn dft_and_rfft_replay_the_fixtures() {
    let rows = common::rows("dft");
    assert!(rows.len() >= 20);
    for r in rows {
        let dir = if r.args[0] == "-1" {
            Direction::Forward
        } else {
            Direction::Inverse
        };
        let x = complex_list(&common::list::<f64>(r.args[1]));
        let e = common::list::<f64>(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let n = x.len();
        let mut out = vec![ZERO; n];
        fft(&x, dir, &mut out, &mut scratch_for(n)).unwrap();
        // The fixture has no factor: undo the 1 / n of the inverse.
        let f = DoubleDouble::from(as_f64(n));
        for (k, y) in out.iter().enumerate() {
            let (re, im) = if dir == Direction::Inverse {
                (y.re * f, y.im * f)
            } else {
                (y.re, y.im)
            };
            let lim = scale * 2.0_f64.powi(-100);
            assert!(gap(re, e[4 * k], e[4 * k + 1]) <= lim, "n {n} k {k}");
            assert!(gap(im, e[4 * k + 2], e[4 * k + 3]) <= lim, "n {n} k {k}");
        }
    }
    for r in common::rows("rfft") {
        let v = common::list::<f64>(r.args[0]);
        let x: Vec<DoubleDouble> = v.chunks(2).map(|c| DoubleDouble::new(c[0], c[1])).collect();
        let e = complex_list(&common::list::<f64>(r.value));
        let scale: f64 = r.scale.parse().unwrap();
        let mut out = vec![ZERO; x.len() / 2 + 1];
        rfft(&x, &mut out, &mut scratch_for(x.len())).unwrap();
        assert_eq!(out.len(), e.len());
        for (y, w) in out.iter().zip(&e) {
            let lim = scale * 2.0_f64.powi(-100);
            assert!(gap(y.re, w.re.hi(), w.re.lo()) <= lim, "n {}", x.len());
            assert!(gap(y.im, w.im.hi(), w.im.lo()) <= lim, "n {}", x.len());
        }
    }
}

#[test]
fn forward_then_inverse_returns_the_input_for_lengths_1_to_200() {
    for n in 1..=200 {
        let x = samples(n, n as u64);
        let mut y = vec![ZERO; n];
        let mut z = vec![ZERO; n];
        let mut sc = scratch_for(n);
        fft(&x, Direction::Forward, &mut y, &mut sc).unwrap();
        fft(&y, Direction::Inverse, &mut z, &mut sc).unwrap();
        let mut diff = 0.0_f64;
        let mut size = 0.0_f64;
        for (a, b) in x.iter().zip(&z) {
            diff = diff
                .max((a.re - b.re).hi().abs())
                .max((a.im - b.im).hi().abs());
            size = size.max(a.re.hi().abs()).max(a.im.hi().abs());
        }
        assert!(diff <= 1e-29 * size, "n {n}: {diff:e} {size:e}");
    }
}

#[test]
fn real_transform_round_trips_and_matches_the_complex_one() {
    for n in [1, 2, 3, 7, 8, 9, 30, 31, 64, 97] {
        let x: Vec<DoubleDouble> = samples(n, 7 + n as u64).iter().map(|c| c.re).collect();
        let xc: Vec<ComplexDouble> = x
            .iter()
            .map(|&re| ComplexDouble {
                re,
                im: DoubleDouble::ZERO,
            })
            .collect();
        let mut full = vec![ZERO; n];
        let mut half = vec![ZERO; n / 2 + 1];
        let mut sc = scratch_for(n);
        fft(&xc, Direction::Forward, &mut full, &mut sc).unwrap();
        rfft(&x, &mut half, &mut sc).unwrap();
        assert_eq!(&full[..=n / 2], &half[..]);
        let mut back = vec![DoubleDouble::ZERO; n];
        irfft(&half, &mut back, &mut sc).unwrap();
        for (a, b) in x.iter().zip(&back) {
            assert!((*a - *b).hi().abs() <= 1e-29, "n {n}");
        }
    }
}

#[test]
fn bad_input_gives_an_error_that_names_the_argument() {
    let x = samples(6, 1);
    let mut out = vec![ZERO; 6];
    let mut sc = scratch_for(6);
    let name = |e: Result<(), Error>| match e {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(fft(&[], Direction::Forward, &mut [], &mut sc)), "x");
    let e = fft(&x, Direction::Forward, &mut out[..5], &mut sc);
    assert_eq!(name(e), "out");
    let short = fft_scratch_len(6).unwrap() - 1;
    let e = fft(&x, Direction::Forward, &mut out, &mut sc[..short]);
    assert_eq!(name(e), "scratch");
    let mut bad = x.clone();
    bad[2].im = DoubleDouble::from(f64::NAN);
    assert_eq!(name(fft(&bad, Direction::Inverse, &mut out, &mut sc)), "x");
    assert_eq!(name(rfft(&[], &mut [], &mut sc)), "x");
    assert_eq!(name(irfft(&[], &mut [], &mut sc)), "out");
    let e = irfft(&x[..2], &mut [DoubleDouble::ZERO; 6], &mut sc);
    assert_eq!(name(e), "x");
    assert!(fft_scratch_len(usize::MAX).is_err());
}

#[cfg(test)]
fn direct(x: &[(f64, f64)], k: usize, n: usize, inverse: bool) -> ComplexVariance {
    let mut v = NO_VAR;
    for (j, (sr, si)) in x.iter().enumerate() {
        let w = unit((j * k % n) as u64, n as u64).unwrap();
        let (c, s) = (w.re.hi(), if inverse { w.im.hi() } else { -w.im.hi() });
        v.re += c * c * sr * sr + s * s * si * si;
        v.im += s * s * sr * sr + c * c * si * si;
        v.cov += c * s * (sr * sr - si * si);
    }
    v
}

#[test]
fn variances_agree_with_the_direct_sum_and_values_keep_their_bits() {
    for n in [1, 2, 3, 5, 7, 8, 12, 13, 30, 49] {
        let x = samples(n, 99 + n as u64);
        let mut s = n as u64;
        let std: Vec<[f64; 2]> = (0..n)
            .map(|_| [random(&mut s).abs() * 2.0, random(&mut s).abs()])
            .collect();
        let pairs: Vec<(f64, f64)> = std.iter().map(|p| (p[0], p[1])).collect();
        for dir in [Direction::Forward, Direction::Inverse] {
            let (mut plain, mut with) = (vec![ZERO; n], vec![ZERO; n]);
            let mut var = vec![NO_VAR; n];
            let mut sc = scratch_for(n);
            fft(&x, dir, &mut plain, &mut sc).unwrap();
            fft_u(&x, dir, &std, &mut with, &mut var, &mut sc).unwrap();
            assert_eq!(plain, with);
            let inverse = dir == Direction::Inverse;
            let norm = if inverse { 1.0 / as_f64(n * n) } else { 1.0 };
            for (k, v) in var.iter().enumerate() {
                let d = direct(&pairs, k, n, inverse);
                let tol = 1e-12 * (d.re + d.im) * norm;
                assert!((v.re - d.re * norm).abs() <= tol, "n {n} k {k}");
                assert!((v.im - d.im * norm).abs() <= tol, "n {n} k {k}");
                assert!((v.cov - d.cov * norm).abs() <= tol, "n {n} k {k}");
            }
        }
        // One value for all samples, and a real transform.
        let xr: Vec<DoubleDouble> = x.iter().map(|c| c.re).collect();
        let (mut p, mut w) = (vec![ZERO; n / 2 + 1], vec![ZERO; n / 2 + 1]);
        let mut var = vec![NO_VAR; n / 2 + 1];
        let mut sc = scratch_for(n);
        rfft(&xr, &mut p, &mut sc).unwrap();
        rfft_u(&xr, &[[0.25, 0.0]], &mut w, &mut var, &mut sc).unwrap();
        assert_eq!(p, w);
        let all = vec![(0.25, 0.0); n];
        for (k, v) in var.iter().enumerate() {
            let d = direct(&all, k, n, false);
            let tol = 1e-12 * (d.re + d.im).max(1e-3);
            assert!((v.re - d.re).abs() <= tol, "n {n} k {k}");
            assert!((v.im - d.im).abs() <= tol, "n {n} k {k}");
            assert!((v.cov - d.cov).abs() <= tol, "n {n} k {k}");
        }
        // Zeros give zero.
        let mut out = vec![ZERO; n];
        let mut vz = vec![
            ComplexVariance {
                re: 1.0,
                im: 1.0,
                cov: 1.0
            };
            n
        ];
        let z = [[0.0, 0.0]];
        fft_u(&x, Direction::Forward, &z, &mut out, &mut vz, &mut sc).unwrap();
        assert!(vz.iter().all(|v| *v == NO_VAR));
    }
}

#[test]
fn bad_std_dev_gives_an_error_that_names_std_dev() {
    let x = samples(4, 3);
    let (mut out, mut sc) = (vec![ZERO; 4], scratch_for(4));
    let mut var = vec![NO_VAR; 4];
    let cases: [Vec<[f64; 2]>; 6] = [
        vec![[-1.0, 0.0]],
        vec![[0.0, f64::NAN]],
        vec![[f64::INFINITY, 0.0]],
        vec![],
        vec![[1.0, 1.0]; 3],
        vec![[1.0, 1.0]; 5],
    ];
    for c in &cases {
        let e = fft_u(&x, Direction::Forward, c, &mut out, &mut var, &mut sc);
        let named = match e {
            Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
            other => panic!("{other:?}"),
        };
        assert_eq!(named, "std_dev", "{c:?}");
    }
    let xr: Vec<DoubleDouble> = x.iter().map(|c| c.re).collect();
    let e = rfft_u(&xr, &[[-1.0, 0.0]], &mut out[..3], &mut var[..3], &mut sc);
    assert!(matches!(
        e,
        Err(Error::InvalidInput {
            name: "std_dev",
            ..
        })
    ));
}
