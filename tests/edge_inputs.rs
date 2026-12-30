//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//! The function `amplitude_phase_uncertainty` is in the C and the other ports only; it has no Rust call here.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_xprec_fft::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The second form of `run`: NaN is a permitted input and result, because the function is an operator of
/// `DoubleDouble` or a plain reader of it. Such a function has no error type and follows IEEE 754.
fn run_nan<R: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> R) {
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in {name}{a:?}");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// The same sweep for a function with no error type; NaN is permitted.
fn sweep_nan<const N: usize, R: Debug>(name: &str, good: [f64; N], call: impl Fn([f64; N]) -> R) {
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run_nan(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_nan(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn d(x: f64) -> DoubleDouble {
    DoubleDouble::from(x)
}

fn c(re: f64, im: f64) -> ComplexDouble {
    ComplexDouble {
        re: d(re),
        im: d(im),
    }
}

fn zero() -> ComplexDouble {
    c(0.0, 0.0)
}

fn zv() -> ComplexVariance {
    ComplexVariance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    }
}

fn scratch(n: usize) -> Vec<ComplexDouble> {
    vec![zero(); n]
}

#[test]
fn double_double_and_its_operators() {
    sweeps_nan! {
        new(a = 1.0, b = 1.0e-17) => DoubleDouble::new(a, b);
        from(a = 1.0) => DoubleDouble::from(a);
        hi(a = 1.0, b = 1.0e-17) => DoubleDouble::new(a, b).hi();
        lo(a = 1.0, b = 1.0e-17) => DoubleDouble::new(a, b).lo();
        is_finite(a = 1.0, b = 1.0e-17) => DoubleDouble::new(a, b).is_finite();
        add(a = 1.0, b = 2.0, c = 1.0e-17) => d(a) + DoubleDouble::new(b, c);
        sub(a = 1.0, b = 2.0, c = 1.0e-17) => d(a) - DoubleDouble::new(b, c);
        mul(a = 1.0, b = 2.0, c = 1.0e-17) => d(a) * DoubleDouble::new(b, c);
        div(a = 1.0, b = 2.0, c = 1.0e-17) => d(a) / DoubleDouble::new(b, c);
        neg(a = 1.0, b = 1.0e-17) => -DoubleDouble::new(a, b);
    }
    sweeps! {
        sqrt(a = 2.0, b = 1.0e-17) => DoubleDouble::new(a, b).sqrt();
    }
}

#[test]
fn whole_number_arguments() {
    let numbers = [0, 1, 2, 3, u64::MAX, u64::MAX - 1, 1 << 63, (1 << 63) - 1];
    for k in numbers {
        for n in numbers {
            run("unit", &[], || unit(k, n));
        }
    }
    let sizes = [
        0,
        1,
        2,
        3,
        usize::MAX,
        usize::MAX - 1,
        usize::MAX / 2 + 1,
        usize::MAX / 2,
    ];
    for n in sizes {
        run("fft_scratch_len", &[], || fft_scratch_len(n));
        run("deconvolve_scratch_len", &[], || deconvolve_scratch_len(n));
        for m in sizes {
            run("convolve_scratch_len", &[], || convolve_scratch_len(n, m));
            run("czt_scratch_len", &[], || czt_scratch_len(n, m));
        }
    }
}

#[test]
fn transforms() {
    for direction in [Direction::Forward, Direction::Inverse] {
        sweeps! {
            fft(a = 1.0, b = 2.0, c = 1.5) => {
                let x = [c_(a, b), c_(b, c), c_(c, a), c_(a, c)];
                let mut out = [zero(); 4];
                fft(&x, direction, &mut out, &mut scratch(fft_scratch_len(4).unwrap())).map(|()| out)
            };
            fft_u(a = 1.0, b = 2.0, c = 1.5, s = 0.5) => {
                let x = [c_(a, b), c_(b, c), c_(c, a), c_(a, c)];
                let mut out = [zero(); 4];
                let mut var = [zv(); 4];
                fft_u(&x, direction, &[[s, c]], &mut out, &mut var, &mut scratch(fft_scratch_len(4).unwrap()))
                    .map(|()| (out, var))
            };
        }
    }
    sweeps! {
        rfft(a = 1.0, b = 2.0, c = 1.5) => {
            let x = [d(a), d(b), d(c), d(a)];
            let mut out = [zero(); 3];
            rfft(&x, &mut out, &mut scratch(fft_scratch_len(4).unwrap())).map(|()| out)
        };
        rfft_u(a = 1.0, b = 2.0, s = 0.5) => {
            let x = [d(a), d(b), d(a), d(b)];
            let mut out = [zero(); 3];
            let mut var = [zv(); 3];
            rfft_u(&x, &[[s, b]], &mut out, &mut var, &mut scratch(fft_scratch_len(4).unwrap()))
                .map(|()| (out, var))
        };
        irfft(a = 1.0, b = 2.0, c = 1.5) => {
            let x = [c_(a, 0.0), c_(b, c), c_(c, a)];
            let mut out = [DoubleDouble::ZERO; 4];
            irfft(&x, &mut out, &mut scratch(fft_scratch_len(4).unwrap())).map(|()| out)
        };
    }
}

/// A complex number from two `f64`; the name `c` is free for arguments.
fn c_(re: f64, im: f64) -> ComplexDouble {
    c(re, im)
}

#[test]
fn products_and_deconvolution() {
    sweeps! {
        convolve(a = 1.0, b = 2.0, c = 1.5) => {
            let mut out = [DoubleDouble::ZERO; 4];
            convolve(&[d(a), d(b), d(c)], &[d(c), d(a)], &mut out, &mut scratch(convolve_scratch_len(3, 2).unwrap()))
                .map(|()| out)
        };
        convolve_u(a = 1.0, b = 2.0, s = 0.5, t = 0.25) => {
            let mut out = [DoubleDouble::ZERO; 4];
            let mut var = [0.0; 4];
            convolve_u(&[d(a), d(b), d(a)], &[d(b), d(a)], &[s, t, s], &[t], &mut out, &mut var,
                &mut scratch(convolve_scratch_len(3, 2).unwrap())).map(|()| (out, var))
        };
        czt(a = 1.0, b = 2.0, start = 0.1, step = 0.25) => {
            let mut out = [zero(); 3];
            czt(&[c_(a, b), c_(b, a), c_(a, a)], start, step, &mut out, &mut scratch(czt_scratch_len(3, 3).unwrap()))
                .map(|()| out)
        };
        czt_u(a = 1.0, start = 0.1, step = 0.25, s = 0.5) => {
            let mut out = [zero(); 3];
            let mut var = [zv(); 3];
            czt_u(&[c_(a, 1.0), c_(1.0, a), c_(a, a)], start, step, &[[s, a]], &mut out, &mut var,
                &mut scratch(czt_scratch_len(3, 3).unwrap())).map(|()| (out, var))
        };
        deconvolve(a = 1.0, b = 2.0, c = 1.5, e = 0.5) => {
            let mut out = [DoubleDouble::ZERO; 3];
            deconvolve(&[d(a), d(b), d(c)], &[d(e), d(a), d(c)], &mut out, &mut scratch(deconvolve_scratch_len(3).unwrap()))
                .map(|factor| (factor, out))
        };
        deconvolve_u(a = 1.0, b = 2.0, e = 0.5, s = 0.25) => {
            let mut out = [DoubleDouble::ZERO; 3];
            let mut var = [0.0; 3];
            deconvolve_u(&[d(a), d(b), d(a)], &[d(e), d(b), d(a)], &[s], &mut out, &mut var,
                &mut scratch(deconvolve_scratch_len(3).unwrap())).map(|factor| (factor, out, var))
        };
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let x = [c(1.0, 0.5); 4];
    let r = [d(1.0); 4];
    for len in [0, 1, 2, 3, 4, 5, 9] {
        let mut co = vec![zero(); len];
        let mut ro = vec![DoubleDouble::ZERO; len];
        let mut var = vec![zv(); len];
        let mut fv = vec![0.0; len];
        let s = scratch(len);
        for xl in [0, 1, 3, 4] {
            let xs = &x[..xl];
            let rs = &r[..xl];
            for direction in [Direction::Forward, Direction::Inverse] {
                run("fft", &[], || fft(xs, direction, &mut co, &mut s.clone()));
                for std in [&[][..], &[[0.5, 0.0]], &[[0.5, 0.0]; 3], &[[0.5, 0.0]; 4]] {
                    run("fft_u", &[], || {
                        fft_u(xs, direction, std, &mut co, &mut var, &mut s.clone())
                    });
                }
            }
            run("rfft", &[], || rfft(rs, &mut co, &mut s.clone()));
            run("rfft_u", &[], || {
                rfft_u(rs, &[[0.5, 0.0]], &mut co, &mut var, &mut s.clone())
            });
            run("rfft_u", &[], || {
                rfft_u(rs, &[], &mut co, &mut var, &mut s.clone())
            });
            run("irfft", &[], || irfft(xs, &mut ro, &mut s.clone()));
            run("convolve", &[], || {
                convolve(rs, &r[..2], &mut ro, &mut s.clone())
            });
            run("convolve", &[], || {
                convolve(&[], &[], &mut ro, &mut s.clone())
            });
            for std in [&[][..], &[0.5], &[0.5; 4]] {
                run("convolve_u", &[], || {
                    convolve_u(rs, &r[..2], std, &[0.5], &mut ro, &mut fv, &mut s.clone())
                });
                run("deconvolve_u", &[], || {
                    deconvolve_u(rs, &r[..2], std, &mut ro, &mut fv, &mut s.clone())
                });
            }
            run("czt", &[], || czt(xs, 0.1, 0.2, &mut co, &mut s.clone()));
            run("czt_u", &[], || {
                czt_u(
                    xs,
                    0.1,
                    0.2,
                    &[[0.5, 0.0]],
                    &mut co,
                    &mut var,
                    &mut s.clone(),
                )
            });
            run("deconvolve", &[], || {
                deconvolve(rs, rs, &mut ro, &mut s.clone())
            });
            run("deconvolve", &[], || {
                deconvolve(rs, &r[..2], &mut ro, &mut s.clone())
            });
        }
    }
}
