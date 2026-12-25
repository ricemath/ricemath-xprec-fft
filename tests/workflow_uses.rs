//! Every workflow calls files of this repository or actions pinned to a full commit id.

use std::fs;

#[cfg(test)]
fn uses_values(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches("- ").trim();
        if let Some(rest) = line.strip_prefix("uses:") {
            out.push(rest.split_whitespace().next().unwrap_or("").to_string());
        }
    }
    out
}

#[cfg(test)]
fn check(name: &str, text: &str) -> usize {
    let values = uses_values(text);
    for value in &values {
        assert!(
            !value.to_ascii_lowercase().contains("ricemath"),
            "{name}: {value}"
        );
        if value.starts_with("./") {
            continue;
        }
        let (_, id) = value.split_once('@').unwrap_or(("", ""));
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{name}: {value}"
        );
    }
    values.len()
}

#[test]
fn every_uses_line_is_local_or_pinned() {
    let dir = format!("{}/.github/workflows", env!("CARGO_MANIFEST_DIR"));
    let mut files = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path).unwrap();
            check(&path.display().to_string(), &text);
            files += 1;
        }
    }
    assert!(files >= 10);
}

#[test]
fn callers_use_the_files_of_this_repository() {
    let root = env!("CARGO_MANIFEST_DIR");
    let wheels = fs::read_to_string(format!("{root}/.github/workflows/wheels.yml")).unwrap();
    let release = fs::read_to_string(format!("{root}/.github/workflows/release-ci.yml")).unwrap();
    assert!(wheels.contains("uses: ./.github/workflows/platform-wheels.yml\n"));
    assert!(release.contains("uses: ./.github/workflows/platform-tests.yml\n"));
    assert!(wheels.contains("package-kind: ctypes"));
}

#[test]
fn a_uses_line_without_a_full_commit_id_fails() {
    let bad = std::panic::catch_unwind(|| check("bad", "- uses: actions/checkout@v4\n"));
    assert!(bad.is_err());
    let beams = "x:\n  uses: ricemath/other/.github/workflows/a.yml@cf8d8115f098bbce09c3b430c688cb653932723a\n";
    assert!(std::panic::catch_unwind(|| check("bad", beams)).is_err());
    assert_eq!(check("ok", "uses: ./.github/workflows/a.yml\n"), 1);
}
