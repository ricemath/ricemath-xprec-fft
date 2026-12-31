//! C boundary for the double-double transform library.
//!
//! See `docs/c-api.md` and the executable example in `capi/tests/smoke.c`.
mod number_forms;
pub use number_forms::*;

use core::{
    mem::{align_of, offset_of, size_of},
    ptr, slice,
};
use ricemath_xprec_fft::{
    self as rust, ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error,
};

/// A complex value with a fixed C layout.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Complex {
    /// Real part.
    pub re: DoubleDouble,
    /// Imaginary part.
    pub im: DoubleDouble,
}

/// The variances and covariance, in squared sample units.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Variance {
    /// Variance of the real part.
    pub re: f64,
    /// Variance of the imaginary part.
    pub im: f64,
    /// Covariance.
    pub cov: f64,
}

/// One pair of standard uncertainties.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StdDev {
    /// Real component.
    pub re: f64,
    /// Imaginary component.
    pub im: f64,
}

/// Error detail. Strings are zero terminated and have no ownership transfer.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Detail {
    /// Status code.
    pub kind: i32,
    /// Argument name, UTF-8 with a final zero.
    pub name: [u8; 32],
    /// Reason, UTF-8 with a final zero.
    pub reason: [u8; 128],
}

// Reject a build if Rust changes a layout used by a zero-copy slice.
const _: () = {
    assert!(size_of::<Complex>() == size_of::<ComplexDouble>());
    assert!(align_of::<Complex>() == align_of::<ComplexDouble>());
    assert!(offset_of!(Complex, re) == offset_of!(ComplexDouble, re));
    assert!(offset_of!(Complex, im) == offset_of!(ComplexDouble, im));
    assert!(size_of::<Variance>() == size_of::<ComplexVariance>());
    assert!(align_of::<Variance>() == align_of::<ComplexVariance>());
    assert!(offset_of!(Variance, re) == offset_of!(ComplexVariance, re));
    assert!(offset_of!(Variance, im) == offset_of!(ComplexVariance, im));
    assert!(offset_of!(Variance, cov) == offset_of!(ComplexVariance, cov));
    assert!(size_of::<StdDev>() == size_of::<[f64; 2]>());
    assert!(align_of::<StdDev>() == align_of::<[f64; 2]>());
};

#[derive(Clone, Copy)]
struct Fault(i32, &'static str, &'static str);
type Checked<T> = Result<T, Fault>;

fn fault(error: Error) -> Fault {
    match error {
        Error::InvalidInput { name, reason } => Fault(1, name, reason),
        Error::Length { name, .. } => Fault(2, name, "wrong length"),
        Error::Overflow { function } => Fault(3, function, "the value does not fit"),
        _ => Fault(5, "", "internal error"),
    }
}

#[derive(Clone, Copy)]
struct Region {
    start: usize,
    end: usize,
    writable: bool,
}
impl Region {
    fn read_only(mut self) -> Self {
        self.writable = false;
        self
    }
}
fn region<T>(p: *const T, n: usize, name: &'static str) -> Checked<Region> {
    if n == 0 {
        return Ok(Region {
            start: 0,
            end: 0,
            writable: true,
        });
    }
    if p.is_null() {
        return Err(Fault(4, name, "null pointer"));
    }
    let start = p.addr();
    if start & (align_of::<T>() - 1) != 0 {
        return Err(Fault(1, name, "misaligned pointer"));
    }
    let bytes = n
        .checked_mul(size_of::<T>())
        .filter(|&v| isize::try_from(v).is_ok())
        .ok_or(Fault(3, name, "length does not fit"))?;
    let end = start
        .checked_add(bytes)
        .ok_or(Fault(3, name, "address does not fit"))?;
    Ok(Region {
        start,
        end,
        writable: true,
    })
}
fn disjoint(regions: &[Region]) -> Checked<()> {
    for (i, a) in regions.iter().enumerate() {
        for b in regions.iter().skip(i + 1) {
            if (a.writable || b.writable) && a.start < b.end && b.start < a.end {
                return Err(Fault(1, "buffers", "buffers overlap"));
            }
        }
    }
    Ok(())
}

