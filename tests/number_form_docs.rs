//! Public function comments state the number forms that exist.
#![cfg(test)]

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

type TestResult = Result<(), Box<dyn Error>>;

#[cfg(test)]
fn repository_root() -> Result<PathBuf, std::env::VarError> {
    std::env::var("CARGO_MANIFEST_DIR").map(PathBuf::from)
}

#[cfg(test)]
fn repository_text(path: &Path) -> Result<Option<String>, std::io::Error> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("pass: repository file {} is absent in this package", path.display());
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
fn source_files(directory: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            paths.extend(source_files(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

#[cfg(test)]
fn function_comments(text: &str) -> Vec<(String, String)> {
    let mut comments = Vec::new();
    let mut docs = String::new();
    for line in text.lines().map(str::trim) {
        if let Some(comment) = line.strip_prefix("///") {
            docs.push_str(comment);
            docs.push('\n');
            continue;
        }
        if line.starts_with("#[") {
            continue;
        }
        if let Some(signature) = line
            .strip_prefix("pub fn ")
            .or_else(|| line.strip_prefix("pub const fn "))
        {
            let name: String = signature
                .chars()
                .take_while(|character| character.is_alphanumeric() || *character == '_')
                .collect();
            comments.push((name, docs.clone()));
        }
        docs.clear();
    }
    comments
}

#[test]
fn public_function_comments_state_their_f32_rule() -> TestResult {
    // Given src/, when comments are read, then each function states its own f32 rule.
    let root = repository_root()?;
    let mut functions = BTreeMap::new();
    for path in source_files(&root.join("src"))? {
        if let Some(text) = repository_text(&path)? {
            for line in text.lines().filter(|line| line.trim_start().starts_with("///")) {
                let plain = line.replace('`', "").to_lowercase();
                assert!(!plain.contains("crate has no f32 form"), "{}: {line}", path.display());
            }
            for (name, docs) in function_comments(&text) {
                functions.insert(name, docs);
            }
        }
    }
    for (name, docs) in &functions {
        let form = format!("{name}_f32");
        if functions.contains_key(&form) {
            assert!(docs.contains(&form), "{name} must name {form} in its own comment");
        }
    }
    for module in ["double", "turn", "fourier", "products", "unfold"] {
        if let Some(text) = repository_text(&root.join(format!("src/{module}.rs")))? {
            for (name, docs) in function_comments(&text) {
                assert!(
                    docs.contains(&format!("{name}_f32")) || docs.contains("No _f32 form:"),
                    "{module}::{name} must state its f32 rule"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn comment_parser_keeps_each_functions_own_docs() {
    let functions = function_comments(
        "/// Names alpha_f32.\n#[must_use]\npub fn alpha() {}\n\
         /// No form here.\npub const fn beta() {}\npub fn beta_f32() {}",
    );
    let docs: BTreeMap<_, _> = functions.into_iter().collect();
    assert!(docs.get("alpha").is_some_and(|text| text.contains("alpha_f32")));
    assert!(docs.get("beta").is_some_and(|text| !text.contains("beta_f32")));
    assert_eq!(docs.get("beta_f32").map(String::as_str), Some(""));
}
