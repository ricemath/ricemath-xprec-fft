//! First derivative propagation checked against a fixed-seed Monte Carlo run.
use core::ptr;
use ricemath_xprec_fft::DoubleDouble;
use ricemath_xprec_fft_capi as c;

#[cfg(test)]
fn normal(seed: &mut u64) -> f64 {
    // Twelve independent uniform values give a zero-mean, unit-variance sample.
    let mut total = -6.0;
    for _ in 0..12 {
        *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        total += f64::from(u32::try_from(*seed >> 32).unwrap()) / 4_294_967_296.0;
    }
    total
}

#[test]
fn polar_uncertainty_matches_fixed_seed_monte_carlo_and_rejects_zero() {
    let value = c::Complex {
        re: DoubleDouble::from(3.0),
        im: DoubleDouble::from(4.0),
    };
    let variance = c::Variance {
        re: 1e-6,
        im: 4e-6,
        cov: 0.0,
    };
    let mut out = c::PolarUncertainty {
        amplitude: -1.0,
        phase: -1.0,
    };
    // SAFETY: The scalar output is valid; detail is optional.
    assert_eq!(
        // SAFETY: The output is valid, initialized and disjoint; detail is optional.
        unsafe {
            c::rm_xprecfft_amplitude_phase_uncertainty(
                value,
                variance,
                &raw mut out,
                ptr::null_mut(),
            )
        },
        0
    );
    let mut seed = 73;
    let mut amp_sum = 0.0;
    let mut amp_square = 0.0;
    let mut phase_sum = 0.0;
    let mut phase_square = 0.0;
    let count = 50_000;
    for _ in 0..count {
        let re = 3.0 + 0.001 * normal(&mut seed);
        let im = 4.0 + 0.002 * normal(&mut seed);
        let amplitude = re.hypot(im) - 5.0;
        let phase = im.atan2(re) - 4.0_f64.atan2(3.0);
        amp_sum += amplitude;
        amp_square += amplitude * amplitude;
        phase_sum += phase;
        phase_square += phase * phase;
    }
    let count = f64::from(count);
    let amplitude = (amp_square / count - (amp_sum / count).powi(2)).sqrt();
    let phase = (phase_square / count - (phase_sum / count).powi(2)).sqrt();
    assert!((amplitude / out.amplitude - 1.0).abs() < 0.02);
    assert!((phase / out.phase - 1.0).abs() < 0.02);
    let before = (out.amplitude.to_bits(), out.phase.to_bits());
    let zero = c::Complex {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    };
    // SAFETY: The scalar output is valid; detail is optional. The value is rejected.
    assert_eq!(
        // SAFETY: The output is valid, initialized and disjoint; detail is optional.
        unsafe {
            c::rm_xprecfft_amplitude_phase_uncertainty(
                zero,
                variance,
                &raw mut out,
                ptr::null_mut(),
            )
        },
        1
    );
    assert_eq!((out.amplitude.to_bits(), out.phase.to_bits()), before);
    let invalid = c::Variance {
        re: 1.0,
        im: 1.0,
        cov: 2.0,
    };
    // SAFETY: The scalar output is valid; detail is optional. The covariance is rejected.
    assert_eq!(
        // SAFETY: The output is valid, initialized and disjoint; detail is optional.
        unsafe {
            c::rm_xprecfft_amplitude_phase_uncertainty(
                value,
                invalid,
                &raw mut out,
                ptr::null_mut(),
            )
        },
        1
    );
    assert_eq!((out.amplitude.to_bits(), out.phase.to_bits()), before);
}