// The exported functions check regions before forming any references.
unsafe fn input<'a, T>(p: *const T, n: usize) -> &'a [T] {
    if n == 0 {
        return &[];
    }
    // SAFETY: The caller supplies initialized storage; the export checked its region.
    unsafe { slice::from_raw_parts(p, n) }
}
unsafe fn output<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    if n == 0 {
        return &mut [];
    }
    // SAFETY: The export checked alignment, size and disjointness; storage is initialized.
    unsafe { slice::from_raw_parts_mut(p, n) }
}

fn text<const N: usize>(value: &str) -> [u8; N] {
    let mut result = [0; N];
    for (slot, byte) in result
        .iter_mut()
        .take(N.saturating_sub(1))
        .zip(value.bytes())
    {
        *slot = byte;
    }
    result
}
fn finish(detail: *mut Detail, f: impl FnOnce() -> Checked<()>) -> i32 {
    // A bad detail pointer must not be dereferenced, even to report its own error.
    if let Err(Fault(kind, _, _)) = region(detail, usize::from(!detail.is_null()), "detail") {
        return kind;
    }
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f));
    let error = match result {
        Ok(Ok(())) => return 0,
        Ok(Err(e)) => e,
        Err(_) => Fault(5, "", "internal panic"),
    };
    if !detail.is_null() {
        let value = Detail {
            kind: error.0,
            name: text(error.1),
            reason: text(error.2),
        };
        // SAFETY: The C contract requires valid detail storage disjoint from all buffers.
        unsafe {
            ptr::write(detail, value);
        }
    }
    error.0
}

fn parse_direction(value: i32) -> Checked<Direction> {
    match value {
        -1 => Ok(Direction::Forward),
        1 => Ok(Direction::Inverse),
        _ => Err(Fault(1, "direction", "must be -1 or 1")),
    }
}
fn staged_len(base: Result<usize, Error>, count: usize) -> Result<usize, Error> {
    base?
        .checked_add(count.checked_mul(2).ok_or(Error::Overflow {
            function: "scratch_len",
        })?)
        .ok_or(Error::Overflow {
            function: "scratch_len",
        })
}

