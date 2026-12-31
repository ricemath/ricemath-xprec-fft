//! Public function comments state the number forms that exist.
#![cfg(test)]

use core::error::Error;
use std::collections::BTreeMap;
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
            eprintln!(
                "pass: repository file {} is absent in this package",
                path.display()
            );
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
fn source_files(directory: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut paths = Vec::new();
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!(
                "pass: source directory {} is absent in this package",
                directory.display()
            );
            return Ok(paths);
        }
        Err(error) => return Err(error),
    };
    for entry in entries {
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
            for line in text
                .lines()
                .filter(|line| line.trim_start().starts_with("///"))
            {
                let plain = line.replace('`', "").to_lowercase();
                assert!(
                    !plain.contains("crate has no f32 form"),
                    "{}: {line}",
                    path.display()
                );
            }
            for (name, docs) in function_comments(&text) {
                functions.insert(name, docs);
            }
        }
    }
    for (name, docs) in &functions {
        let form = format!("{name}_f32");
        if functions.contains_key(&form) {
            assert!(
                docs.contains(&form),
                "{name} must name {form} in its own comment"
            );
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
    assert!(
        docs.get("alpha")
            .is_some_and(|text| text.contains("alpha_f32"))
    );
    assert!(
        docs.get("beta")
            .is_some_and(|text| !text.contains("beta_f32"))
    );
    assert_eq!(docs.get("beta_f32").map(String::as_str), Some(""));
}

#[test]
fn scope_documents_name_available_forms_and_exclusions() -> TestResult {
    // Given the scope text, when checked against exports, then forms and exclusions agree.
    let root = repository_root()?;
    let Some(exports) = repository_text(&root.join("src/lib.rs"))? else {
        return Ok(());
    };
    for file in ["README.md", "PLAN.md"] {
        if let Some(text) = repository_text(&root.join(file))? {
            let limits = text
                .split("## Limits")
                .nth(1)
                .unwrap()
                .split("\n## ")
                .next()
                .unwrap();
            assert!(!limits.contains("No f32 form."));
            for form in ["czt_f32", "deconvolve_f32", "czt_ratio"] {
                assert!(exports.contains(form), "missing export {form}");
                assert!(limits.contains(form), "{file} must name {form}");
            }
            for excluded in [
                "No arbitrary precision",
                "no quad-double",
                "constants of `ricemath-expmath` are not used",
            ] {
                assert!(limits.contains(excluded), "{file} must keep {excluded}");
            }
        }
    }
    Ok(())
}

#[test]
fn crate_dependencies_and_source_limits_match_the_statement() -> TestResult {
    // Given the manifest and src/, when checked, then both dependencies and source limits hold.
    let root = repository_root()?;
    let manifest_path = if root.join("Cargo.toml.orig").is_file() {
        root.join("Cargo.toml.orig")
    } else {
        root.join("Cargo.toml")
    };
    let Some(manifest) = repository_text(&manifest_path)? else {
        return Ok(());
    };
    let dependencies = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap()
        .split('[')
        .next()
        .unwrap();
    let names: Vec<_> = dependencies
        .lines()
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim()))
        .collect();
    assert_eq!(names, ["libm", "num_core"]);
    assert!(dependencies.contains("package = \"ricemath-core\""));
    if let Some(text) = repository_text(&root.join("src/lib.rs"))? {
        assert!(text.contains("#![no_std]"));
        assert!(text.contains("#![forbid(unsafe_code)]"));
    }
    for path in source_files(&root.join("src"))? {
        if let Some(text) = repository_text(&path)? {
            let production = text.split("#[cfg(test)]").next().unwrap();
            for forbidden in ["Vec<", "vec!", "Box<", "alloc::", "unsafe {"] {
                assert!(
                    !production
                        .lines()
                        .filter(|line| !line.trim_start().starts_with("//"))
                        .any(|line| line.contains(forbidden)),
                    "{} contains {forbidden}",
                    path.display()
                );
            }
        }
    }
    Ok(())
}

#[test]
fn absent_repository_files_pass_with_a_message() -> TestResult {
    let missing = repository_root()?.join(format!(
        "docs/absent-number-form-docs-{}",
        std::process::id()
    ));
    assert!(repository_text(&missing)?.is_none());
    assert_eq!(source_files(&missing)?, Vec::<PathBuf>::new());
    Ok(())
}
