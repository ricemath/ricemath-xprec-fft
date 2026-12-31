//! Regression checks for the repaired verification statements.

use ricemath_xprec_fft::DoubleDouble;

#[test]
fn double_parts_example_reads_both_parts_and_finiteness() {
    let value = DoubleDouble::new(1.0, 1e-20);
    assert_eq!(value.hi(), 1.0);
    assert_eq!(value.lo(), 1e-20);
    assert!(value.is_finite());
    assert!(!DoubleDouble::new(f64::INFINITY, 0.0).is_finite());
}

#[test]
fn spec_references_the_double_parts_property() {
    if let Some(text) = repository_text("spec/double_parts.yaml") {
        assert!(text.contains(
            "tests/sverif_repairs.rs::double_parts_example_reads_both_parts_and_finiteness"
        ));
    }
}

#[test]
fn verification_statements_distinguish_oracle_and_parity_checks() {
    if let Some(text) = repository_text("docs/sverif/dod.md") {
        for required in [
            "Accessor examples may share",
            "Derived methods need no unread-source claim",
            "Deconvolution expected samples are exact integers",
            "Parity references may come from Rust",
            "Property bounds include accumulated roundoff",
        ] {
            assert!(text.contains(required), "missing correction: {required}");
        }
    }
}

#[test]
fn every_open_finding_has_a_disposition_and_evidence() {
    if let Some(text) = repository_text("docs/sverif/followups.md") {
        for finding in [
            "F2", "F9", "F10", "F11", "F12", "F13", "F14", "F15", "F16", "F17", "R1",
        ] {
            let line = text
                .lines()
                .find(|line| line.starts_with(&format!("| {finding} |")))
                .unwrap_or_else(|| panic!("missing finding {finding}"));
            assert!(line.contains("repaired"), "{line}");
            assert!(line.contains('`'), "missing evidence: {line}");
        }
    }
}

#[cfg(test)]
fn repository_text(path: &str) -> Option<String> {
    let root = std::env::current_dir().unwrap();
    if root.join("Cargo.toml.orig").is_file() {
        return None;
    }
    Some(std::fs::read_to_string(root.join(path)).unwrap())
}

#[test]
fn irfft_rejected_inputs_preserve_output() {
    use ricemath_xprec_fft::{ComplexDouble, Error, fft_scratch_len, irfft};
    let zero = ComplexDouble {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    };
    let marker = DoubleDouble::from(7.0);
    let mut out = [marker; 4];
    let mut scratch = vec![zero; fft_scratch_len(4).unwrap()];
    assert!(matches!(
        irfft(&[zero; 2], &mut out, &mut scratch),
        Err(Error::Length { name: "x", .. })
    ));
    assert_eq!(out, [marker; 4]);
    assert!(matches!(
        irfft(&[zero; 3], &mut out, &mut []),
        Err(Error::Length {
            name: "scratch",
            ..
        })
    ));
    assert_eq!(out, [marker; 4]);
    let mut spectrum = [zero; 3];
    spectrum[1].re = DoubleDouble::from(f64::NAN);
    assert!(matches!(
        irfft(&spectrum, &mut out, &mut scratch),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert_eq!(out, [marker; 4]);
    spectrum = [ComplexDouble {
        re: DoubleDouble::from(f64::MAX),
        im: DoubleDouble::ZERO,
    }; 3];
    assert!(matches!(
        irfft(&spectrum, &mut out, &mut scratch),
        Err(Error::Overflow { function: "irfft" })
    ));
    assert_eq!(out, [marker; 4]);
}

#[test]
fn binding_documents_name_the_public_api() {
    let Some(c_doc) = repository_text("docs/c-api.md") else {
        return;
    };
    let header = repository_text("capi/include/ricemath_xprec_fft.h").unwrap();
    for line in header.lines() {
        if let Some(rest) = line.strip_prefix("int32_t rm_xprecfft_") {
            let name = rest.split('(').next().unwrap();
            assert!(
                c_doc.contains(&format!("`{name}`")),
                "missing C name {name}"
            );
        }
    }
    let go_doc = repository_text("docs/go.md").unwrap();
    for name in [
        "Unit",
        "Fft",
        "FftU",
        "Rfft",
        "RfftU",
        "Irfft",
        "Convolve",
        "ConvolveU",
        "Czt",
        "CztU",
        "Deconvolve",
        "DeconvolveU",
        "FftScratchLen",
        "ConvolveScratchLen",
        "CztScratchLen",
        "DeconvolveScratchLen",
    ] {
        assert!(
            go_doc.contains(&format!("`{name}`")),
            "missing Go name {name}"
        );
    }
}

#[test]
fn guide_python_package_stages_the_platform_shared_library() {
    if repository_text("tools/check_guides.py").is_none() {
        return;
    }
    // Given mixed Cargo outputs, when guides stage Python, then only the platform library is used.
    let result = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import pathlib, runpy, tempfile
from unittest.mock import patch

guide = runpy.run_path('tools/check_guides.py')
stage = guide['python_env']
with tempfile.TemporaryDirectory() as folder:
    root = pathlib.Path(folder)
    release = root / 'target/release'
    release.mkdir(parents=True)
    source = root / 'python/pyrmathxprecfft'
    source.mkdir(parents=True)
    (source / '__init__.py').write_text('# isolated package\n')
    (release / 'libricemath_xprec_fft_capi.d').write_bytes(b'dependency metadata')
    (release / 'libricemath_xprec_fft_capi.a').write_bytes(b'static archive')
    for platform, library in [('linux', 'libricemath_xprec_fft_capi.so'),
                              ('darwin', 'libricemath_xprec_fft_capi.dylib'),
                              ('win32', 'ricemath_xprec_fft_capi.dll')]:
        (release / library).write_bytes(b'platform shared library')
        stage.__globals__['ROOT'] = root
        with patch.dict(stage.__globals__, run=lambda words: ''), patch('sys.platform', platform):
            env = stage(root / platform)
        package = pathlib.Path(env['PYTHONPATH']) / 'pyrmathxprecfft'
        assert (package / '__init__.py').is_file()
        staged = list((package / '_lib').iterdir())
        assert [path.name for path in staged] == [library], staged
        assert staged[0].read_bytes() == b'platform shared library'
"#,
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