/// Normalizes the sum of two double parts.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_new(
    hi: f64,
    lo: f64,
    out: *mut DoubleDouble,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = DoubleDouble::new(hi, lo);
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Converts one double to a double-double with a zero low part.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_from(
    value: f64,
    out: *mut DoubleDouble,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = DoubleDouble::from(value);
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns the high double part.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_hi(
    value: DoubleDouble,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = value.hi();
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns the low double part.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_lo(
    value: DoubleDouble,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = value.lo();
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns 1 when both parts are finite, else 0.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_is_finite(
    value: DoubleDouble,
    out: *mut i32,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = i32::from(value.is_finite());
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Adds two double-double numbers.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_add(
    a: DoubleDouble,
    b: DoubleDouble,
    out: *mut DoubleDouble,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = a + b;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Subtracts the second double-double number from the first.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_sub(
    a: DoubleDouble,
    b: DoubleDouble,
    out: *mut DoubleDouble,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = a - b;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Multiplies two double-double numbers.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_mul(
    a: DoubleDouble,
    b: DoubleDouble,
    out: *mut DoubleDouble,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = a * b;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Divides the first double-double number by the second.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_div(
    a: DoubleDouble,
    b: DoubleDouble,
    out: *mut DoubleDouble,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = a / b;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Negates both parts of a double-double number.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_neg(
    value: DoubleDouble,
    out: *mut DoubleDouble,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = -value;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns the square root of a finite nonnegative value.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_sqrt(
    value: DoubleDouble,
    out: *mut DoubleDouble,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = value.sqrt().map_err(fault)?;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns cosine and sine of 2 pi k / n for a nonzero n.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_unit(
    k: u64,
    n: u64,
    out: *mut Complex,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = {
            let v = rust::unit(k, n).map_err(fault)?;
            Complex { re: v.re, im: v.im }
        };
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns the complex workspace count for an FFT, including staged results.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_fft_scratch_len(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = staged_len(rust::fft_scratch_len(n), n).map_err(fault)?;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns the complex workspace count for linear convolution, including staged results.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_convolve_scratch_len(
    n: usize,
    m: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = staged_len(
            rust::convolve_scratch_len(n, m),
            n.checked_add(m)
                .and_then(|v| v.checked_sub(1))
                .ok_or(Fault(3, "n", "length does not fit"))?,
        )
        .map_err(fault)?;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns the complex workspace count for a chirp transform, including staged results.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_czt_scratch_len(
    n: usize,
    count: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = staged_len(rust::czt_scratch_len(n, count), count).map_err(fault)?;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Returns the complex workspace count for circular deconvolution, including staged results.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_deconvolve_scratch_len(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let value = staged_len(rust::deconvolve_scratch_len(n), n).map_err(fault)?;
        // SAFETY: The result pointer is valid and disjoint, as checked above.
        unsafe {
            ptr::write(out, value);
        }
        Ok(())
    })
}

/// Transforms complex samples. Direction -1 is forward; +1 is inverse with scale 1 / n.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_fft(
    x: *const Complex,
    x_len: usize,
    direction: i32,
    out: *mut Complex,
    out_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(x, x_len, "x")?.read_only(),
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let x = unsafe { input(x.cast::<ComplexDouble>(), x_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<ComplexDouble>(), out_len) };
        let _ = variance_stage;
        rust::fft(x, parse_direction(direction)?, staged_out, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        Ok(())
    })
}

/// Returns the first n / 2 + 1 complex bins of the real forward transform.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_rfft(
    x: *const DoubleDouble,
    x_len: usize,
    out: *mut Complex,
    out_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(x, x_len, "x")?.read_only(),
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let x = unsafe { input(x.cast::<DoubleDouble>(), x_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<ComplexDouble>(), out_len) };
        let _ = variance_stage;
        rust::rfft(x, staged_out, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        Ok(())
    })
}

/// Reconstructs real samples from a half spectrum, with scale 1 / n.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_irfft(
    x: *const Complex,
    x_len: usize,
    out: *mut DoubleDouble,
    out_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(x, x_len, "x")?.read_only(),
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let x = unsafe { input(x.cast::<ComplexDouble>(), x_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<DoubleDouble>(), out_len) };
        let _ = variance_stage;
        rust::irfft(x, staged_out, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        Ok(())
    })
}

/// Transforms complex samples and returns the exact component variances and covariance.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_fft_u(
    x: *const Complex,
    x_len: usize,
    direction: i32,
    std_dev: *const StdDev,
    std_dev_len: usize,
    out: *mut Complex,
    out_len: usize,
    variance: *mut Variance,
    variance_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(x, x_len, "x")?.read_only(),
            region(std_dev, std_dev_len, "std_dev")?.read_only(),
            region(out, out_len, "out")?,
            region(variance, variance_len, "variance")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let x = unsafe { input(x.cast::<ComplexDouble>(), x_len) };
        // SAFETY: The input region and layout were checked.
        let std_dev = unsafe { input(std_dev.cast::<[f64; 2]>(), std_dev_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<ComplexDouble>(), out_len) };
        if variance_len != out_len {
            return Err(Fault(2, "variance", "wrong length"));
        }
        // SAFETY: The second reserved region is disjoint and has sufficient size and alignment.
        let staged_variance = unsafe {
            output(
                variance_stage.as_mut_ptr().cast::<ComplexVariance>(),
                variance_len,
            )
        };
        rust::fft_u(
            x,
            parse_direction(direction)?,
            std_dev,
            staged_out,
            staged_variance,
            work,
        )
        .map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        // SAFETY: The variance result is valid and disjoint from staging.
        unsafe {
            ptr::copy_nonoverlapping(staged_variance.as_ptr().cast(), variance, variance_len);
        }
        Ok(())
    })
}

/// Transforms real samples and returns the exact component variances and covariance.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_rfft_u(
    x: *const DoubleDouble,
    x_len: usize,
    std_dev: *const StdDev,
    std_dev_len: usize,
    out: *mut Complex,
    out_len: usize,
    variance: *mut Variance,
    variance_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(x, x_len, "x")?.read_only(),
            region(std_dev, std_dev_len, "std_dev")?.read_only(),
            region(out, out_len, "out")?,
            region(variance, variance_len, "variance")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let x = unsafe { input(x.cast::<DoubleDouble>(), x_len) };
        // SAFETY: The input region and layout were checked.
        let std_dev = unsafe { input(std_dev.cast::<[f64; 2]>(), std_dev_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<ComplexDouble>(), out_len) };
        if variance_len != out_len {
            return Err(Fault(2, "variance", "wrong length"));
        }
        // SAFETY: The second reserved region is disjoint and has sufficient size and alignment.
        let staged_variance = unsafe {
            output(
                variance_stage.as_mut_ptr().cast::<ComplexVariance>(),
                variance_len,
            )
        };
        rust::rfft_u(x, std_dev, staged_out, staged_variance, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        // SAFETY: The variance result is valid and disjoint from staging.
        unsafe {
            ptr::copy_nonoverlapping(staged_variance.as_ptr().cast(), variance, variance_len);
        }
        Ok(())
    })
}

/// Returns the linear convolution of two real sample lists.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_convolve(
    a: *const DoubleDouble,
    a_len: usize,
    b: *const DoubleDouble,
    b_len: usize,
    out: *mut DoubleDouble,
    out_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(a, a_len, "a")?.read_only(),
            region(b, b_len, "b")?.read_only(),
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let a = unsafe { input(a.cast::<DoubleDouble>(), a_len) };
        // SAFETY: The input region and layout were checked.
        let b = unsafe { input(b.cast::<DoubleDouble>(), b_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<DoubleDouble>(), out_len) };
        let _ = variance_stage;
        rust::convolve(a, b, staged_out, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        Ok(())
    })
}

