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
        assert!(text.contains("tests/sverif_repairs.rs::double_parts_example_reads_both_parts_and_finiteness"));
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
        for finding in ["F2", "F9", "F10", "F11", "F12", "F13", "F14", "F15", "F16", "F17"] {
            let line = text.lines().find(|line| line.starts_with(&format!("| {finding} |")))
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
