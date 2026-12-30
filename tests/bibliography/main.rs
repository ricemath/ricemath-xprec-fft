//! `tools/bibliography.py --check` against small sample trees: each failure and the good case.
//!
//! Given/When/Then of the row: a sample tree is built (Given), the tool runs (When), and its exit
//! status and its words are checked (Then).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "/// Adds.\npub fn alpha() {}\n\n/// Subtracts.\npub fn beta() {}\n";
const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"Doe, J.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = []\n\n[\"beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"algorithm\" }]\n";
const METHODS: &str = "# M\n\n## alpha\n\n**Definition.** The sum.\n\n## beta\n\nText.\n";

#[cfg(test)]
fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[cfg(test)]
fn run(root: &Path, flag: &str) -> (bool, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.success(), text)
}

/// Builds the good sample and writes its generated files.
#[cfg(test)]
fn sample(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bibliography-{name}-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    put(&root, "src/lib.rs", LIB);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCS);
    put(&root, "docs/methods/m.md", METHODS);
    put(
        &root,
        "docs/missing-citations.txt",
        "beta\tno work was read\n",
    );
    put(&root, "docs/bibliography/first-gaps.txt", "beta\n");
    let (ok, text) = run(&root, "--write");
    assert!(ok, "{text}");
    root
}

#[cfg(test)]
fn fails_with(root: &Path, words: &[&str]) {
    let (ok, text) = run(root, "--check");
    assert!(!ok, "the check should fail: {text}");
    for word in words {
        assert!(text.contains(word), "missing {word:?} in {text}");
    }
}

#[test]
fn the_good_sample_passes() {
    let root = sample("good");
    let (ok, text) = run(&root, "--check");
    assert!(ok, "{text}");
}

#[test]
fn a_new_public_function_with_no_entry_fails_and_is_named() {
    let root = sample("noentry");
    put(
        &root,
        "src/lib.rs",
        &format!("{LIB}\n/// New.\npub fn gamma() {{}}\n"),
    );
    fails_with(&root, &["gamma", "no entry"]);
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() {
    let root = sample("notlisted");
    put(&root, "docs/missing-citations.txt", "");
    fails_with(&root, &["beta", "not complete"]);
}

#[test]
fn a_gap_name_not_in_first_gaps_fails() {
    let root = sample("notfirst");
    put(&root, "docs/bibliography/first-gaps.txt", "");
    fails_with(&root, &["beta", "first-gaps.txt"]);
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    let root = sample("completelisted");
    put(&root, "docs/missing-citations.txt", "beta\tx\nalpha\tx\n");
    put(&root, "docs/bibliography/first-gaps.txt", "beta\nalpha\n");
    fails_with(&root, &["alpha", "complete"]);
}

#[test]
fn a_ref_that_was_read_with_a_locator_makes_a_function_complete() {
    let root = sample("readref");
    let funcs = FUNCS.replace(
        "locator = \"missing\", read = \"none\"",
        "locator = \"p. 3\", read = \"direct\"",
    );
    put(&root, "docs/bibliography/functions.toml", &funcs);
    fails_with(&root, &["beta", "complete"]);
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    let root = sample("nosrc");
    put(&root, "docs/missing-citations.txt", "beta\tx\nzeta\tx\n");
    put(&root, "docs/bibliography/first-gaps.txt", "beta\nzeta\n");
    fails_with(&root, &["zeta", "does not exist"]);
}

#[test]
fn a_ref_that_names_no_work_fails() {
    let root = sample("nowork");
    put(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("w1", "w9"),
    );
    fails_with(&root, &["beta", "w9"]);
}

#[test]
fn a_via_ref_without_via_and_a_direct_ref_without_locator_fail() {
    let root = sample("viadirect");
    let via = FUNCS.replace("read = \"none\"", "read = \"via\"");
    put(&root, "docs/bibliography/functions.toml", &via);
    fails_with(&root, &["via", "locator"]);
    let direct = FUNCS.replace("read = \"none\"", "read = \"direct\"");
    put(&root, "docs/bibliography/functions.toml", &direct);
    fails_with(&root, &["direct", "locator"]);
}

#[test]
fn a_missing_heading_fails() {
    let root = sample("noheading");
    put(
        &root,
        "docs/methods/m.md",
        "# M\n\n## alpha\n\n**Definition.** x\n",
    );
    fails_with(&root, &["beta", "method section"]);
}

#[test]
fn a_generated_file_that_differs_fails_and_write_repairs_it() {
    let root = sample("stale");
    let lib = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    assert!(lib.contains("- Status: "));
    put(&root, "src/lib.rs", &lib.replace("- Status: ", "- State: "));
    fails_with(&root, &["lib.rs", "--write"]);
    let (ok, text) = run(&root, "--write");
    assert!(ok, "{text}");
    let (ok, text) = run(&root, "--check");
    assert!(ok, "{text}");
}

#[test]
fn check_writes_the_two_files_that_are_not_in_git_and_does_not_compare_them() {
    let root = sample("made");
    put(&root, "docs/pages/bibliography.md", "old\n");
    put(&root, "docs/bibliography/works.bib", "old\n");
    let (ok, text) = run(&root, "--check");
    assert!(ok, "{text}");
    for name in ["docs/pages/bibliography.md", "docs/bibliography/works.bib"] {
        assert_ne!(fs::read_to_string(root.join(name)).unwrap(), "old\n");
    }
}

#[test]
fn a_rustdoc_references_part_is_written_and_stable() {
    let root = sample("rustdoc");
    let first = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    assert!(first.contains("/// # References"));
    let (ok, text) = run(&root, "--write");
    assert!(ok, "{text}");
    assert_eq!(first, fs::read_to_string(root.join("src/lib.rs")).unwrap());
}

#[test]
fn a_spec_citation_may_not_say_more_than_the_register() {
    let root = sample("spec");
    let spec = "citations:\n  - {\"source\": \"x\", \"locator\": \"p. 1\", \"read\": \"direct\", \"work\": \"w1\"}\n";
    put(&root, "spec/a.yaml", spec);
    fails_with(&root, &["a.yaml", "w1"]);
}

#[test]
fn a_same_as_entry_follows_its_plain_function() {
    let root = sample("sameas");
    put(
        &root,
        "src/lib.rs",
        &format!("{LIB}\n/// Bulk.\npub fn beta_u() {{}}\n"),
    );
    let funcs = format!("{FUNCS}\n[\"beta_u\"]\nkind = \"same-as\"\nof = \"beta\"\n");
    put(&root, "docs/bibliography/functions.toml", &funcs);
    fails_with(&root, &["beta_u", "not complete"]);
}
