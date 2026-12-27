//! The Python page: it gives the `PyPI` install line first, has no unpublished-package sentence,
//! and copies the licence file before the source build needs it.

use std::fs;

/// Return the page text, or None when the packaged crate has no `python/` folder.
#[cfg(test)]
fn read_page() -> Option<String> {
    fs::read_to_string(format!("{}/python/README.md", env!("CARGO_MANIFEST_DIR"))).ok()
}

/// Return the faults of the Python page text.
#[cfg(test)]
fn page_faults(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let install = text.find("\npip install pyrmathxprecfft\n");
    let source = text.find("### Build from the source");
    match (install, source) {
        (Some(i), Some(s)) if i < s => {}
        _ => out.push("missing: pip install pyrmathxprecfft before the source build".to_string()),
    }
    let lower = text.to_lowercase();
    if lower.contains("not published") || lower.contains("nothing is published") {
        out.push("says the package is not published".to_string());
    }
    if let Some(s) = source {
        let build = &text[s..];
        let copy = build.find("cp LICENSE-MIT");
        let wheel = build.find("python3 -m pip wheel");
        match (copy, wheel) {
            (Some(c), Some(w)) if c < w => {}
            _ => {
                out.push(
                    "source build does not copy LICENSE-MIT before the wheel step".to_string(),
                );
            }
        }
    } else {
        out.push("missing: source build part".to_string());
    }
    out
}

/// A small page with the required parts, used by the failure checks.
#[cfg(test)]
fn page_fixture() -> String {
    String::from(
        "## Install\n\n```sh\npip install pyrmathxprecfft\n```\n\n### Build from the source\n\n\
         ```sh\ncp LICENSE-MIT LICENSE-APACHE NOTICE python/\npython3 -m pip wheel ./python\n```\n",
    )
}

#[test]
fn page_has_pypi_install_line_first_and_no_unpublished_sentence() {
    // The package test (tools/gate.sh) unpacks the crate without `python/`: skip there.
    let Some(text) = read_page() else {
        return;
    };
    let faults = page_faults(&text);
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn page_check_fails_when_install_line_is_missing() {
    let text = page_fixture().replace("\npip install pyrmathxprecfft\n", "\n");
    let faults = page_faults(&text);
    assert!(
        faults
            .iter()
            .any(|f| f.contains("pip install pyrmathxprecfft")),
        "{faults:?}"
    );
}

#[test]
fn page_check_fails_when_unpublished_sentence_returns() {
    let text = format!("{}\nThe package is not published.\n", page_fixture());
    let faults = page_faults(&text);
    assert!(
        faults.iter().any(|f| f.contains("not published")),
        "{faults:?}"
    );
}
