//! The final names and fields of the Go module and the Ada package: the module path, the package
//! name, the Ada crate name, its website and its licences. A folder that is not in the package
//! (go/, ada/) gives a message and a pass, because the gate also runs this file from the crate.

use std::fs;
use std::path::Path;

#[cfg(test)]
fn root() -> Option<String> {
    let root = env!("CARGO_MANIFEST_DIR");
    for folder in ["go", "ada"] {
        if !Path::new(&format!("{root}/{folder}")).is_dir() {
            eprintln!("go_ada_names: folder {folder}/ is not in this copy; check skipped");
            return None;
        }
    }
    Some(root.to_string())
}

#[cfg(test)]
fn read(root: &str, path: &str) -> String {
    fs::read_to_string(format!("{root}/{path}")).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn go_module_path_and_package_comment_are_final() {
    let Some(root) = root() else { return };
    let gomod = read(&root, "go/go.mod");
    assert!(
        gomod.starts_with("module ricemath.com/xprec-fft\n"),
        "go/go.mod"
    );
    let doc = read(&root, "go/doc.go");
    assert!(
        doc.contains("\npackage xprecfft\n"),
        "go/doc.go: package name"
    );
    assert!(
        doc.contains("// Package xprecfft calculates"),
        "go/doc.go: package comment"
    );
    assert!(doc.contains("xprecfft.Unit(1, 4)"), "go/doc.go: example");
    assert!(doc.contains("docs/go.md"), "go/doc.go: list of functions");
    assert!(
        doc.contains("ricemath.com/xprec-fft"),
        "go/doc.go: module path"
    );
    let readme = read(&root, "go/README.md");
    assert!(readme.contains("`xprecfft`"), "go/README.md: package name");
}

#[test]
fn ada_package_fields_are_final() {
    let Some(root) = root() else { return };
    let alire = read(&root, "ada/alire.toml");
    for line in [
        "name = \"ricemath_xprec_fft\"",
        "authors = [\"Kevin J. Rice\"]",
        "licenses = \"MIT OR Apache-2.0\"",
        "website = \"https://ricemath.com/xprecfft\"",
    ] {
        assert!(alire.lines().any(|l| l == line), "ada/alire.toml: {line}");
    }
}
