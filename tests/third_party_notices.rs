//! The compiled packages carry the licence texts: NOTICE has the texts of the compiled crates,
//! the Go and wheel copies equal the root files, and the npm package and the C archive list NOTICE.

use std::fs;

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn notice_has_the_licence_text_of_each_compiled_crate() {
    let notice = read("NOTICE");
    assert!(notice.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
    assert!(notice.contains("Permission is hereby granted, free of charge"));
}

#[test]
fn go_notice_equals_the_root_notice() {
    assert_eq!(read("go/NOTICE"), read("NOTICE"));
}

#[test]
fn wheel_licence_copies_are_made_by_the_gate_and_the_wheel_jobs() {
    let gate = read("tools/gate.sh");
    assert!(
        gate.contains(
            "cp LICENSE-MIT LICENSE-APACHE NOTICE target/python-package/pyrmathxprecfft/"
        )
    );
    assert!(gate.contains("python3 -I tools/third_party_notices.py --check"));
    // wheels.yml has no licence copy step; platform-wheels.yml copies the licences in each job.
    let text = read(".github/workflows/platform-wheels.yml");
    assert!(text.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
    assert!(!text.contains("cp LICENSE-MIT LICENSE-APACHE python/"));
    let ignore = read(".gitignore");
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert!(ignore.contains(&format!("/python/{name}\n")), "{name}");
    }
}

#[test]
fn npm_package_and_c_archive_carry_notice() {
    assert!(read("wasm/js/package.json").contains("\"NOTICE\""));
    assert!(read("wasm/build-npm.sh").contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
    assert!(
        read(".github/workflows/c-release.yml").contains("cp LICENSE-MIT LICENSE-APACHE NOTICE")
    );
}