/// Returns linear convolution and its exact independent product variances.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_convolve_u(
    a: *const DoubleDouble,
    a_len: usize,
    b: *const DoubleDouble,
    b_len: usize,
    std_dev_a: *const f64,
    std_dev_a_len: usize,
    std_dev_b: *const f64,
    std_dev_b_count: usize,
    out: *mut DoubleDouble,
    out_len: usize,
    variance: *mut f64,
    variance_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(a, a_len, "a")?.read_only(),
            region(b, b_len, "b")?.read_only(),
            region(std_dev_a, std_dev_a_len, "std_dev_a")?.read_only(),
            region(std_dev_b, std_dev_b_count, "std_dev_b")?.read_only(),
            region(out, out_len, "out")?,
            region(variance, variance_len, "variance")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let a = unsafe { input(a.cast::<DoubleDouble>(), a_len) };
        // SAFETY: The input region and layout were checked.
        let b = unsafe { input(b.cast::<DoubleDouble>(), b_len) };
        // SAFETY: The input region and layout were checked.
        let std_dev_a = unsafe { input(std_dev_a.cast::<f64>(), std_dev_a_len) };
        // SAFETY: The input region and layout were checked.
        let std_dev_b = unsafe { input(std_dev_b.cast::<f64>(), std_dev_b_count) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<DoubleDouble>(), out_len) };
        if variance_len != out_len {
            return Err(Fault(2, "variance", "wrong length"));
        }
        // SAFETY: The second reserved region is disjoint and has sufficient size and alignment.
        let staged_variance =
            unsafe { output(variance_stage.as_mut_ptr().cast::<f64>(), variance_len) };
        rust::convolve_u(
            a,
            b,
            std_dev_a,
            std_dev_b,
            staged_out,
            staged_variance,
            work,
        )
        .map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        // SAFETY: The variance result is valid and disjoint from staging.
        unsafe {
            ptr::copy_nonoverlapping(staged_variance.as_ptr().cast(), variance, variance_len);
        }
        Ok(())
    })
}

/// Returns the complex transform at start + k step cycles per sample.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_czt(
    x: *const Complex,
    x_len: usize,
    start: f64,
    step: f64,
    out: *mut Complex,
    out_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(x, x_len, "x")?.read_only(),
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let x = unsafe { input(x.cast::<ComplexDouble>(), x_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<ComplexDouble>(), out_len) };
        let _ = variance_stage;
        rust::czt(x, start, step, staged_out, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        Ok(())
    })
}

