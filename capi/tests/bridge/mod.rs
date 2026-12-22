//! Compare every C call with the Rust call, including each fixture input.
use ricemath_xprec_fft::{
    self as rust, ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error,
};
use ricemath_xprec_fft_capi as c;
#[cfg(test)]
fn bits<T: Copy>(values: &[T]) -> Vec<u8> {
    // SAFETY: All types tested here consist solely of initialized f64 fields, with no padding.
    unsafe { core::slice::from_raw_parts(values.as_ptr().cast(), size_of_val(values)) }.to_vec()
}
#[cfg(test)]
fn detail_name(detail: &c::Detail) -> &str {
    core::str::from_utf8(detail.name.split(|v| *v == 0).next().unwrap()).unwrap()
}
#[cfg(test)]
fn assert_error(result: &Result<(), Error>, status: i32, detail: &c::Detail) {
    match result {
        Ok(()) => assert_eq!(status, 0),
        Err(Error::InvalidInput { name, .. }) => {
            assert_eq!(status, 1);
            assert_eq!(detail_name(detail), *name);
        }
        Err(Error::Length { name, .. }) => {
            assert_eq!(status, 2);
            assert_eq!(detail_name(detail), *name);
        }
        Err(Error::Overflow { .. }) => assert_eq!(status, 3),
        _ => assert_eq!(status, 5),
    }
}

