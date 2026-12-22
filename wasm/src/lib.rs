//! WebAssembly boundary of the double-double transform library.
//!
//! The module has no `unsafe` code and no `wasm-bindgen`. The JavaScript side owns the layout:
//! it asks for an arena of `f64` slots with `rm_arena`, writes a call descriptor and the inputs
//! into it, calls `rm_call`, reads the outputs, and gives the arena back with `rm_arena(0)`.
//! Integers in a descriptor are stored as the bit pattern of an unsigned 64-bit integer.
use ricemath_xprec_fft::{
    ComplexDouble, ComplexVariance, Direction, DoubleDouble, Error, convolve, convolve_scratch_len,
    convolve_u, czt, czt_scratch_len, czt_u, deconvolve, deconvolve_scratch_len, deconvolve_u, fft,
    fft_scratch_len, fft_u, irfft, rfft, rfft_u, unit,
};
use std::ops::Range;
use std::sync::{Mutex, PoisonError};

mod ops;

static ARENA: Mutex<Vec<f64>> = Mutex::new(Vec::new());
static LAST: Mutex<(i32, &'static str, &'static str)> = Mutex::new((0, "", ""));

pub(crate) fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The view of one call: the arena and the 16 descriptor slots.
pub(crate) struct Call<'a> {
    arena: &'a mut [f64],
    p: [f64; 16],
}

impl Call<'_> {
    pub(crate) fn big(&self, i: usize) -> u64 {
        self.p.get(i).map_or(0, |v| v.to_bits())
    }
    pub(crate) fn float(&self, i: usize) -> f64 {
        self.p.get(i).copied().unwrap_or(0.0)
    }
    pub(crate) fn int(&self, i: usize) -> Result<usize, Error> {
        let bits = self.p.get(i).map_or(0, |v| v.to_bits());
        usize::try_from(bits).map_err(|_| bad("arena", "integer does not fit"))
    }
    fn span(&self, off: usize, n: usize, per: usize) -> Result<Range<usize>, Error> {
        let start = self.int(off)?;
        let len = self.int(n)?.checked_mul(per);
        let end = len.and_then(|l| start.checked_add(l));
        let range = end.map(|e| start..e);
        range
            .filter(|r| self.arena.get(r.clone()).is_some())
            .ok_or_else(|| bad("arena", "range is outside the arena"))
    }
    fn read(&self, off: usize, n: usize, per: usize) -> Result<&[f64], Error> {
        let r = self.span(off, n, per)?;
        self.arena.get(r).ok_or_else(|| bad("arena", "range"))
    }
    fn write(&mut self, off: usize, n: usize, per: usize, vals: &[f64]) -> Result<(), Error> {
        let r = self.span(off, n, per)?;
        let slot = self.arena.get_mut(r).ok_or_else(|| bad("arena", "range"))?;
        for (s, v) in slot.iter_mut().zip(vals) {
            *s = *v;
        }
        Ok(())
    }
    pub(crate) fn dd(&self, off: usize, n: usize) -> Result<Vec<DoubleDouble>, Error> {
        let s = self.read(off, n, 2)?;
        Ok(s.chunks_exact(2).map(|c| dd_of(c)).collect())
    }
    fn cx(&self, off: usize, n: usize) -> Result<Vec<ComplexDouble>, Error> {
        let s = self.read(off, n, 4)?;
        Ok(s.chunks_exact(4)
            .map(|c| ComplexDouble {
                re: dd_of(c),
                im: dd_of(c.get(2..).unwrap_or(&[])),
            })
            .collect())
    }
    fn reals(&self, off: usize, n: usize) -> Result<Vec<f64>, Error> {
        Ok(self.read(off, n, 1)?.to_vec())
    }
    fn pairs(&self, off: usize, n: usize) -> Result<Vec<[f64; 2]>, Error> {
        let s = self.read(off, n, 2)?;
        Ok(s.chunks_exact(2)
            .map(|c| {
                [
                    c.first().copied().unwrap_or(0.0),
                    c.get(1).copied().unwrap_or(0.0),
                ]
            })
            .collect())
    }
    pub(crate) fn put_dd(&mut self, off: usize, n: usize, v: &[DoubleDouble]) -> Result<(), Error> {
        let flat: Vec<f64> = v.iter().flat_map(|d| [d.hi(), d.lo()]).collect();
        self.write(off, n, 2, &flat)
    }
    pub(crate) fn put_cx(
        &mut self,
        off: usize,
        n: usize,
        v: &[ComplexDouble],
    ) -> Result<(), Error> {
        let flat: Vec<f64> = v
            .iter()
            .flat_map(|z| [z.re.hi(), z.re.lo(), z.im.hi(), z.im.lo()])
            .collect();
        self.write(off, n, 4, &flat)
    }
    fn put_var(&mut self, off: usize, n: usize, v: &[ComplexVariance]) -> Result<(), Error> {
        let flat: Vec<f64> = v.iter().flat_map(|w| [w.re, w.im, w.cov]).collect();
        self.write(off, n, 3, &flat)
    }
    pub(crate) fn put_one(&mut self, off: usize, v: f64) -> Result<(), Error> {
        let i = self.int(off)?;
        let slot = self.arena.get_mut(i).ok_or_else(|| bad("arena", "range"))?;
        *slot = v;
        Ok(())
    }
    pub(crate) fn put_real(&mut self, off: usize, n: usize, v: &[f64]) -> Result<(), Error> {
        self.write(off, n, 1, v)
    }
    fn zeros_dd(&self, off: usize, n: usize) -> Result<Vec<DoubleDouble>, Error> {
        self.span(off, n, 2)?;
        Ok(vec![DoubleDouble::ZERO; self.int(n)?])
    }
    fn zeros_cx(&self, off: usize, n: usize) -> Result<Vec<ComplexDouble>, Error> {
        self.span(off, n, 4)?;
        Ok(vec![zero(); self.int(n)?])
    }
    fn zeros_var(&self, off: usize, n: usize) -> Result<Vec<ComplexVariance>, Error> {
        self.span(off, n, 3)?;
        let z = ComplexVariance {
            re: 0.0,
            im: 0.0,
            cov: 0.0,
        };
        Ok(vec![z; self.int(n)?])
    }
    fn zeros_real(&self, off: usize, n: usize) -> Result<Vec<f64>, Error> {
        self.span(off, n, 1)?;
        Ok(vec![0.0; self.int(n)?])
    }
}

