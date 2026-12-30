//! The GitHub check: `ci.yml` runs `tools/gate.sh` in the shared gate image, and `gate-setup.sh`
//! fetches the crates of every tracked `Cargo.lock`.
//! The crate package holds no `.github/` folder: the tests return early there, as the
//! workflow tests of this folder are not packaged (see `include` in Cargo.toml).

use std::fs;
use std::path::Path;

fn read(path: &str) -> Option<String> {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    if !Path::new(&full).exists() {
        return None;
    }
    Some(fs::read_to_string(full).unwrap())
}

#[test]
fn ci_workflow_is_named_gate_and_runs_on_the_push_and_tag_rules() {
    let Some(text) = read(".github/workflows/ci.yml") else {
        return;
    };
    assert!(text.starts_with("name: gate\n"));
    assert!(text.contains("branches: [main, 'dev-*', 'release/**']"));
    assert!(text.contains("tags: ['**']"));
    assert!(text.contains("  pull_request:\n"));
}

#[test]
fn ci_job_runs_the_gate_in_the_pinned_image() {
    let Some(text) = read(".github/workflows/ci.yml") else {
        return;
    };
    assert!(text.contains(
        "image: ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed"
    ));
    assert!(text.contains("run: tools/gate.sh"));
    assert!(text.contains("run: bash .github/workflows/gate-setup.sh"));
}

#[test]
fn gate_setup_fetches_every_tracked_cargo_lock() {
    let Some(text) = read(".github/workflows/gate-setup.sh") else {
        return;
    };
    assert!(text.starts_with("#!/usr/bin/env bash\n"));
    assert!(text.contains("git ls-files '*Cargo.lock'"));
    assert!(text.contains("cargo fetch --locked --manifest-path \"$folder/Cargo.toml\""));
}