#[cfg(test)]
pub(crate) fn fft(
    x: &[ComplexDouble],
    direction: Direction,
    out: &mut [ComplexDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let before = bits(&actual);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_fft(
            x.as_ptr().cast(),
            x.len(),
            if direction == Direction::Forward {
                -1
            } else {
                1
            },
            actual.as_mut_ptr().cast(),
            actual.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::fft(x, direction, out, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
    } else {
        assert_eq!(bits(&actual), before);
    }
    result
}

#[cfg(test)]
pub(crate) fn rfft(
    x: &[DoubleDouble],
    out: &mut [ComplexDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let before = bits(&actual);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_rfft(
            x.as_ptr().cast(),
            x.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::rfft(x, out, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
    } else {
        assert_eq!(bits(&actual), before);
    }
    result
}

#[cfg(test)]
pub(crate) fn irfft(
    x: &[ComplexDouble],
    out: &mut [DoubleDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let before = bits(&actual);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_irfft(
            x.as_ptr().cast(),
            x.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::irfft(x, out, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
    } else {
        assert_eq!(bits(&actual), before);
    }
    result
}

#[cfg(test)]
pub(crate) fn fft_u(
    x: &[ComplexDouble],
    direction: Direction,
    std_dev: &[[f64; 2]],
    out: &mut [ComplexDouble],
    variance: &mut [ComplexVariance],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let mut actual_variance = variance.to_vec();
    let before = bits(&actual);
    let variance_before = bits(&actual_variance);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_fft_u(
            x.as_ptr().cast(),
            x.len(),
            if direction == Direction::Forward {
                -1
            } else {
                1
            },
            std_dev.as_ptr().cast(),
            std_dev.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            actual_variance.as_mut_ptr().cast(),
            actual_variance.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::fft_u(x, direction, std_dev, out, variance, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
        assert_eq!(bits(&actual_variance), bits(variance));
    } else {
        assert_eq!(bits(&actual), before);
        assert_eq!(bits(&actual_variance), variance_before);
    }
    result
}

#[cfg(test)]
pub(crate) fn rfft_u(
    x: &[DoubleDouble],
    std_dev: &[[f64; 2]],
    out: &mut [ComplexDouble],
    variance: &mut [ComplexVariance],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let mut actual_variance = variance.to_vec();
    let before = bits(&actual);
    let variance_before = bits(&actual_variance);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_rfft_u(
            x.as_ptr().cast(),
            x.len(),
            std_dev.as_ptr().cast(),
            std_dev.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            actual_variance.as_mut_ptr().cast(),
            actual_variance.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::rfft_u(x, std_dev, out, variance, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
        assert_eq!(bits(&actual_variance), bits(variance));
    } else {
        assert_eq!(bits(&actual), before);
        assert_eq!(bits(&actual_variance), variance_before);
    }
    result
}

#[cfg(test)]
pub(crate) fn convolve(
    a: &[DoubleDouble],
    b: &[DoubleDouble],
    out: &mut [DoubleDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let before = bits(&actual);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_convolve(
            a.as_ptr().cast(),
            a.len(),
            b.as_ptr().cast(),
            b.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::convolve(a, b, out, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
    } else {
        assert_eq!(bits(&actual), before);
    }
    result
}

#[cfg(test)]
pub(crate) fn convolve_u(
    a: &[DoubleDouble],
    b: &[DoubleDouble],
    std_dev_a: &[f64],
    std_dev_b: &[f64],
    out: &mut [DoubleDouble],
    variance: &mut [f64],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let mut actual_variance = variance.to_vec();
    let before = bits(&actual);
    let variance_before = bits(&actual_variance);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_convolve_u(
            a.as_ptr().cast(),
            a.len(),
            b.as_ptr().cast(),
            b.len(),
            std_dev_a.as_ptr().cast(),
            std_dev_a.len(),
            std_dev_b.as_ptr().cast(),
            std_dev_b.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            actual_variance.as_mut_ptr().cast(),
            actual_variance.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::convolve_u(a, b, std_dev_a, std_dev_b, out, variance, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
        assert_eq!(bits(&actual_variance), bits(variance));
    } else {
        assert_eq!(bits(&actual), before);
        assert_eq!(bits(&actual_variance), variance_before);
    }
    result
}

#[cfg(test)]
pub(crate) fn czt(
    x: &[ComplexDouble],
    start: f64,
    step: f64,
    out: &mut [ComplexDouble],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let before = bits(&actual);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_czt(
            x.as_ptr().cast(),
            x.len(),
            start,
            step,
            actual.as_mut_ptr().cast(),
            actual.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::czt(x, start, step, out, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
    } else {
        assert_eq!(bits(&actual), before);
    }
    result
}

#[cfg(test)]
pub(crate) fn czt_u(
    x: &[ComplexDouble],
    start: f64,
    step: f64,
    std_dev: &[[f64; 2]],
    out: &mut [ComplexDouble],
    variance: &mut [ComplexVariance],
    scratch: &mut [ComplexDouble],
) -> Result<(), Error> {
    let mut actual = out.to_vec();
    let mut actual_variance = variance.to_vec();
    let before = bits(&actual);
    let variance_before = bits(&actual_variance);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_czt_u(
            x.as_ptr().cast(),
            x.len(),
            start,
            step,
            std_dev.as_ptr().cast(),
            std_dev.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            actual_variance.as_mut_ptr().cast(),
            actual_variance.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut detail,
        )
    };
    let result = rust::czt_u(x, start, step, std_dev, out, variance, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
        assert_eq!(bits(&actual_variance), bits(variance));
    } else {
        assert_eq!(bits(&actual), before);
        assert_eq!(bits(&actual_variance), variance_before);
    }
    result
}

#[cfg(test)]
pub(crate) fn deconvolve(
    y: &[DoubleDouble],
    h: &[DoubleDouble],
    out: &mut [DoubleDouble],
    scratch: &mut [ComplexDouble],
) -> Result<f64, Error> {
    let mut actual = out.to_vec();
    let before = bits(&actual);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut factor = -123.0;
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_deconvolve(
            y.as_ptr().cast(),
            y.len(),
            h.as_ptr().cast(),
            h.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut factor,
            &raw mut detail,
        )
    };
    let result = rust::deconvolve(y, h, out, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
        assert_eq!(factor.to_bits(), result.as_ref().unwrap().to_bits());
    } else {
        assert_eq!(bits(&actual), before);
        assert_eq!(factor.to_bits(), (-123.0_f64).to_bits());
    }
    result
}

#[cfg(test)]
pub(crate) fn deconvolve_u(
    y: &[DoubleDouble],
    h: &[DoubleDouble],
    std_dev: &[f64],
    out: &mut [DoubleDouble],
    variance: &mut [f64],
    scratch: &mut [ComplexDouble],
) -> Result<f64, Error> {
    let mut actual = out.to_vec();
    let mut actual_variance = variance.to_vec();
    let before = bits(&actual);
    let variance_before = bits(&actual_variance);
    let mut work = vec![
        ComplexDouble {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO
        };
        scratch.len() + 2 * out.len()
    ];
    let mut factor = -123.0;
    let mut detail = c::Detail {
        kind: 0,
        name: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: Owned initialized buffers are aligned, disjoint, and sized by the pointers.
    let status = unsafe {
        c::rm_xprecfft_deconvolve_u(
            y.as_ptr().cast(),
            y.len(),
            h.as_ptr().cast(),
            h.len(),
            std_dev.as_ptr().cast(),
            std_dev.len(),
            actual.as_mut_ptr().cast(),
            actual.len(),
            actual_variance.as_mut_ptr().cast(),
            actual_variance.len(),
            work.as_mut_ptr().cast(),
            work.len(),
            &raw mut factor,
            &raw mut detail,
        )
    };
    let result = rust::deconvolve_u(y, h, std_dev, out, variance, scratch);
    assert_error(
        &result.as_ref().map(|_| ()).map_err(|e| *e),
        status,
        &detail,
    );
    if result.is_ok() {
        assert_eq!(bits(&actual), bits(out));
        assert_eq!(bits(&actual_variance), bits(variance));
        assert_eq!(factor.to_bits(), result.as_ref().unwrap().to_bits());
    } else {
        assert_eq!(bits(&actual), before);
        assert_eq!(bits(&actual_variance), variance_before);
        assert_eq!(factor.to_bits(), (-123.0_f64).to_bits());
    }
    result
}
