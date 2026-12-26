//! The user-page check passes on the repository and fails for a page without the footer.

use std::fs;
use std::path::Path;
use std::process::Command;

#[cfg(test)]
fn run(root: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_pages.py"))
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn repository_pages_pass() {
    let (ok, text) = run(Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(ok, "{text}");
    assert!(text.contains("user pages: ok"), "{text}");
}

#[test]
fn page_without_footer_fails_and_is_named() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tmp = std::env::temp_dir().join(format!("check_pages_{}", std::process::id()));
    fs::create_dir_all(tmp.join("tools")).unwrap();
    fs::copy(
        root.join("tools/check_pages.py"),
        tmp.join("tools/check_pages.py"),
    )
    .unwrap();
    fs::write(tmp.join("README.md"), "# Title\n\n## Release notes\n").unwrap();
    let (ok, text) = run(&tmp);
    assert!(!ok, "{text}");
    assert!(
        text.contains("README.md: missing: justanyone.com"),
        "{text}"
    );
    assert!(
        text.contains("README.md: missing: <!-- user-page -->"),
        "{text}"
    );
    fs::remove_dir_all(&tmp).unwrap();
}
