//! Tests of `tools/parts.py`: two tasks add their own files, and the joined files hold both.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A small tree with the tool; `None` in a package without tools/ or on a computer without Python.
#[cfg(test)]
fn tree(name: &str, files: &[(&str, &str)]) -> Option<PathBuf> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/parts.py");
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists();
    assert!(tool.is_file() || !repository, "tools/parts.py is missing");
    let python = Command::new("python3").arg("--version").output();
    if std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1") {
        assert!(tool.is_file(), "tools/parts.py is missing");
        assert!(python.is_ok(), "MISSING TOOL: python3");
    }
    if !tool.is_file() || python.is_err() {
        return None;
    }
    let root = std::env::temp_dir().join(format!("rm_parts_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(tool, root.join("tools/parts.py")).unwrap();
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    Some(root)
}

#[cfg(test)]
fn run(root: &Path, words: &[&str]) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/parts.py"))
        .args(words)
        .env_remove("RICEMATH_RELEASE")
        .env_remove("GITHUB_REF")
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

#[test]
fn joins_the_files_of_two_tasks() {
    let files = [
        ("A.d/_frame.md", "# A\n\n<!-- parts -->\n\nend\n"),
        ("A.d/one.md", "- one\n"),
        ("A.d/two.md", "- two\n"),
        ("w.d/_frame.toml", "# works\n"),
        ("w.d/one.k.toml", "[k]\nyear = 1\n"),
        ("w.d/two.k.toml", "[k]\nyear = 1\n"),
        ("b.d/_frame.txt", "# counts\nsrc/a.rs 1\nsrc/b.rs 1\n"),
        ("b.d/one.txt", "-src/a.rs\nsrc/c.rs 2\n"),
    ];
    let Some(root) = tree("join", &files) else {
        return;
    };
    assert!(run(&root, &["--check"]).0);
    assert!(run(&root, &["--write"]).0);
    let text = |name: &str| fs::read_to_string(root.join(name)).unwrap();
    assert_eq!(text("A.md"), "# A\n\n- one\n- two\n\nend\n");
    assert_eq!(text("w.toml"), "# works\n\n[k]\nyear = 1\n");
    assert_eq!(text("b.txt"), "# counts\nsrc/b.rs 1\nsrc/c.rs 2\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn refuses_a_wrong_name_and_a_merge_conflict() {
    let files = [
        ("A.d/_frame.md", "<!-- parts -->\n"),
        ("A.d/One Two.md", "- one\n"),
        ("A.d/two.md", "<<<<<<< x\n"),
    ];
    let Some(root) = tree("bad", &files) else {
        return;
    };
    let (ok, text) = run(&root, &["--check"]);
    assert!(!ok && text.contains("One Two.md: the name") && text.contains("two.md: empty"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn refuses_a_joined_file_in_git() {
    let files = [
        ("A.d/_frame.md", "<!-- parts -->\n"),
        ("A.md", "old\n"),
        (".gitignore", "/A.md\n"),
    ];
    let Some(root) = tree("git", &files) else {
        return;
    };
    for words in [&["init", "-q"][..], &["add", "-f", "A.md"]] {
        let git = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(words)
            .status();
        assert!(git.unwrap().success());
    }
    let (ok, text) = run(&root, &["--check"]);
    assert!(!ok && text.contains("A.md: no task commits it"), "{text}");
    fs::remove_dir_all(root).unwrap();
}
