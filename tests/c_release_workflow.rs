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

#[test]
fn matrix_has_windows_arm_and_the_levels() {
    let text = workflow();
    assert!(text.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert_eq!(text.matches("            level: baseline\n").count(), 6);
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let entry = format!("- target: {target}\n");
            let found = text.split("          - target: ").skip(1).any(|block| {
                block.starts_with(&format!("{target}\n"))
                    && block.contains(&format!("level: {level}\n"))
            });
            assert!(found, "{entry} {level}");
        }
    }
    assert!(text.contains("arm64"));
    assert!(!text.contains("matrix.vsarch"));
}

#[test]
fn level_flags_never_use_native_or_fma() {
    let text = workflow();
    let flags: Vec<&str> = text
        .lines()
        .filter(|l| l.trim().starts_with("rustflags:"))
        .collect();
    assert_eq!(flags.len(), 4);
    for line in flags {
        assert!(line.contains("-C target-cpu=x86-64-v"), "{line}");
        assert!(line.contains("-C target-feature=-fma"), "{line}");
    }
    assert!(!text.contains("target-cpu=native"));
}

#[test]
fn baseline_names_stay_and_ten_archives_are_checked() {
    let text = workflow();
    assert!(text.contains("-${TARGET}${SUFFIX}\""));
    assert!(text.contains("-eq 10"));
    assert!(text.contains("cmp target/replay/baseline.txt target/replay/level.txt"));
    assert!(text.contains("mkdir -p target/replay"));
}
