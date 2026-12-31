//! Number forms preserve transform outputs and reject invalid exact inputs.

use ricemath_xprec_fft::{
    ComplexDouble, DoubleDouble, Error, Fraction, czt, czt_f32, czt_ratio, czt_scratch_len,
    deconvolve, deconvolve_f32, deconvolve_scratch_len,
};

const ZERO: ComplexDouble = ComplexDouble {
    re: DoubleDouble::ZERO,
    im: DoubleDouble::ZERO,
};

#[cfg(test)]
fn complex_bits(samples: &[ComplexDouble]) -> Vec<[u64; 4]> {
    samples
        .iter()
        .map(|v| {
            [
                v.re.hi().to_bits(),
                v.re.lo().to_bits(),
                v.im.hi().to_bits(),
                v.im.lo().to_bits(),
            ]
        })
        .collect()
}

#[test]
fn czt_ratios_and_all_integer_types_preserve_output_bits() {
    let samples = [
        ComplexDouble {
            re: DoubleDouble::new(0.7, 1e-18),
            im: DoubleDouble::from(-0.3),
        },
        ComplexDouble {
            re: DoubleDouble::from(-1.2),
            im: DoubleDouble::new(0.4, -1e-18),
        },
    ];
    let mut work = vec![ZERO; czt_scratch_len(2, 3).unwrap()];
    let mut plain = [ZERO; 3];
    let mut exact = plain;
    czt(&samples, 1.0 / 3.0, 1.0 / 7.0, &mut plain, &mut work).unwrap();
    czt_ratio(
        &samples,
        (1_i64, 3_i64),
        Fraction::new(1, 7).unwrap(),
        &mut exact,
        &mut work,
    )
    .unwrap();
    assert_eq!(complex_bits(&plain), complex_bits(&exact));
    czt(&samples, 0.0, 1.0, &mut plain, &mut work).unwrap();
    czt_ratio(&samples, 0_i32, 1_u32, &mut exact, &mut work).unwrap();
    assert_eq!(complex_bits(&plain), complex_bits(&exact));
    czt_ratio(&samples, 0_i64, 1_u64, &mut exact, &mut work).unwrap();
    assert_eq!(complex_bits(&plain), complex_bits(&exact));
}

#[test]
fn czt_refuses_invalid_exact_inputs_before_writing_output() {
    let samples = [ComplexDouble {
        re: DoubleDouble::ONE,
        im: DoubleDouble::ZERO,
    }; 2];
    let mut output = samples;
    let mut work = vec![ZERO; czt_scratch_len(2, 2).unwrap()];
    for (start, step, name) in [((1, 0), (1, 4), "start"), ((0, 1), (1, 0), "step")] {
        assert!(matches!(
            czt_ratio(&samples, start, step, &mut output, &mut work),
            Err(Error::InvalidInput { name: input, .. }) if input == name
        ));
        assert_eq!(complex_bits(&output), complex_bits(&samples));
    }
    let too_large = 9_007_199_254_740_993_i64;
    assert!(czt_ratio(&samples, too_large, 1_i32, &mut output, &mut work).is_err());
    assert_eq!(complex_bits(&output), complex_bits(&samples));
    assert!(czt_ratio(&samples, 0_i32, too_large, &mut output, &mut work).is_err());
    assert_eq!(complex_bits(&output), complex_bits(&samples));
}

#[test]
fn czt_f32_uses_the_widened_frequency_bits() {
    let samples = [ComplexDouble {
        re: DoubleDouble::ONE,
        im: DoubleDouble::ZERO,
    }; 3];
    let mut plain = [ZERO; 4];
    let mut single = plain;
    let mut work = vec![ZERO; czt_scratch_len(3, 4).unwrap()];
    let (start, step) = (0.1_f32, -0.3_f32);
    czt(
        &samples,
        f64::from(start),
        f64::from(step),
        &mut plain,
        &mut work,
    )
    .unwrap();
    czt_f32(&samples, start, step, &mut single, &mut work).unwrap();
    assert_eq!(complex_bits(&plain), complex_bits(&single));
    assert!(czt_f32(&samples, f32::NAN, step, &mut single, &mut work).is_err());
    assert_eq!(complex_bits(&plain), complex_bits(&single));
}

#[test]
fn deconvolve_f32_preserves_samples_and_rounds_the_condition_number() {
    let samples = [DoubleDouble::from(3.0), DoubleDouble::from(4.0)];
    let kernel = [DoubleDouble::from(2.0), DoubleDouble::from(0.5)];
    let mut plain = [DoubleDouble::ZERO; 2];
    let mut single = plain;
    let mut work = vec![ZERO; deconvolve_scratch_len(2).unwrap()];
    let condition = deconvolve(&samples, &kernel, &mut plain, &mut work).unwrap();
    let rounded = deconvolve_f32(&samples, &kernel, &mut single, &mut work).unwrap();
    assert_eq!(
        plain.map(|v| (v.hi().to_bits(), v.lo().to_bits())),
        single.map(|v| (v.hi().to_bits(), v.lo().to_bits()))
    );
    assert_eq!(condition.to_bits(), (5.0_f64 / 3.0).to_bits());
    assert_eq!(rounded.to_bits(), (5.0_f32 / 3.0).to_bits());
    let singular = [DoubleDouble::ONE; 2];
    assert_eq!(
        deconvolve_f32(&samples, &singular, &mut single, &mut work).unwrap_err(),
        deconvolve(&samples, &singular, &mut plain, &mut work).unwrap_err()
    );
    assert_eq!(
        plain.map(|v| (v.hi().to_bits(), v.lo().to_bits())),
        single.map(|v| (v.hi().to_bits(), v.lo().to_bits()))
    );
}

#[test]
fn exact_number_inputs_reject_unrepresentable_integers() {
    assert_eq!(
        9_007_199_254_740_992_i64.to_f64(),
        Some(9_007_199_254_740_992.0)
    );
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1_i64, 3_i64).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1_i64, 0_i64).to_f64(), None);
}

#[test]
fn number_form_check_finds_new_functions_and_open_cells() {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    let source_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = source_root.join("tools/gen_number_forms.py");
    let python = Command::new("python3").arg("--version").output();
    if python.is_err() || !script.is_file() {
        return;
    }

    let root = std::env::temp_dir().join(format!("rm_number_forms_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(script, root.join("tools/gen_number_forms.py")).unwrap();
    let source = root.join("src/a.rs");
    fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n",
    )
    .unwrap();

    let run = |args: &[&str]| {
        let output = Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/gen_number_forms.py"))
            .args(args)
            .output()
            .unwrap();
        let text = [output.stdout, output.stderr].concat();
        (
            output.status.success(),
            String::from_utf8_lossy(&text).into_owned(),
        )
    };

    assert!(run(&["--write", "a"]).0);
    assert_eq!(
        run(&["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );
    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = run(&["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(run(&["--write", "a"]).0);
    let (ok, message) = run(&["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    let _ = fs::remove_dir_all(PathBuf::from(root));
}