fn zero() -> ComplexDouble {
    ComplexDouble {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    }
}

fn dd_of(c: &[f64]) -> DoubleDouble {
    DoubleDouble::new(
        c.first().copied().unwrap_or(0.0),
        c.get(1).copied().unwrap_or(0.0),
    )
}

fn scratch(len: Result<usize, Error>) -> Result<Vec<ComplexDouble>, Error> {
    Ok(vec![zero(); len?])
}

fn direction(c: &Call<'_>, i: usize) -> Result<Direction, Error> {
    match c.int(i)? {
        0 => Ok(Direction::Forward),
        1 => Ok(Direction::Inverse),
        _ => Err(bad("direction", "must be -1 or +1")),
    }
}

fn op_fft(c: &mut Call<'_>) -> Result<(), Error> {
    let xs = c.cx(0, 1)?;
    let dir = direction(c, 2)?;
    let mut out = c.zeros_cx(3, 4)?;
    let mut s = scratch(fft_scratch_len(xs.len()))?;
    fft(&xs, dir, &mut out, &mut s)?;
    c.put_cx(3, 4, &out)
}

fn op_rfft(c: &mut Call<'_>) -> Result<(), Error> {
    let xs = c.dd(0, 1)?;
    let mut out = c.zeros_cx(2, 3)?;
    let mut s = scratch(fft_scratch_len(xs.len()))?;
    rfft(&xs, &mut out, &mut s)?;
    c.put_cx(2, 3, &out)
}