/// Returns the chirp transform and its exact component variances and covariance.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_czt_u(
    x: *const Complex,
    x_len: usize,
    start: f64,
    step: f64,
    std_dev: *const StdDev,
    std_dev_len: usize,
    out: *mut Complex,
    out_len: usize,
    variance: *mut Variance,
    variance_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(x, x_len, "x")?.read_only(),
            region(std_dev, std_dev_len, "std_dev")?.read_only(),
            region(out, out_len, "out")?,
            region(variance, variance_len, "variance")?,
            region(scratch, scratch_len, "scratch")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let x = unsafe { input(x.cast::<ComplexDouble>(), x_len) };
        // SAFETY: The input region and layout were checked.
        let std_dev = unsafe { input(std_dev.cast::<[f64; 2]>(), std_dev_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<ComplexDouble>(), out_len) };
        if variance_len != out_len {
            return Err(Fault(2, "variance", "wrong length"));
        }
        // SAFETY: The second reserved region is disjoint and has sufficient size and alignment.
        let staged_variance = unsafe {
            output(
                variance_stage.as_mut_ptr().cast::<ComplexVariance>(),
                variance_len,
            )
        };
        rust::czt_u(x, start, step, std_dev, staged_out, staged_variance, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        // SAFETY: The variance result is valid and disjoint from staging.
        unsafe {
            ptr::copy_nonoverlapping(staged_variance.as_ptr().cast(), variance, variance_len);
        }
        Ok(())
    })
}

/// Returns circular deconvolution and the spectral condition factor of the kernel.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_deconvolve(
    y: *const DoubleDouble,
    y_len: usize,
    h: *const DoubleDouble,
    h_len: usize,
    out: *mut DoubleDouble,
    out_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    factor: *mut f64,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(y, y_len, "y")?.read_only(),
            region(h, h_len, "h")?.read_only(),
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
            region(factor, 1, "factor")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let y = unsafe { input(y.cast::<DoubleDouble>(), y_len) };
        // SAFETY: The input region and layout were checked.
        let h = unsafe { input(h.cast::<DoubleDouble>(), h_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<DoubleDouble>(), out_len) };
        let _ = variance_stage;
        let value = rust::deconvolve(y, h, staged_out, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        // SAFETY: The scalar output was checked before the computation.
        unsafe {
            ptr::write(factor, value);
        }
        Ok(())
    })
}

