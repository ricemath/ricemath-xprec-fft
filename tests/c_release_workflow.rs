//! The C archive workflow: pinned actions, current runners, names of this library, tag-only publishing.

use std::fs;

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[cfg(test)]
fn workflow() -> String {
    read(".github/workflows/c-release.yml")
}

#[test]
fn each_action_has_a_full_commit_id() {
    let text = workflow();
    let mut count = 0;
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("- uses: ") {
            let (_, id) = rest.split_once('@').unwrap();
            let id = id.split_whitespace().next().unwrap();
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{line}"
            );
            count += 1;
        }
    }
    assert!(count >= 4);
    assert!(!text.contains("uses: ricemath/"));
}

#[test]
fn no_runner_is_retired() {
    let text = workflow();
    for old in [
        "macos-13",
        "macos-14",
        "macos-12",
        "ubuntu-20.04",
        "windows-2019",
    ] {
        assert!(!text.contains(old), "{old}");
    }
}

#[test]
fn only_a_tag_publishes() {
    let text = workflow();
    assert!(text.contains("tags: ['v*', 'c-v*']"));
    assert!(text.contains("workflow_dispatch"));
    assert!(text.contains("github.event_name == 'push'"));
    assert!(text.contains("refs/tags/v"));
    assert!(text.contains("refs/tags/c-v"));
    assert_eq!(text.matches("gh release create").count(), 1);
}

#[test]
fn names_are_those_of_cargo_toml() {
    let text = workflow();
    assert!(read("Cargo.toml").contains("name = \"ricemath-xprec-fft\""));
    let capi = read("capi/Cargo.toml");
    assert!(capi.contains("name = \"ricemath-xprec-fft-capi\""));
    assert!(capi.contains("name = \"ricemath_xprec_fft_capi\""));
    assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-xprec-fft-capi"));
    assert!(text.contains("LIB_CAPI_FILE: ricemath_xprec_fft_capi"));
    assert!(text.contains("LIB_HEADER: ricemath_xprec_fft.h"));
    assert!(!text.contains("roots"));
    assert!(read("capi/include/ricemath_xprec_fft.h").contains("rm_xprecfft_fft"));
}
