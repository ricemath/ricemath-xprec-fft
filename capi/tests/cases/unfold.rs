//! The functions of `unfold` against the fixtures, the direct sums, and properties.

#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod common;

use crate::bridge::{convolve, deconvolve, deconvolve_u};
use ricemath_xprec_fft::{
    ComplexDouble, DoubleDouble, Error, convolve_scratch_len, deconvolve_scratch_len,
};

#[cfg(test)]
const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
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
fn scratch(n: usize) -> Vec<ComplexDouble> {
    vec![ZERO; deconvolve_scratch_len(n).unwrap()]
}

/// A kernel that is large at the centre, so its spectrum has no zero.
#[cfg(test)]
fn kernel(n: usize, seed: u64) -> Vec<DoubleDouble> {
    let mut s = seed;
    (0..n)
        .map(|i| {
            let v = if i == 0 {
                3.0 * f64::from(u32::try_from(n).unwrap())
            } else {
                0.0
            };
            DoubleDouble::new(v + random(&mut s), random(&mut s) * 1e-17)
        })
        .collect()
}

/// The circular convolution by the direct sum.
#[cfg(test)]
fn circular(h: &[DoubleDouble], x: &[DoubleDouble]) -> Vec<DoubleDouble> {
    let n = h.len();
    (0..n)
        .map(|k| (0..n).fold(DoubleDouble::ZERO, |acc, i| acc + h[(k + n - i) % n] * x[i]))
        .collect()
}

#[test]
fn deconvolve_replays_the_fixtures() {
    for r in common::rows("deconvolve") {
        let take = |text: &str| -> Vec<DoubleDouble> {
            common::list::<f64>(text)
                .chunks(2)
                .map(|c| DoubleDouble::new(c[0], c[1]))
                .collect()
        };
        let y = take(r.args[0]);
        let h = take(r.args[1]);
        let e = common::list::<f64>(r.value);
        let scale: f64 = r.scale.parse().unwrap();
        let mut out = vec![DoubleDouble::ZERO; y.len()];
        let factor = deconvolve(&y, &h, &mut out, &mut scratch(y.len())).unwrap();
        assert!((factor / scale - 1.0).abs() < 1e-6, "n {}", y.len());
        let lim = scale * 2.0_f64.powi(-100);
        for (k, v) in out.iter().enumerate() {
            assert!(gap(*v, e[k], 0.0) <= lim, "n {} k {k}", y.len());
        }
    }
}

#[test]
fn convolution_of_the_result_with_h_gives_y_back() {
    for n in [1, 2, 3, 5, 7, 12, 17, 30, 33, 50] {
        let h = kernel(n, 11 + n as u64);
        let mut s = 99 + n as u64;
        let y: Vec<DoubleDouble> = (0..n)
            .map(|_| DoubleDouble::new(random(&mut s), random(&mut s) * 1e-17))
            .collect();
        let mut out = vec![DoubleDouble::ZERO; n];
        let factor = deconvolve(&y, &h, &mut out, &mut scratch(n)).unwrap();
        let back = circular(&h, &out);
        let lim = factor * 2.0_f64.powi(-95) * 4.0 * f64::from(u32::try_from(n * n).unwrap());
        for (k, (b, w)) in back.iter().zip(&y).enumerate() {
            assert!(gap(*b, w.hi(), w.lo()) <= lim, "n {n} k {k}");
        }
    }
}

#[test]
fn linear_convolve_agrees_with_the_circular_form() {
    let n = 8;
    let h = kernel(n, 5);
    let x = kernel(n, 6);
    let mut lin = vec![DoubleDouble::ZERO; 2 * n - 1];
    let mut sc = vec![ZERO; convolve_scratch_len(n, n).unwrap()];
    convolve(&h, &x, &mut lin, &mut sc).unwrap();
    let wrapped: Vec<DoubleDouble> = (0..n)
        .map(|k| lin[k] + lin.get(k + n).copied().unwrap_or(DoubleDouble::ZERO))
        .collect();
    let mut out = vec![DoubleDouble::ZERO; n];
    deconvolve(&wrapped, &h, &mut out, &mut scratch(n)).unwrap();
    for (a, b) in out.iter().zip(&x) {
        assert!(gap(*a, b.hi(), b.lo()) < 1e-25);
    }
}

