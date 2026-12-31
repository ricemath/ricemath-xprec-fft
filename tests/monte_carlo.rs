//! Fixed-seed Monte Carlo checks of uncertainty against perturbed plain transforms.

use ricemath_xprec_fft::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, convolve, convolve_scratch_len,
    convolve_u, czt, czt_scratch_len, czt_u, deconvolve, deconvolve_scratch_len, deconvolve_u, fft,
    fft_scratch_len, fft_u, rfft, rfft_u,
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

/// Independent sign draws give zero-mean noise with variance `std_dev^2`.
#[cfg(test)]
fn noise(state: &mut u64, std_dev: f64) -> DoubleDouble {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    DoubleDouble::from(if *state >> 63 == 0 { std_dev } else { -std_dev })
}

#[cfg(test)]
fn perturb(x: &[ComplexDouble], sd: &[[f64; 2]], state: &mut u64) -> Vec<ComplexDouble> {
    x.iter()
        .enumerate()
        .map(|(j, x)| {
            let s = sd.get(j).unwrap_or(&sd[0]);
            ComplexDouble {
                re: x.re + noise(state, s[0]),
                im: x.im + noise(state, s[1]),
            }
        })
        .collect()
}

#[cfg(test)]
fn real(values: &[DoubleDouble]) -> Vec<ComplexDouble> {
    values
        .iter()
        .map(|&re| ComplexDouble { re, ..ZERO })
        .collect()
}

/// Measure centered second moments of plain outputs, without using propagation formulas.
#[cfg(test)]
fn compare_monte_carlo(
    nominal: &[ComplexDouble],
    expected: &[ComplexVariance],
    mut simulate: impl FnMut(&mut u64) -> Vec<ComplexDouble>,
) {
    let mut state = 0x83d2_e17a_56b4_c901;
    let mut moments = vec![[0.0; 5]; nominal.len()];
    let draws = 8192;
    for _ in 0..draws {
        let sample = simulate(&mut state);
        assert_eq!(sample.len(), nominal.len());
        for ((value, center), sums) in sample.iter().zip(nominal).zip(&mut moments) {
            let re = (value.re - center.re).hi();
            let im = (value.im - center.im).hi();
            for (sum, term) in sums.iter_mut().zip([re, im, re * re, im * im, re * im]) {
                *sum += term;
            }
        }
    }
    // Six percent allows finite-sample scatter while detecting derivative and scale errors.
    // Covariance uses the marginal scale, so zero covariance remains testable.
    for (k, (sums, predicted)) in moments.iter().zip(expected).enumerate() {
        let [re, im, rr, ii, ri] = sums.map(|v| v / f64::from(draws));
        for (label, observed, wanted, scale) in [
            ("real variance", rr - re * re, predicted.re, predicted.re),
            (
                "imaginary variance",
                ii - im * im,
                predicted.im,
                predicted.im,
            ),
            (
                "covariance",
                ri - re * im,
                predicted.cov,
                (predicted.re * predicted.im).sqrt(),
            ),
        ] {
            assert!(
                (observed - wanted).abs() <= 0.06 * scale + 1e-24,
                "Monte Carlo output {k} {label}: measured {observed}, predicted {wanted}"
            );
        }
    }
}

#[cfg(test)]
fn real_variances(values: &[f64]) -> Vec<ComplexVariance> {
    values
        .iter()
        .map(|&re| ComplexVariance { re, ..NO_VAR })
        .collect()
}

#[test]
fn monte_carlo_fft_u_forward_inverse_and_broadcast() {
    // Given unequal component errors, when either FFT direction runs, then scatter matches.
    for direction in [Direction::Forward, Direction::Inverse] {
        for sd in [
            vec![[0.3, 0.1]],
            vec![[0.0, 0.2], [0.7, 0.1], [0.1, 0.6], [0.2, 0.0]],
        ] {
            let x = vec![
                ComplexDouble {
                    re: DoubleDouble::ONE,
                    ..ZERO
                };
                4
            ];
            let mut out = vec![ZERO; 4];
            let mut variance = vec![NO_VAR; 4];
            let mut scratch = vec![ZERO; fft_scratch_len(4).unwrap()];
            fft_u(&x, direction, &sd, &mut out, &mut variance, &mut scratch).unwrap();
            compare_monte_carlo(&out, &variance, |state| {
                let sample = perturb(&x, &sd, state);
                let mut result = vec![ZERO; 4];
                fft(&sample, direction, &mut result, &mut scratch).unwrap();
                result
            });
        }
    }
}

