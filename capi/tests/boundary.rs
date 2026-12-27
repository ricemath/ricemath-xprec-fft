//! Pointer checks and late failures keep output bytes intact.
use core::ptr;
use ricemath_xprec_fft::{ComplexDouble, DoubleDouble};
use ricemath_xprec_fft_capi as c;

#[cfg(test)]
fn detail() -> c::Detail {
    c::Detail {
        kind: -1,
        name: [0; 32],
        reason: [0; 128],
    }
}
#[cfg(test)]
fn name(d: &c::Detail) -> &str {
    core::str::from_utf8(d.name.split(|b| *b == 0).next().unwrap()).unwrap()
}

#[test]
fn null_alignment_length_overflow_and_alias_errors_write_no_result() {
    let z = c::Complex {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    };
    let mut out = [z; 1];
    let mut scratch = [z; 32];
    let mut d = detail();
    // SAFETY: All non-null pointers refer to valid disjoint buffers. Rejected pointers are never read.
    let status = unsafe {
        c::rm_xprecfft_fft(
            ptr::null(),
            1,
            -1,
            out.as_mut_ptr(),
            1,
            scratch.as_mut_ptr(),
            32,
            &raw mut d,
        )
    };
    assert_eq!(status, 4);
    assert_eq!(name(&d), "x");
    assert_eq!(out[0].re, DoubleDouble::ZERO);
    // SAFETY: The oversized input length is rejected before any slice is formed.
    let status = unsafe {
        c::rm_xprecfft_fft(
            out.as_ptr(),
            usize::MAX,
            -1,
            ptr::null_mut(),
            0,
            scratch.as_mut_ptr(),
            32,
            &raw mut d,
        )
    };
    assert_eq!(status, 3);
    assert_eq!(name(&d), "x");
    let misaligned = out.as_ptr().cast::<u8>().wrapping_add(1).cast();
    // SAFETY: The misaligned pointer is rejected before dereference.
    let status = unsafe {
        c::rm_xprecfft_fft(
            misaligned,
            1,
            -1,
            ptr::null_mut(),
            0,
            scratch.as_mut_ptr(),
            32,
            &raw mut d,
        )
    };
    assert_eq!(status, 1);
    assert_eq!(name(&d), "x");
    // SAFETY: Overlapping buffers are rejected before forming references.
    let status = unsafe {
        c::rm_xprecfft_fft(
            out.as_ptr(),
            1,
            -1,
            out.as_mut_ptr(),
            1,
            scratch.as_mut_ptr(),
            32,
            &raw mut d,
        )
    };
    assert_eq!(status, 1);
    assert_eq!(name(&d), "buffers");
    assert_eq!(out[0].re, DoubleDouble::ZERO);
    // SAFETY: A null scalar result is rejected, and detail is valid.
    assert_eq!(
        // SAFETY: The call uses the valid storage and rejection contract described above.
        unsafe { c::rm_xprecfft_unit(0, 1, ptr::null_mut(), &raw mut d) },
        4
    );
    // SAFETY: Null detail is permitted; invalid n is rejected by Rust.
    assert_eq!(
        // SAFETY: The call uses the valid storage and rejection contract described above.
        unsafe { c::rm_xprecfft_unit(0, 0, out.as_mut_ptr(), ptr::null_mut()) },
        1
    );
    assert_eq!(out[0].re, DoubleDouble::ZERO);
}

#[test]
fn late_uncertainty_overflow_keeps_values_variance_and_factor() {
    let y = [DoubleDouble::ONE];
    let h = [DoubleDouble::ONE];
    let mut out = [DoubleDouble::from(19.0)];
    let mut variance = [23.0_f64];
    let mut factor = 29.0_f64;
    let sd = [f64::MAX];
    let z = ComplexDouble {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    };
    let mut scratch = [z; 64];
    let mut d = detail();
    // SAFETY: All buffers are valid, initialized, aligned and disjoint.
    let status = unsafe {
        c::rm_xprecfft_deconvolve_u(
            y.as_ptr(),
            1,
            h.as_ptr(),
            1,
            sd.as_ptr(),
            1,
            out.as_mut_ptr(),
            1,
            variance.as_mut_ptr(),
            1,
            scratch.as_mut_ptr().cast(),
            64,
            &raw mut factor,
            &raw mut d,
        )
    };
    assert_eq!(status, 3);
    assert_eq!(d.kind, 3);
    assert_eq!(out[0], DoubleDouble::from(19.0));
    assert_eq!(variance[0].to_bits(), 23.0_f64.to_bits());
    assert_eq!(factor.to_bits(), 29.0_f64.to_bits());
}

#[test]
fn neg_negates_both_parts_and_rejects_a_null_result_pointer() {
    let mut out = DoubleDouble::new(7.0, 0.0);
    let mut d = detail();
    // SAFETY: Out and detail are valid, aligned and disjoint.
    let status = unsafe {
        c::rm_xprecfft_neg(
            DoubleDouble::new(1.5, 2.0_f64.powi(-60)),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out.hi().to_bits(), (-1.5_f64).to_bits());
    assert_eq!(out.lo().to_bits(), (-(2.0_f64.powi(-60))).to_bits());
    let mut d = detail();
    // SAFETY: A null result pointer is rejected before any write; detail is valid.
    let status = unsafe { c::rm_xprecfft_neg(DoubleDouble::ONE, ptr::null_mut(), &raw mut d) };
    assert_eq!(status, 4);
    assert_eq!(name(&d), "out");
    // SAFETY: Null detail is permitted; out is valid.
    let status = unsafe { c::rm_xprecfft_neg(DoubleDouble::ONE, &raw mut out, ptr::null_mut()) };
    assert_eq!(status, 0);
    assert_eq!(out.hi().to_bits(), (-1.0_f64).to_bits());
}