fn op_irfft(c: &mut Call<'_>) -> Result<(), Error> {
    let xs = c.cx(0, 1)?;
    let mut out = c.zeros_dd(2, 3)?;
    let mut s = scratch(fft_scratch_len(out.len()))?;
    irfft(&xs, &mut out, &mut s)?;
    c.put_dd(2, 3, &out)
}

fn op_convolve(c: &mut Call<'_>) -> Result<(), Error> {
    let (a, b) = (c.dd(0, 1)?, c.dd(2, 3)?);
    let mut out = c.zeros_dd(4, 5)?;
    let mut s = scratch(convolve_scratch_len(a.len(), b.len()))?;
    convolve(&a, &b, &mut out, &mut s)?;
    c.put_dd(4, 5, &out)
}

fn op_czt(c: &mut Call<'_>) -> Result<(), Error> {
    let xs = c.cx(0, 1)?;
    let (start, step) = (c.float(2), c.float(3));
    let mut out = c.zeros_cx(4, 5)?;
    let mut s = scratch(czt_scratch_len(xs.len(), out.len()))?;
    czt(&xs, start, step, &mut out, &mut s)?;
    c.put_cx(4, 5, &out)
}

fn op_deconvolve(c: &mut Call<'_>) -> Result<(), Error> {
    let (y, h) = (c.dd(0, 1)?, c.dd(2, 3)?);
    let mut out = c.zeros_dd(4, 5)?;
    let mut s = scratch(deconvolve_scratch_len(y.len()))?;
    let factor = deconvolve(&y, &h, &mut out, &mut s)?;
    c.put_dd(4, 5, &out)?;
    c.put_one(6, factor)
}

fn op_fft_u(c: &mut Call<'_>) -> Result<(), Error> {
    let xs = c.cx(0, 1)?;
    let dir = direction(c, 2)?;
    let sd = c.pairs(3, 4)?;
    let mut out = c.zeros_cx(5, 6)?;
    let mut var = c.zeros_var(7, 8)?;
    let mut s = scratch(fft_scratch_len(xs.len()))?;
    fft_u(&xs, dir, &sd, &mut out, &mut var, &mut s)?;
    c.put_cx(5, 6, &out)?;
    c.put_var(7, 8, &var)
}

fn op_rfft_u(c: &mut Call<'_>) -> Result<(), Error> {
    let xs = c.dd(0, 1)?;
    let sd = c.pairs(2, 3)?;
    let mut out = c.zeros_cx(4, 5)?;
    let mut var = c.zeros_var(6, 7)?;
    let mut s = scratch(fft_scratch_len(xs.len()))?;
    rfft_u(&xs, &sd, &mut out, &mut var, &mut s)?;
    c.put_cx(4, 5, &out)?;
    c.put_var(6, 7, &var)
}

fn op_convolve_u(c: &mut Call<'_>) -> Result<(), Error> {
    let (a, b) = (c.dd(0, 1)?, c.dd(2, 3)?);
    let (sa, sb) = (c.reals(4, 5)?, c.reals(6, 7)?);
    let mut out = c.zeros_dd(8, 9)?;
    let mut var = c.zeros_real(10, 11)?;
    let mut s = scratch(convolve_scratch_len(a.len(), b.len()))?;
    convolve_u(&a, &b, &sa, &sb, &mut out, &mut var, &mut s)?;
    c.put_dd(8, 9, &out)?;
    c.put_real(10, 11, &var)
}

fn op_czt_u(c: &mut Call<'_>) -> Result<(), Error> {
    let xs = c.cx(0, 1)?;
    let (start, step) = (c.float(2), c.float(3));
    let sd = c.pairs(4, 5)?;
    let mut out = c.zeros_cx(6, 7)?;
    let mut var = c.zeros_var(8, 9)?;
    let mut s = scratch(czt_scratch_len(xs.len(), out.len()))?;
    czt_u(&xs, start, step, &sd, &mut out, &mut var, &mut s)?;
    c.put_cx(6, 7, &out)?;
    c.put_var(8, 9, &var)
}

