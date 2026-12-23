//! Scalar fixture replay through the exported C functions.
#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;
use core::ptr;
use ricemath_xprec_fft::{DoubleDouble, unit};
use ricemath_xprec_fft_capi as c;
#[cfg(test)]
fn same(a: DoubleDouble, b: DoubleDouble) {
    assert_eq!(a.hi().to_bits(), b.hi().to_bits());
    assert_eq!(a.lo().to_bits(), b.lo().to_bits());
}
#[test]
fn scalar_fixtures_match_rust_bits() {
    for row in common::rows("add") {
        let values = common::list::<f64>(row.args[0]);
        let a = DoubleDouble::new(values[0], values[1]);
        let b = DoubleDouble::new(values[2], values[3]);
        let mut out = DoubleDouble::ZERO;
        // SAFETY: The scalar output is valid and detail is optional.
        assert_eq!(
            // SAFETY: The output is valid and detail is optional.
            unsafe { c::rm_xprecfft_add(a, b, &raw mut out, ptr::null_mut()) },
            0
        );
        same(out, a + b);
    }
    for row in common::rows("sub") {
        let values = common::list::<f64>(row.args[0]);
        let a = DoubleDouble::new(values[0], values[1]);
        let b = DoubleDouble::new(values[2], values[3]);
        let mut out = DoubleDouble::ZERO;
        // SAFETY: The scalar output is valid and detail is optional.
        assert_eq!(
            // SAFETY: The output is valid and detail is optional.
            unsafe { c::rm_xprecfft_sub(a, b, &raw mut out, ptr::null_mut()) },
            0
        );
        same(out, a - b);
    }
    for row in common::rows("mul") {
        let values = common::list::<f64>(row.args[0]);
        let a = DoubleDouble::new(values[0], values[1]);
        let b = DoubleDouble::new(values[2], values[3]);
        let mut out = DoubleDouble::ZERO;
        // SAFETY: The scalar output is valid and detail is optional.
        assert_eq!(
            // SAFETY: The output is valid and detail is optional.
            unsafe { c::rm_xprecfft_mul(a, b, &raw mut out, ptr::null_mut()) },
            0
        );
        same(out, a * b);
    }
    for row in common::rows("div") {
        let values = common::list::<f64>(row.args[0]);
        let a = DoubleDouble::new(values[0], values[1]);
        let b = DoubleDouble::new(values[2], values[3]);
        let mut out = DoubleDouble::ZERO;
        // SAFETY: The scalar output is valid and detail is optional.
        assert_eq!(
            // SAFETY: The output is valid and detail is optional.
            unsafe { c::rm_xprecfft_div(a, b, &raw mut out, ptr::null_mut()) },
            0
        );
        same(out, a / b);
    }
    for row in common::rows("sqrt") {
        let values = common::list::<f64>(row.args[0]);
        let a = DoubleDouble::new(values[0], values[1]);
        let mut out = DoubleDouble::ZERO;
        // SAFETY: The scalar output is valid and detail is optional.
        assert_eq!(
            // SAFETY: The output is valid and detail is optional.
            unsafe { c::rm_xprecfft_sqrt(a, &raw mut out, ptr::null_mut()) },
            0
        );
        same(out, a.sqrt().unwrap());
    }
    for row in common::rows("unit") {
        let k = row.args[0].parse().unwrap();
        let n = row.args[1].parse().unwrap();
        let mut out = c::Complex {
            re: DoubleDouble::ZERO,
            im: DoubleDouble::ZERO,
        };
        // SAFETY: The scalar output is valid and detail is optional.
        let status = unsafe { c::rm_xprecfft_unit(k, n, &raw mut out, ptr::null_mut()) };
        match unit(k, n) {
            Ok(value) => {
                assert_eq!(status, 0);
                same(out.re, value.re);
                same(out.im, value.im);
            }
            Err(_) => assert_eq!(status, 1),
        }
    }
}
