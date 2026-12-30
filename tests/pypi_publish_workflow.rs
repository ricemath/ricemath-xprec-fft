//! The wheels workflow: `PyPI` publishing only for a `py-v*` tag, and the 0.1.0 version.

use std::fs;
use std::process::Command;

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// The text of a joined file: the tool makes it at run time, so a fresh clone needs no earlier step.
#[cfg(test)]
fn joined(name: &str) -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn publish_job_runs_only_for_a_py_tag() {
    let text = read(".github/workflows/wheels.yml");
    assert!(text.contains("tags: ['py-v*']"));
    assert!(!text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("\n  publish:\n"));
    assert!(text.contains("needs: platform-wheels"));
    assert!(text.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(text.contains("environment: pypi"));
    assert!(text.contains("id-token: write"));
    assert!(text.contains("packages-dir: dist"));
    assert!(!text.contains("secrets."));
}

#[test]
fn version_is_0_1_0_and_the_crate_is_not_guarded() {
    let cargo = read("Cargo.toml");
    assert!(cargo.contains("version = \"0.1.0\""));
    assert!(!cargo.contains("publish = false"));
    assert!(cargo.contains("include = [\"/src/**\""));
    assert!(read("python/pyproject.toml").contains("version = \"0.1.0\""));
    assert!(joined("CHANGELOG.md").contains("## 0.1.0 - 2026-12-24"));
}
