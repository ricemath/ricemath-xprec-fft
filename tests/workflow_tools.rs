//! Workflow checks: each `$LIB_` name is defined, each tool is installed by an earlier step.

use std::fs;
use std::path::Path;

/// Returns the workflow files, or none when the folder is absent (unpacked crate file).
#[cfg(test)]
fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder: skipped");
        return Vec::new();
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    out
}

/// Splits a workflow into jobs: the text of each block under `jobs:`.
#[cfg(test)]
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
        } else if in_jobs && !line.starts_with(' ') && !line.is_empty() {
            in_jobs = false;
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
            continue;
        }
        if in_jobs {
            if let Some(last) = out.last_mut() {
                last.1.push_str(line);
                last.1.push('\n');
            }
        }
    }
    out
}

/// Names of the form `LIB_X` that appear in a text.
#[cfg(test)]
fn lib_names(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if word_start && &bytes[i..i + 4] == b"LIB_" {
            let mut j = i + 4;
            while j < bytes.len() && (bytes[j].is_ascii_uppercase() || bytes[j] == b'_') {
                j += 1;
            }
            out.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// Lists the `$LIB_` names used but not defined as `NAME:` in the workflow.
#[cfg(test)]
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !text.contains(&format!("{n}:")))
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

#[test]
fn each_lib_name_is_defined() {
    for (name, text) in workflows() {
        let bad = undefined_lib_names(&text);
        assert!(bad.is_empty(), "{name}: undefined {bad:?}");
    }
}

#[test]
fn an_undefined_lib_name_is_found() {
    let bad = undefined_lib_names("env:\n  LIB_A: 1\nrun: echo \"$LIB_A $LIB_B\"\n");
    assert_eq!(bad, vec!["LIB_B".to_string()]);
}

#[cfg(test)]
fn first_pos(job: &str, word: &str) -> Option<usize> {
    job.lines()
        .scan(0, |pos, l| {
            let p = *pos;
            *pos += l.len() + 1;
            Some((p, l))
        })
        .find(|(_, l)| {
            let t = l.trim_start();
            !t.starts_with('#')
                && !t.starts_with("- name:")
                && !t.contains(" install ")
                && l.split_whitespace().any(|w| w == word)
        })
        .map(|(p, _)| p)
}

#[test]
fn each_tool_is_installed_before_use() {
    for (name, text) in workflows() {
        for (job, body) in jobs(&text) {
            if let Some(use_at) = first_pos(&body, "cpanm") {
                let before = &body[..use_at];
                assert!(
                    before.contains("install -y cpanminus"),
                    "{name}/{job}: cpanm not installed"
                );
                assert!(before.contains("PERL5LIB="), "{name}/{job}: no PERL5LIB");
                assert!(before.contains("GITHUB_ENV"), "{name}/{job}: no GITHUB_ENV");
            }
            if let Some(use_at) = first_pos(&body, "pytest") {
                let before = &body[..use_at];
                assert!(
                    before.contains("pip install") || before.contains("pytest"),
                    "{name}/{job}: pytest not installed"
                );
            }
            for tool in ["javac", "java", "mvn"] {
                if let Some(use_at) = first_pos(&body, tool) {
                    assert!(
                        body[..use_at].contains("actions/setup-java@"),
                        "{name}/{job}: {tool} without setup-java"
                    );
                }
            }
        }
    }
}
