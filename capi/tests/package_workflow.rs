//! The test workflow runs the core crate from the unpacked package on each kind of system.

#[cfg(test)]
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text.find(&format!("\n  {name}:\n")).unwrap();
    let rest = &text[start + 1..];
    let end = rest[3..]
        .find("\n  ")
        .and_then(|_| {
            rest.lines()
                .skip(1)
                .position(|l| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
        })
        .map_or(rest.len(), |n| {
            rest.lines().take(n + 1).map(|l| l.len() + 1).sum()
        });
    &rest[..end]
}

#[cfg(test)]
fn workflow() -> String {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../.github/workflows");
    std::fs::read_to_string(format!("{root}/platform-tests.yml")).unwrap()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("unpacked"), "{name}");
        assert!(body.contains("package-test"), "{name}");
    }
    assert!(!job(&text, "emulated").contains("-p \"$CRATE_NAME\""));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn the_windows_path_goes_through_cygpath() {
    let text = workflow();
    assert!(job(&text, "native").contains("cygpath -u"));
}

#[test]
fn emulated_job_has_a_cross_config_with_the_native_runner_for_two_targets() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../.github");
    let cross = std::fs::read_to_string(format!("{root}/cross.toml")).unwrap();
    let text = workflow();
    let body = job(&text, "emulated");
    assert!(body.contains("CROSS_CONFIG"));
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = cross.find(&format!("[target.{target}]")).unwrap();
        assert!(
            cross[at..]
                .lines()
                .nth(1)
                .unwrap()
                .contains("runner = \"native\"")
        );
    }
}