#[test]
fn monte_carlo_rfft_u_odd_even_and_zero_components() {
    // Given real samples, when odd and even transforms run, then all retained bins match.
    for n in [4, 5] {
        let x = vec![DoubleDouble::ONE; n];
        let sd = [[0.0, 0.0], [0.7, 0.0], [0.1, 0.0], [0.2, 0.0], [0.4, 0.0]];
        let mut out = vec![ZERO; n / 2 + 1];
        let mut variance = vec![NO_VAR; out.len()];
        let mut scratch = vec![ZERO; fft_scratch_len(n).unwrap()];
        rfft_u(&x, &sd[..n], &mut out, &mut variance, &mut scratch).unwrap();
        compare_monte_carlo(&out, &variance, |state| {
            let sample: Vec<_> = x
                .iter()
                .zip(sd)
                .map(|(&x, s)| x + noise(state, s[0]))
                .collect();
            let mut result = vec![ZERO; out.len()];
            rfft(&sample, &mut result, &mut scratch).unwrap();
            result
        });
    }
}

#[test]
fn monte_carlo_czt_u_includes_nonzero_covariance() {
    // Given unequal real and imaginary errors, when the CZT runs, then covariance matches too.
    let x = vec![
        ComplexDouble {
            re: DoubleDouble::ONE,
            ..ZERO
        };
        3
    ];
    let sd = [[0.0, 0.2], [0.7, 0.1], [0.1, 0.6]];
    let (start, step) = (0.125, 0.0625);
    let mut out = vec![ZERO; 5];
    let mut variance = vec![NO_VAR; 5];
    let mut scratch = vec![ZERO; czt_scratch_len(3, 5).unwrap()];
    czt_u(&x, start, step, &sd, &mut out, &mut variance, &mut scratch).unwrap();
    assert!(variance.iter().any(|v| v.cov.abs() > 0.01));
    compare_monte_carlo(&out, &variance, |state| {
        let sample = perturb(&x, &sd, state);
        let mut result = vec![ZERO; 5];
        czt(&sample, start, step, &mut result, &mut scratch).unwrap();
        result
    });
}

#[test]
fn monte_carlo_convolve_u_includes_noise_in_both_inputs() {
    // Given noisy operands, including zero means, when convolved, then product noise is retained.
    for a in [[0.0, 0.0, 0.0], [1.0, -0.5, 0.25]] {
        let a = a.map(DoubleDouble::from);
        let b = [DoubleDouble::ZERO, DoubleDouble::from(0.75)];
        let sa = [0.3, 0.1, 0.5];
        let sb = [0.4, 0.2];
        let mut out = vec![DoubleDouble::ZERO; 4];
        let mut variance = vec![0.0; 4];
        let mut scratch = vec![ZERO; convolve_scratch_len(3, 2).unwrap()];
        convolve_u(&a, &b, &sa, &sb, &mut out, &mut variance, &mut scratch).unwrap();
        compare_monte_carlo(&real(&out), &real_variances(&variance), |state| {
            let a: Vec<_> = a
                .iter()
                .zip(sa)
                .map(|(&x, s)| x + noise(state, s))
                .collect();
            let b: Vec<_> = b
                .iter()
                .zip(sb)
                .map(|(&x, s)| x + noise(state, s))
                .collect();
            let mut result = vec![DoubleDouble::ZERO; 4];
            convolve(&a, &b, &mut result, &mut scratch).unwrap();
            real(&result)
        });
    }
}

#[test]
fn monte_carlo_deconvolve_u_with_exact_kernel() {
    // Given an exact nontrivial kernel, when noisy data is deconvolved, then scatter matches.
    let y = [1.0, -0.5, 0.25, 2.0].map(DoubleDouble::from);
    let h = [2.0, 0.25, -0.125, 0.0].map(DoubleDouble::from);
    for sd in [vec![0.3], vec![0.0, 0.7, 0.1, 0.2]] {
        let mut out = vec![DoubleDouble::ZERO; 4];
        let mut variance = vec![0.0; 4];
        let mut scratch = vec![ZERO; deconvolve_scratch_len(4).unwrap()];
        deconvolve_u(&y, &h, &sd, &mut out, &mut variance, &mut scratch).unwrap();
        compare_monte_carlo(&real(&out), &real_variances(&variance), |state| {
            let sample: Vec<_> = y
                .iter()
                .enumerate()
                .map(|(j, &x)| x + noise(state, *sd.get(j).unwrap_or(&sd[0])))
                .collect();
            let mut result = vec![DoubleDouble::ZERO; 4];
            deconvolve(&sample, &h, &mut result, &mut scratch).unwrap();
            real(&result)
        });
    }
}
