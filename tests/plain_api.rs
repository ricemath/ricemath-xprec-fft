//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//! The function `amplitude_phase_uncertainty` is in the C and the other ports only; it has no Rust call here.
//! The operators `+`, `-`, `*`, `/` and `-x` of `DoubleDouble` are the functions add, sub, mul, div and neg.

use core::fmt::Debug;
use ricemath_xprec_fft::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn dd(hi: f64, lo: f64) -> DoubleDouble {
    DoubleDouble::new(hi, lo)
}

fn cd(re: f64, im: f64) -> ComplexDouble {
    ComplexDouble {
        re: dd(re, 1.1e-18),
        im: dd(im, -2.3e-19),
    }
}

fn zero() -> ComplexDouble {
    ComplexDouble {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    }
}

fn zero_var() -> ComplexVariance {
    ComplexVariance {
        re: 0.0,
        im: 0.0,
        cov: 0.0,
    }
}

fn reals() -> Vec<DoubleDouble> {
    vec![
        dd(1.37, 2.1e-17),
        dd(-0.713, 3.3e-18),
        dd(2.9, -1.7e-17),
        dd(0.31, 5.0e-19),
        dd(-1.93, 7.1e-18),
    ]
}

fn kernel() -> Vec<DoubleDouble> {
    vec![
        dd(0.61, 1.3e-17),
        dd(0.27, -4.1e-18),
        dd(0.09, 2.2e-18),
        dd(0.03, 9.0e-19),
        dd(0.01, -3.0e-19),
    ]
}

fn complexes() -> Vec<ComplexDouble> {
    vec![
        cd(1.37, 0.41),
        cd(-0.713, 1.77),
        cd(2.9, -0.53),
        cd(0.31, 0.07),
        cd(-1.93, 2.39),
        cd(0.83, -1.19),
    ]
}

fn first_calls() -> Vec<(&'static str, String)> {
    let a = dd(1.37, 2.1e-17);
    let b = dd(-0.713, 3.3e-18);
    pins! {
        DoubleDouble::new(1.37, 2.1e-17);
        DoubleDouble::new(0.1, 0.2);
        DoubleDouble::from(0.1);
        DoubleDouble::from(-7.3e-5);
        a.hi();
        a.lo();
        a.is_finite();
        a + b;
        a - b;
        a * b;
        a / b;
        -a;
        a.sqrt();
        dd(2.0, 1.0e-17).sqrt();
        dd(0.3, 1.0e-18).sqrt();
        unit(1, 7);
        unit(3, 16);
        unit(5, 12);
        unit(11, 13);
        unit(100, 1000);
        unit(0, 1);
        fft_scratch_len(5);
        fft_scratch_len(6);
        fft_scratch_len(1024);
        convolve_scratch_len(5, 3);
        convolve_scratch_len(17, 40);
        czt_scratch_len(6, 9);
        czt_scratch_len(31, 4);
        deconvolve_scratch_len(5);
        deconvolve_scratch_len(12);
    }
    .to_vec()
}

fn fft_calls() -> Vec<(&'static str, String)> {
    let x = complexes();
    let r = reals();
    let var = [zero_var(); 6];
    let n = fft_scratch_len(6).unwrap();
    let s = vec![zero(); n];
    pins! {
        with(&[zero(); 6], |out| fft(&x, Direction::Forward, out, &mut s.clone()));
        with(&[zero(); 6], |out| fft(&x, Direction::Inverse, out, &mut s.clone()));
        with(&[zero(); 5], |out| fft(&x[..5], Direction::Forward, out, &mut vec![zero(); fft_scratch_len(5).unwrap()]));
        with(&[zero(); 3], |out| rfft(&r, out, &mut vec![zero(); fft_scratch_len(5).unwrap()]));
        with(&[DoubleDouble::ZERO; 5], |out| irfft(&x[..3], out, &mut vec![zero(); fft_scratch_len(5).unwrap()]));
        with(&[DoubleDouble::ZERO; 6], |out| irfft(&x[..4], out, &mut s.clone()));
        with(&[zero(); 6], |out| {
            let mut v = var;
            let res = fft_u(&x, Direction::Forward, &[[0.01, 0.02], [0.03, 0.01], [0.02, 0.02], [0.05, 0.0], [0.01, 0.04], [0.02, 0.03]], out, &mut v, &mut s.clone());
            (res, v)
        });
        with(&[zero(); 6], |out| {
            let mut v = var;
            let res = fft_u(&x, Direction::Inverse, &[[0.013, 0.0]], out, &mut v, &mut s.clone());
            (res, v)
        });
        with(&[zero(); 3], |out| {
            let mut v = [zero_var(); 3];
            let res = rfft_u(&r, &[[0.017, 0.0]], out, &mut v, &mut vec![zero(); fft_scratch_len(5).unwrap()]);
            (res, v)
        });
    }
    .to_vec()
}

fn product_calls() -> Vec<(&'static str, String)> {
    let r = reals();
    let h = kernel();
    let x = complexes();
    let cn = convolve_scratch_len(5, 5).unwrap();
    let zn = czt_scratch_len(6, 4).unwrap();
    pins! {
        with(&[DoubleDouble::ZERO; 9], |out| convolve(&r, &h, out, &mut vec![zero(); cn]));
        with(&[DoubleDouble::ZERO; 7], |out| convolve(&r[..3], &h, out, &mut vec![zero(); cn]));
        with(&[DoubleDouble::ZERO; 9], |out| {
            let mut v = [0.0; 9];
            let res = convolve_u(&r, &h, &[0.011, 0.02, 0.013, 0.017, 0.009], &[0.003], out, &mut v, &mut vec![zero(); cn]);
            (res, v)
        });
        with(&[zero(); 4], |out| czt(&x, 0.1, 0.173, out, &mut vec![zero(); zn]));
        with(&[zero(); 4], |out| czt(&x, -0.37, 0.0625, out, &mut vec![zero(); zn]));
        with(&[zero(); 4], |out| {
            let mut v = [zero_var(); 4];
            let res = czt_u(&x, 0.1, 0.173, &[[0.01, 0.02]], out, &mut v, &mut vec![zero(); zn]);
            (res, v)
        });
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    let r = reals();
    let h = kernel();
    let n = deconvolve_scratch_len(5).unwrap();
    pins! {
        with(&[DoubleDouble::ZERO; 5], |out| deconvolve(&r, &h, out, &mut vec![zero(); n]));
        with(&[DoubleDouble::ZERO; 5], |out| deconvolve(&h, &r, out, &mut vec![zero(); n]));
        with(&[DoubleDouble::ZERO; 5], |out| {
            let mut v = [0.0; 5];
            let res = deconvolve_u(&r, &h, &[0.011, 0.02, 0.013, 0.017, 0.009], out, &mut v, &mut vec![zero(); n]);
            (res, v)
        });
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), fft_calls(), product_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    // A cached package test can run from a new extraction directory.
    let path = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(&path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