#[test]
fn errors_name_the_argument_and_nothing_panics() {
    let h = kernel(4, 1);
    let y = kernel(4, 2);
    let mut out = vec![DoubleDouble::ZERO; 4];
    let mut sc = scratch(4);
    let name = |r: Result<f64, Error>| match r.unwrap_err() {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        e => panic!("{e:?}"),
    };
    assert_eq!(name(deconvolve(&[], &h, &mut out, &mut sc)), "y");
    assert_eq!(name(deconvolve(&y, &[], &mut out, &mut sc)), "h");
    assert_eq!(name(deconvolve(&y, &h[..3], &mut out, &mut sc)), "h");
    assert_eq!(name(deconvolve(&y, &h, &mut out[..3], &mut sc)), "out");
    assert_eq!(name(deconvolve(&y, &h, &mut out, &mut sc[..4])), "scratch");
    let mut bad = y.clone();
    bad[1] = DoubleDouble::from(f64::NAN);
    assert_eq!(name(deconvolve(&bad, &h, &mut out, &mut sc)), "y");
    let mut bad = h.clone();
    bad[2] = DoubleDouble::from(f64::INFINITY);
    assert_eq!(name(deconvolve(&y, &bad, &mut out, &mut sc)), "h");
    assert!(deconvolve_scratch_len(0).is_err());
}

#[test]
fn a_zero_in_the_spectrum_of_h_names_h() {
    let zero = vec![DoubleDouble::ZERO; 4];
    let y = kernel(4, 2);
    let mut out = vec![DoubleDouble::from(7.0); 4];
    let e = deconvolve(&y, &zero, &mut out, &mut scratch(4)).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "h", .. }));
    assert!(out.iter().all(|v| v.hi().to_bits() == 7.0_f64.to_bits()));
    let ones = vec![DoubleDouble::ONE; 4];
    let e = deconvolve(&y, &ones, &mut out, &mut scratch(4)).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "h", .. }));
}

#[test]
fn variances_agree_with_the_direct_sum_and_values_have_the_same_bits() {
    for n in [1, 2, 5, 8, 13, 24] {
        let h = kernel(n, 40 + n as u64);
        let y = kernel(n, 80 + n as u64);
        let mut s = 7 + n as u64;
        let sd: Vec<f64> = (0..n).map(|_| random(&mut s).abs() + 0.1).collect();
        let mut plain = vec![DoubleDouble::ZERO; n];
        let mut with = vec![DoubleDouble::ZERO; n];
        let mut var = vec![0.0; n];
        let f1 = deconvolve(&y, &h, &mut plain, &mut scratch(n)).unwrap();
        let f2 = deconvolve_u(&y, &h, &sd, &mut with, &mut var, &mut scratch(n)).unwrap();
        assert_eq!(f1.to_bits(), f2.to_bits());
        for (a, b) in plain.iter().zip(&with) {
            assert_eq!(
                (a.hi().to_bits(), a.lo().to_bits()),
                (b.hi().to_bits(), b.lo().to_bits())
            );
        }
        // The kernel `g` of the map y -> x: the response to a unit sample.
        let mut g = vec![vec![0.0; n]; n];
        for (j, row) in g.iter_mut().enumerate() {
            let mut unit = vec![DoubleDouble::ZERO; n];
            unit[j] = DoubleDouble::ONE;
            let mut o = vec![DoubleDouble::ZERO; n];
            deconvolve(&unit, &h, &mut o, &mut scratch(n)).unwrap();
            for (slot, v) in row.iter_mut().zip(&o) {
                *slot = v.hi();
            }
        }
        for k in 0..n {
            let direct: f64 = (0..n).map(|j| (g[j][k] * sd[j]).powi(2)).sum();
            assert!(
                (var[k] - direct).abs() <= 1e-9 * direct + 1e-300,
                "n {n} k {k}"
            );
        }
        let mut zeros = vec![0.0; n];
        deconvolve_u(&y, &h, &[0.0], &mut with, &mut zeros, &mut scratch(n)).unwrap();
        assert!(zeros.iter().all(|v| *v == 0.0));
    }
}

#[test]
fn a_bad_std_dev_names_std_dev() {
    let h = kernel(4, 1);
    let y = kernel(4, 2);
    let mut out = vec![DoubleDouble::ZERO; 4];
    let mut var = vec![0.0; 4];
    let mut sc = scratch(4);
    for bad in [
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY; 4],
        vec![1.0, 1.0],
        vec![],
    ] {
        let e = deconvolve_u(&y, &h, &bad, &mut out, &mut var, &mut sc).unwrap_err();
        assert!(
            matches!(
                e,
                Error::InvalidInput {
                    name: "std_dev",
                    ..
                } | Error::Length {
                    name: "std_dev",
                    ..
                }
            ),
            "{bad:?}"
        );
    }
    let e = deconvolve_u(&y, &h, &[1.0], &mut out, &mut var[..3], &mut sc).unwrap_err();
    assert!(matches!(
        e,
        Error::Length {
            name: "variance",
            ..
        }
    ));
}