/// Returns circular deconvolution, its variances, and the spectral condition factor.
///
/// # Examples
/// The C99 call in `capi/tests/smoke.c` is compiled and run by the gate.
///
/// # Errors
/// Returns a status and leaves result buffers unchanged on error.
///
/// # Safety
/// Pointers must refer to initialized, aligned storage of the stated length.
/// All buffers, including detail, must be disjoint and live for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_deconvolve_u(
    y: *const DoubleDouble,
    y_len: usize,
    h: *const DoubleDouble,
    h_len: usize,
    std_dev: *const f64,
    std_dev_len: usize,
    out: *mut DoubleDouble,
    out_len: usize,
    variance: *mut f64,
    variance_len: usize,
    scratch: *mut Complex,
    scratch_len: usize,
    factor: *mut f64,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: This export forwards the documented C pointer contract.
    finish(detail, || {
        disjoint(&[
            region(y, y_len, "y")?.read_only(),
            region(h, h_len, "h")?.read_only(),
            region(std_dev, std_dev_len, "std_dev")?.read_only(),
            region(out, out_len, "out")?,
            region(variance, variance_len, "variance")?,
            region(scratch, scratch_len, "scratch")?,
            region(factor, 1, "factor")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: The input region and layout were checked.
        let y = unsafe { input(y.cast::<DoubleDouble>(), y_len) };
        // SAFETY: The input region and layout were checked.
        let h = unsafe { input(h.cast::<DoubleDouble>(), h_len) };
        // SAFETY: The input region and layout were checked.
        let std_dev = unsafe { input(std_dev.cast::<f64>(), std_dev_len) };
        let reserve = out_len
            .checked_mul(2)
            .ok_or(Fault(3, "out", "length does not fit"))?;
        if scratch_len < reserve {
            return Err(Fault(2, "scratch", "too short for staged outputs"));
        }
        // SAFETY: Scratch has a checked disjoint region and compatible layout.
        let scratch = unsafe { output(scratch.cast::<ComplexDouble>(), scratch_len) };
        let (staging, work) = scratch.split_at_mut(reserve);
        let (value_stage, variance_stage) = staging.split_at_mut(out_len);
        // SAFETY: The reserved region holds at least out_len elements of this type.
        let staged_out =
            unsafe { output(value_stage.as_mut_ptr().cast::<DoubleDouble>(), out_len) };
        if variance_len != out_len {
            return Err(Fault(2, "variance", "wrong length"));
        }
        // SAFETY: The second reserved region is disjoint and has sufficient size and alignment.
        let staged_variance =
            unsafe { output(variance_stage.as_mut_ptr().cast::<f64>(), variance_len) };
        let value =
            rust::deconvolve_u(y, h, std_dev, staged_out, staged_variance, work).map_err(fault)?;
        // SAFETY: Outputs are valid, disjoint and have the exact staged length.
        unsafe {
            ptr::copy_nonoverlapping(staged_out.as_ptr().cast(), out, out_len);
        }
        // SAFETY: The variance result is valid and disjoint from staging.
        unsafe {
            ptr::copy_nonoverlapping(staged_variance.as_ptr().cast(), variance, variance_len);
        }
        // SAFETY: The scalar output was checked before the computation.
        unsafe {
            ptr::write(factor, value);
        }
        Ok(())
    })
}

/// Standard uncertainties of amplitude and phase.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PolarUncertainty {
    /// Standard uncertainty of amplitude, in sample units.
    pub amplitude: f64,
    /// Standard uncertainty of phase, in radians.
    pub phase: f64,
}

/// Propagates a complex covariance matrix by the first derivative.
///
/// # Examples
/// The gate runs the unit-amplitude example in `capi/tests/smoke.c`.
///
/// # Errors
/// Rejects an invalid covariance matrix, nonfinite arithmetic, and a value
/// whose squared amplitude is no larger than the total component variance.
///
/// # Safety
/// `out` and non-null `detail` must be valid, aligned and disjoint.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_xprecfft_amplitude_phase_uncertainty(
    value: Complex,
    variance: Variance,
    out: *mut PolarUncertainty,
    detail: *mut Detail,
) -> i32 {
    finish(detail, || {
        disjoint(&[
            region(out, 1, "out")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        let re = value.re;
        let im = value.im;
        let vr = DoubleDouble::from(variance.re);
        let vi = DoubleDouble::from(variance.im);
        let cov = DoubleDouble::from(variance.cov);
        let norm = re * re + im * im;
        if !re.is_finite() || !im.is_finite() || !norm.is_finite() {
            return Err(Fault(1, "value", "must be finite and within range"));
        }
        if !vr.is_finite()
            || !vi.is_finite()
            || !cov.is_finite()
            || vr < DoubleDouble::ZERO
            || vi < DoubleDouble::ZERO
            || cov * cov > vr * vi
        {
            return Err(Fault(
                1,
                "variance",
                "must be a finite positive semidefinite matrix",
            ));
        }
        if norm <= vr + vi {
            return Err(Fault(1, "value", "zero within uncertainty"));
        }
        let cross = DoubleDouble::from(2.0) * re * im * cov;
        let amplitude = ((re * re * vr + im * im * vi + cross) / norm)
            .sqrt()
            .map_err(fault)?
            .hi();
        let phase = ((im * im * vr + re * re * vi - cross) / (norm * norm))
            .sqrt()
            .map_err(fault)?
            .hi();
        if !amplitude.is_finite() || !phase.is_finite() {
            return Err(Fault(3, "variance", "propagated uncertainty does not fit"));
        }
        // SAFETY: The result pointer is valid and disjoint as checked above.
        unsafe {
            ptr::write(out, PolarUncertainty { amplitude, phase });
        }
        Ok(())
    })
}