fn op_deconvolve_u(c: &mut Call<'_>) -> Result<(), Error> {
    let (y, h) = (c.dd(0, 1)?, c.dd(2, 3)?);
    let sd = c.reals(4, 5)?;
    let mut out = c.zeros_dd(6, 7)?;
    let mut var = c.zeros_real(8, 9)?;
    let mut s = scratch(deconvolve_scratch_len(y.len()))?;
    let factor = deconvolve_u(&y, &h, &sd, &mut out, &mut var, &mut s)?;
    c.put_dd(6, 7, &out)?;
    c.put_real(8, 9, &var)?;
    c.put_one(10, factor)
}

pub(crate) fn op_unit(c: &mut Call<'_>) -> Result<(), Error> {
    let z = unit(c.big(0), c.big(1))?;
    c.put_cx(2, 3, &[z])
}

fn dispatch(op: u32, c: &mut Call<'_>) -> Result<(), Error> {
    match op {
        1 => op_fft(c),
        2 => op_rfft(c),
        3 => op_irfft(c),
        4 => op_convolve(c),
        5 => op_czt(c),
        6 => op_deconvolve(c),
        7 => op_fft_u(c),
        8 => op_rfft_u(c),
        9 => op_convolve_u(c),
        10 => op_czt_u(c),
        11 => op_deconvolve_u(c),
        _ => ops::dispatch(op, c),
    }
}

fn kind(e: &Error) -> (i32, &'static str, &'static str) {
    match *e {
        Error::InvalidInput { name, reason } => (1, name, reason),
        Error::Length { name, .. } => (2, name, "wrong length"),
        Error::Overflow { function } => (3, function, "the value does not fit"),
        _ => (5, "", "internal error"),
    }
}

/// Resizes the arena to `len` zeroed `f64` slots and returns its byte address.
///
/// A length of zero frees the memory. The address stays valid until the next call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_arena(len: u32) -> u32 {
    let mut a = ARENA.lock().unwrap_or_else(PoisonError::into_inner);
    a.clear();
    a.shrink_to_fit();
    if let Ok(n) = usize::try_from(len) {
        a.resize(n, 0.0);
    }
    u32::try_from(a.as_ptr().addr()).unwrap_or(0)
}

/// Runs operation `op`. The descriptor starts at slot `desc` of the arena (16 slots).
///
/// Returns 0 for success, else the error kind: 1 invalid input, 2 length, 3 overflow, 5 internal.
#[unsafe(no_mangle)]
pub extern "C" fn rm_call(op: u32, desc: u32) -> i32 {
    let mut a = ARENA.lock().unwrap_or_else(PoisonError::into_inner);
    let start = usize::try_from(desc).unwrap_or(usize::MAX);
    let mut p = [0.0; 16];
    let found = start
        .checked_add(16)
        .and_then(|e| a.get(start..e))
        .map(|s| p.iter_mut().zip(s).for_each(|(d, v)| *d = *v));
    let result = match found {
        Some(()) => dispatch(op, &mut Call { arena: &mut a, p }),
        None => Err(bad("arena", "descriptor is outside the arena")),
    };
    let state = result.as_ref().err().map_or((0, "", ""), kind);
    *LAST.lock().unwrap_or_else(PoisonError::into_inner) = state;
    state.0
}

fn last() -> (i32, &'static str, &'static str) {
    *LAST.lock().unwrap_or_else(PoisonError::into_inner)
}

fn addr(s: &'static str) -> u32 {
    u32::try_from(s.as_ptr().addr()).unwrap_or(0)
}

/// Byte address of the argument name of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_err_name_ptr() -> u32 {
    addr(last().1)
}

/// Length in bytes of the argument name of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_err_name_len() -> u32 {
    u32::try_from(last().1.len()).unwrap_or(0)
}

/// Byte address of the reason of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_err_reason_ptr() -> u32 {
    addr(last().2)
}

/// Length in bytes of the reason of the last error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_err_reason_len() -> u32 {
    u32::try_from(last().2.len()).unwrap_or(0)
}
