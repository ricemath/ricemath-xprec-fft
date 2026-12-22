//! The functions of `products` against the fixtures, the direct sums, and properties.

#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::bridge::{convolve, convolve_u, czt, czt_u};
use ricemath_xprec_fft::{
    ComplexDouble, ComplexVariance, DoubleDouble, Error, convolve_scratch_len, czt_scratch_len,
    unit,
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
fn reals(n: usize, seed: u64) -> Vec<DoubleDouble> {
    let mut s = seed;
    (0..n)
        .map(|_| DoubleDouble::new(random(&mut s), random(&mut s) * 1e-17))
        .collect()
}

#[cfg(test)]
fn positive(n: usize, seed: u64) -> Vec<f64> {
    let mut s = seed;
    (0..n).map(|_| random(&mut s).abs() + 0.01).collect()
}

#[cfg(test)]
fn complexes(n: usize, seed: u64) -> Vec<ComplexDouble> {
    let r = reals(2 * n, seed);
    r.chunks(2)
        .map(|c| ComplexDouble { re: c[0], im: c[1] })
        .collect()
}

#[cfg(test)]
fn direct(a: &[DoubleDouble], b: &[DoubleDouble]) -> Vec<DoubleDouble> {
    let mut out = vec![DoubleDouble::ZERO; a.len() + b.len() - 1];
    for (i, &u) in a.iter().enumerate() {
        for (j, &v) in b.iter().enumerate() {
            out[i + j] = out[i + j] + u * v;
        }
    }
    out
}

/// `e^(2 pi i p / q)` for the exact fraction `p / q`.
#[cfg(test)]
fn root(p: u64, q: u64) -> ComplexDouble {
    unit(p % q, q).unwrap()
}

/// The sum with the kernel `e^(-2 pi i j k / 64)`, for `start = 0` and `step = 1 / 64`.
#[cfg(test)]
fn direct_czt(x: &[ComplexDouble], k: u64) -> ComplexDouble {
    let mut acc = ZERO;
    for (j, v) in (0_u64..).zip(x) {
        let w = root(64 * 64 - (j * k) % 64, 64);
        acc = ComplexDouble {
            re: acc.re + v.re * w.re - v.im * w.im,
            im: acc.im + v.re * w.im + v.im * w.re,
        };
    }
    acc
}

#[cfg(test)]
fn conv_scratch(n: usize, m: usize) -> Vec<ComplexDouble> {
    vec![ZERO; convolve_scratch_len(n, m).unwrap()]
}

#[test]
fn convolve_and_czt_replay_the_fixtures() {
    for r in common::rows("convolve") {
        let a: Vec<DoubleDouble> = common::list::<f64>(r.args[0])
            .chunks(2)
            .map(|c| DoubleDouble::new(c[0], c[1]))
            .collect();
        let b: Vec<DoubleDouble> = common::list::<f64>(r.args[1])
            .chunks(2)
            .map(|c| DoubleDouble::new(c[0], c[1]))
            .collect();
        let e = common::list::<f64>(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let mut out = vec![DoubleDouble::ZERO; a.len() + b.len() - 1];
        convolve(&a, &b, &mut out, &mut conv_scratch(a.len(), b.len())).unwrap();
        assert_eq!(e.len(), 2 * out.len());
        for (k, y) in out.iter().enumerate() {
            let lim = scale * 2.0_f64.powi(-100);
            assert!(
                gap(*y, e[2 * k], e[2 * k + 1]) <= lim,
                "n {} k {k}",
                a.len()
            );
        }
    }
    for r in common::rows("czt") {
        let start: f64 = r.args[0].parse().unwrap();
        let step: f64 = r.args[1].parse().unwrap();
        let count: usize = r.args[2].parse().unwrap();
        let x: Vec<ComplexDouble> = common::list::<f64>(r.args[3])
            .chunks(4)
            .map(|c| ComplexDouble {
                re: DoubleDouble::new(c[0], c[1]),
                im: DoubleDouble::new(c[2], c[3]),
            })
            .collect();
        let e = common::list::<f64>(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let mut out = vec![ZERO; count];
        let mut scratch = vec![ZERO; czt_scratch_len(x.len(), count).unwrap()];
        czt(&x, start, step, &mut out, &mut scratch).unwrap();
        for (k, y) in out.iter().enumerate() {
            let lim = scale * 2.0_f64.powi(-100);
            assert!(
                gap(y.re, e[4 * k], e[4 * k + 1]) <= lim,
                "n {} k {k}",
                x.len()
            );
            assert!(
                gap(y.im, e[4 * k + 2], e[4 * k + 3]) <= lim,
                "n {} k {k}",
                x.len()
            );
        }
    }
}

#[test]
fn convolve_agrees_with_the_direct_sum_for_lengths_1_to_40() {
    for n in 1..=40 {
        for m in 1..=40 {
            let a = reals(n, 1000 + n as u64);
            let b = reals(m, 2000 + m as u64);
            let mut out = vec![DoubleDouble::ZERO; n + m - 1];
            convolve(&a, &b, &mut out, &mut conv_scratch(n, m)).unwrap();
            let e = direct(&a, &b);
            let size: f64 = a.iter().map(|v| v.hi().abs()).sum::<f64>()
                * b.iter().map(|v| v.hi().abs()).sum::<f64>();
            for (k, (y, w)) in out.iter().zip(&e).enumerate() {
                assert!(
                    gap(*y, w.hi(), w.lo()) <= size * 2.0_f64.powi(-100),
                    "{n} {m} {k}"
                );
            }
        }
    }
}

#[test]
fn czt_with_the_fourier_kernel_agrees_with_the_direct_sum() {
    for (n, count) in [(1, 1), (5, 9), (30, 64), (37, 64), (64, 20), (100, 70)] {
        let x = complexes(n, 7 + n as u64);
        let mut out = vec![ZERO; count];
        let mut scratch = vec![ZERO; czt_scratch_len(n, count).unwrap()];
        czt(&x, 0.0, 1.0 / 64.0, &mut out, &mut scratch).unwrap();
        let size: f64 = x.iter().map(|v| v.re.hi().abs() + v.im.hi().abs()).sum();
        for (k, y) in (0_u64..).zip(&out) {
            let w = direct_czt(&x, k);
            let lim = size * 2.0_f64.powi(-98);
            assert!(gap(y.re, w.re.hi(), w.re.lo()) <= lim, "n {n} k {k}");
            assert!(gap(y.im, w.im.hi(), w.im.lo()) <= lim, "n {n} k {k}");
        }
    }
}

#[test]
fn errors_name_the_argument_and_nothing_panics() {
    let a = reals(3, 1);
    let b = reals(4, 2);
    let mut out = vec![DoubleDouble::ZERO; 6];
    let mut sc = conv_scratch(3, 4);
    let name = |r: Result<(), Error>| match r.unwrap_err() {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        e => panic!("{e:?}"),
    };
    assert_eq!(name(convolve(&[], &b, &mut out, &mut sc)), "a");
    assert_eq!(name(convolve(&a, &[], &mut out, &mut sc)), "b");
    let bad = [DoubleDouble::from(f64::NAN)];
    assert_eq!(name(convolve(&bad, &b, &mut out, &mut sc)), "a");
    assert_eq!(name(convolve(&a, &bad, &mut out, &mut sc)), "b");
    assert_eq!(name(convolve(&a, &b, &mut out[..5], &mut sc)), "out");
    let short = sc.len() - 1;
    assert_eq!(
        name(convolve(&a, &b, &mut out, &mut sc[..short])),
        "scratch"
    );
    let x = complexes(4, 3);
    let mut y = vec![ZERO; 4];
    let mut zs = vec![ZERO; czt_scratch_len(4, 4).unwrap()];
    assert_eq!(name(czt(&[], 0.0, 0.1, &mut y, &mut zs)), "x");
    assert_eq!(name(czt(&x, f64::INFINITY, 0.1, &mut y, &mut zs)), "start");
    assert_eq!(name(czt(&x, 0.0, f64::NAN, &mut y, &mut zs)), "step");
    assert_eq!(name(czt(&x, 0.0, 0.1, &mut [], &mut zs)), "out");
    assert_eq!(name(czt(&x, 0.0, 0.1, &mut y, &mut zs[..3])), "scratch");
    let mut nf = x.clone();
    nf[1].im = DoubleDouble::from(f64::INFINITY);
    assert_eq!(name(czt(&nf, 0.0, 0.1, &mut y, &mut zs)), "x");
    // Extreme values give no panic.
    let big = vec![
        ComplexDouble {
            re: DoubleDouble::from(1e300),
            im: DoubleDouble::ZERO
        };
        4
    ];
    let _ = czt(&big, 1e300, 1e300, &mut y, &mut zs);
    let _ = convolve(
        &[DoubleDouble::from(1e300)],
        &[DoubleDouble::from(1e300)],
        &mut out[..1],
        &mut sc,
    );
    assert!(convolve_scratch_len(usize::MAX, 2).is_err());
    assert!(czt_scratch_len(usize::MAX, usize::MAX).is_err());
    assert!(czt_scratch_len(0, 3).is_err() && convolve_scratch_len(2, 0).is_err());
}

#[test]
fn convolve_u_matches_the_direct_sum_of_squares() {
    for (n, m) in [(1, 1), (3, 5), (16, 9), (20, 7), (33, 40)] {
        let a = reals(n, 11 + n as u64);
        let b = reals(m, 12 + m as u64);
        let sa = positive(n, 13);
        let sb = positive(m, 14);
        let mut out = vec![DoubleDouble::ZERO; n + m - 1];
        let mut var = vec![0.0; n + m - 1];
        let mut plain = out.clone();
        let mut sc = conv_scratch(n, m);
        convolve_u(&a, &b, &sa, &sb, &mut out, &mut var, &mut sc).unwrap();
        convolve(&a, &b, &mut plain, &mut sc).unwrap();
        assert!(
            out.iter()
                .zip(&plain)
                .all(|(u, v)| u.hi().to_bits() == v.hi().to_bits()
                    && u.lo().to_bits() == v.lo().to_bits())
        );
        for (k, v) in var.iter().enumerate() {
            let mut e = 0.0;
            for i in 0..n {
                if k >= i && k - i < m {
                    let j = k - i;
                    let (x, y) = (a[i].hi(), b[j].hi());
                    e += sa[i] * sa[i] * y * y
                        + x * x * sb[j] * sb[j]
                        + sa[i] * sa[i] * sb[j] * sb[j];
                }
            }
            assert!(
                (v - e).abs() <= 1e-12 * e.max(1e-300),
                "n {n} m {m} k {k}: {v} {e}"
            );
        }
        // One value for all samples, and zeros.
        convolve_u(&a, &b, &[0.0], &[0.0], &mut out, &mut var, &mut sc).unwrap();
        assert!(var.iter().all(|v| *v == 0.0));
        convolve_u(&a, &b, &[0.25], &sb, &mut out, &mut var, &mut sc).unwrap();
    }
}

#[test]
fn czt_u_matches_the_direct_sum_of_squares() {
    let (n, count) = (13, 20);
    let x = complexes(n, 5);
    let sd: Vec<[f64; 2]> = positive(2 * n, 6).chunks(2).map(|c| [c[0], c[1]]).collect();
    let (start, step) = (0.125, 1.0 / 64.0);
    let mut out = vec![ZERO; count];
    let mut plain = out.clone();
    let mut var = vec![NO_VAR; count];
    let mut sc = vec![ZERO; czt_scratch_len(n, count).unwrap()];
    czt_u(&x, start, step, &sd, &mut out, &mut var, &mut sc).unwrap();
    czt(&x, start, step, &mut plain, &mut sc).unwrap();
    assert_eq!(out, plain);
    for (k, v) in (0_u64..).zip(&var) {
        let (mut re, mut im, mut cov) = (0.0, 0.0, 0.0);
        for (j, s) in (0_u64..).zip(&sd) {
            // The kernel e^(-2 pi i (j / 8 + j k / 64)) = e^(-2 pi i (8 j + j k) / 64).
            let w = root(64 * 64 - (8 * j + j * k) % 64, 64);
            let (c, d) = (w.re.hi(), w.im.hi());
            re += c * c * s[0] * s[0] + d * d * s[1] * s[1];
            im += d * d * s[0] * s[0] + c * c * s[1] * s[1];
            cov += c * d * (s[0] * s[0] - s[1] * s[1]);
        }
        assert!((v.re - re).abs() <= 1e-12 * re, "k {k}: {} {re}", v.re);
        assert!((v.im - im).abs() <= 1e-12 * im, "k {k}");
        assert!((v.cov - cov).abs() <= 1e-12 * (re + im), "k {k}");
    }
    let mut z = vec![NO_VAR; count];
    czt_u(&x, start, step, &[[0.0, 0.0]], &mut out, &mut z, &mut sc).unwrap();
    assert!(z.iter().all(|v| v.re == 0.0 && v.im == 0.0 && v.cov == 0.0));
}

#[test]
fn bad_std_dev_names_std_dev() {
    let a = reals(3, 1);
    let b = reals(4, 2);
    let mut out = vec![DoubleDouble::ZERO; 6];
    let mut var = vec![0.0; 6];
    let mut sc = conv_scratch(3, 4);
    let ok = [0.1];
    for bad in [
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![0.1, 0.2],
    ] {
        for (sa, sb) in [(&bad[..], &ok[..]), (&ok[..], &bad[..])] {
            match convolve_u(&a, &b, sa, sb, &mut out, &mut var, &mut sc).unwrap_err() {
                Error::InvalidInput { name, .. } | Error::Length { name, .. } => {
                    assert!(name.starts_with("std_dev"), "{name}");
                }
                e => panic!("{e:?}"),
            }
        }
    }
    let x = complexes(4, 3);
    let mut y = vec![ZERO; 4];
    let mut v = vec![NO_VAR; 4];
    let mut zs = vec![ZERO; czt_scratch_len(4, 4).unwrap()];
    for bad in [
        vec![[-1.0, 0.0]],
        vec![[0.0, f64::NAN]],
        vec![[f64::INFINITY, 0.0]],
        vec![[0.1, 0.1]; 3],
    ] {
        match czt_u(&x, 0.0, 0.1, &bad, &mut y, &mut v, &mut zs).unwrap_err() {
            Error::InvalidInput { name, .. } | Error::Length { name, .. } => {
                assert_eq!(name, "std_dev");
            }
            e => panic!("{e:?}"),
        }
    }
}
