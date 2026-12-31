//! Each public export of `src/lib.rs` is named in the Functions section of `README.md`.
#![cfg(test)]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

#[cfg(test)]
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Names of the `pub use` lines of the library source.
#[cfg(test)]
fn exports(lib: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut in_use = false;
    let mut text = String::new();
    for line in lib.lines() {
        let t = line.trim();
        if t.starts_with("pub use ") {
            in_use = true;
            text.clear();
        }
        if in_use {
            text.push_str(t);
            text.push(' ');
            if t.ends_with(';') {
                in_use = false;
                let body = text.trim_start_matches("pub use ").trim_end_matches("; ");
                let list = body.rsplit_once("::").map_or(body, |(_, r)| r);
                for n in list
                    .trim_matches(|c| c == '{' || c == '}' || c == ' ')
                    .split(',')
                {
                    let n = n.trim();
                    if !n.is_empty() {
                        names.insert(n.to_string());
                    }
                }
            }
        }
    }
    names
}

/// Backtick names of the bullet lines of the Functions section.
#[cfg(test)]
fn documented(readme: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut inside = false;
    for line in readme.lines() {
        if line.starts_with("## ") {
            inside = line.trim() == "## Functions";
            continue;
        }
        if inside && line.starts_with("- ") {
            let head = line.split_once(':').map_or(line, |(h, _)| h);
            for (i, part) in head.split('`').enumerate() {
                if i % 2 == 1 && part.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    names.insert(part.to_string());
                }
            }
        }
    }
    names
}

#[cfg(test)]
fn compare(lib: &str, readme: &str) -> Vec<String> {
    let e = exports(lib);
    let d = documented(readme);
    let mut bad = Vec::new();
    for n in e.difference(&d) {
        bad.push(format!("export not named in README Functions: {n}"));
    }
    for n in d.difference(&e) {
        bad.push(format!("name in README Functions is not an export: {n}"));
    }
    bad
}

#[test]
fn readme_functions_names_each_export() {
    let (Ok(lib), Ok(readme)) = (
        fs::read_to_string(root().join("src/lib.rs")),
        fs::read_to_string(root().join("README.md")),
    ) else {
        return; // files absent in the unpacked package: nothing to compare
    };
    assert!(
        exports(&lib).len() > 20,
        "the export reader found too few names"
    );
    assert_eq!(compare(&lib, &readme), Vec::<String>::new());
}

#[test]
fn readme_without_czt_f32_line_fails_naming_it() {
    let (Ok(lib), Ok(readme)) = (
        fs::read_to_string(root().join("src/lib.rs")),
        fs::read_to_string(root().join("README.md")),
    ) else {
        return; // files absent in the unpacked package: nothing to compare
    };
    let cut: String = readme
        .lines()
        .filter(|l| !l.starts_with("- `czt_f32`"))
        .collect::<Vec<_>>()
        .join("\n");
    let bad = compare(&lib, &cut);
    assert!(bad.iter().any(|m| m.contains("czt_f32")), "got {bad:?}");
}
