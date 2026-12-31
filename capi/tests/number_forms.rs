//! Number forms must follow the shared register and retain C boundary rules.
use std::{fs, path::Path};

#[test]
fn register_forms_have_c_exports_and_calls() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let register = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_xprec_fft.h")).unwrap();
    let tests = fs::read_to_string(root.join("capi/tests/number_forms.rs")).unwrap();
    for line in register.lines().skip(1).filter(|line| !line.is_empty()) {
        let fields: Vec<_> = line.split('\t').collect();
        for (column, ending) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            let name = format!("rm_xprecfft_{}_{ending}(", fields[1]);
            if fields[column] == "-" {
                assert!(!header.contains(&name), "unexpected export {name}");
            } else {
                assert!(header.contains(&name), "missing export {name}");
                assert!(tests.contains(&name), "missing test call {name}");
            }
        }
    }
}

use ricemath_xprec_fft::{self as rust, ComplexDouble, DoubleDouble};
use ricemath_xprec_fft_capi as c;

#[cfg(test)]
const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

#[test]
fn czt_examples_match_plain_bits() {
    let x = [ComplexDouble {
        re: DoubleDouble::ONE,
        im: DoubleDouble::ZERO,
    }; 2];
    let mut expected = [ZERO; 2];
    rust::czt(&x, 0.125, 0.25, &mut expected, &mut [ZERO; 64]).unwrap();
    let mut out = [ZERO; 2];
    let mut work = [ZERO; 68];
    assert_eq!(
        // SAFETY: Arrays are initialized, live, aligned, disjoint and sized as stated.
        unsafe {
            c::rm_xprecfft_czt_f32(
                x.as_ptr().cast(),
                2,
                0.125,
                0.25,
                out.as_mut_ptr().cast(),
                2,
                work.as_mut_ptr().cast(),
                68,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(out, expected);
    assert_eq!(
        // SAFETY: Arrays are initialized, live, aligned, disjoint and sized as stated.
        unsafe {
            c::rm_xprecfft_czt_ratio(
                x.as_ptr().cast(),
                2,
                c::Ratio { num: 1, den: 8 },
                c::Ratio { num: 1, den: 4 },
                out.as_mut_ptr().cast(),
                2,
                work.as_mut_ptr().cast(),
                68,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(out, expected);
    // Integer inputs cannot encode the fractional example: use its exact integral counterpart.
    rust::czt(&x, 0.0, 1.0, &mut expected, &mut [ZERO; 64]).unwrap();
    assert_eq!(
        // SAFETY: Arrays are initialized, live, aligned, disjoint and sized as stated.
        unsafe {
            c::rm_xprecfft_czt_i64(
                x.as_ptr().cast(),
                2,
                0,
                1,
                out.as_mut_ptr().cast(),
                2,
                work.as_mut_ptr().cast(),
                68,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(out, expected);
}

#[test]
fn rounded_inputs_reject_large_integers_and_zero_denominators() {
    let x = [ZERO; 2];
    let mut out = [ZERO; 2];
    let mut work = [ZERO; 68];
    let large = 9_007_199_254_740_993_i64;
    for (start, step) in [(large, 0), (0, large)] {
        // SAFETY: Arrays are live, initialized and disjoint with the stated lengths.
        let status = unsafe {
            c::rm_xprecfft_czt_i64(
                x.as_ptr().cast(),
                2,
                start,
                step,
                out.as_mut_ptr().cast(),
                2,
                work.as_mut_ptr().cast(),
                68,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 1);
        assert_eq!(out, x);
    }
    let valid = c::Ratio { num: 0, den: 1 };
    for bad in [c::Ratio { num: large, den: 1 }, c::Ratio { num: 1, den: 0 }] {
        for (start, step) in [(bad, valid), (valid, bad)] {
            // SAFETY: Arrays are live, initialized and disjoint with the stated lengths.
            let status = unsafe {
                c::rm_xprecfft_czt_ratio(
                    x.as_ptr().cast(),
                    2,
                    start,
                    step,
                    out.as_mut_ptr().cast(),
                    2,
                    work.as_mut_ptr().cast(),
                    68,
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(status, 1);
            assert_eq!(out, x);
        }
    }
}

#[test]
fn deconvolve_example_matches_plain_bits() {
    let y = [DoubleDouble::from(3.0), DoubleDouble::from(4.0)];
    let h = [DoubleDouble::ONE, DoubleDouble::ZERO];
    let mut expected = [DoubleDouble::ZERO; 2];
    let factor = rust::deconvolve_f32(&y, &h, &mut expected, &mut [ZERO; 64]).unwrap();
    let mut out = [DoubleDouble::ZERO; 2];
    let mut actual_factor = 0.0_f32;
    let mut work = [ZERO; 68];
    // SAFETY: All buffers are initialized, aligned, disjoint and live for the call.
    let status = unsafe {
        c::rm_xprecfft_deconvolve_f32(
            y.as_ptr(),
            2,
            h.as_ptr(),
            2,
            out.as_mut_ptr(),
            2,
            work.as_mut_ptr().cast(),
            68,
            &raw mut actual_factor,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out, expected);
    assert_eq!(actual_factor.to_bits(), factor.to_bits());
}

#[test]
fn f32_overflow_keeps_outputs_unchanged() {
    let y = [DoubleDouble::ONE; 2];
    let h = [DoubleDouble::ONE, DoubleDouble::new(1.0, -1e-40)];
    let mut out = [DoubleDouble::from(7.0); 2];
    let before = out;
    let mut factor = 7.0_f32;
    let mut work = [ZERO; 68];
    // SAFETY: All buffers are initialized, aligned, disjoint and live for the call.
    let status = unsafe {
        c::rm_xprecfft_deconvolve_f32(
            y.as_ptr(),
            2,
            h.as_ptr(),
            2,
            out.as_mut_ptr(),
            2,
            work.as_mut_ptr().cast(),
            68,
            &raw mut factor,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 3);
    assert_eq!(out, before);
    assert_eq!(factor.to_bits(), 7.0_f32.to_bits());
}

#[test]
fn new_forms_keep_pointer_checks() {
    let mut work = [ZERO; 68];
    let mut out = [ZERO; 2];
    // SAFETY: The null input is rejected before dereference; remaining arrays are valid.
    let status = unsafe {
        c::rm_xprecfft_czt_f32(
            core::ptr::null(),
            2,
            0.0,
            1.0,
            out.as_mut_ptr().cast(),
            2,
            work.as_mut_ptr().cast(),
            68,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 4);
    assert_eq!(out, [ZERO; 2]);
}

#[test]
fn generated_files_and_language_header_coverage_are_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for args in [
        vec!["-I", "tools/gen_capi_number_forms.py", "--check"],
        vec!["-I", "tools/gen_capi.py", "--check"],
        vec!["-I", "tools/gen_php.py", "--check"],
        vec!["-I", "tools/matlab/gen_mex.py", "--check"],
        vec!["-I", "tools/check_language_functions.py"],
    ] {
        let output = std::process::Command::new("python3")
            .args(&args)
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

// Given the C number forms, when declarations are checked, then Fortran stays in sync.
#[test]
fn fortran_number_form_declarations_match_header() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let result = std::process::Command::new("python3")
        .args(["-I", "fortran/tools/gen_bindings.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

// Given generated Fortran forms, when coverage runs, then no stale exception remains.
#[test]
fn language_number_form_exceptions_match_bindings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
