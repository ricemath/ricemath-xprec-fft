//! The Maven workflow: pinned actions, tag-only publishing, no outside workflow.

use std::fs;

#[cfg(test)]
fn workflow() -> String {
    fs::read_to_string(format!(
        "{}/.github/workflows/maven.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn each_action_has_a_full_commit_id() {
    let text = workflow();
    let mut count = 0;
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("- uses: ") {
            let (_, id) = rest.split_once('@').unwrap();
            let id = id.split_whitespace().next().unwrap();
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{line}"
            );
            count += 1;
        }
    }
    assert!(count >= 6);
    assert!(!text.contains("uses: ricemath/"));
}

#[test]
fn only_a_tag_publishes() {
    let text = workflow();
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch"));
    assert!(text.contains("github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"));
    assert!(text.contains("environment: maven-central"));
    assert_eq!(text.matches("-Prelease deploy").count(), 1);
}

#[test]
fn pom_has_the_version_of_cargo_toml() {
    let root = env!("CARGO_MANIFEST_DIR");
    let pom = fs::read_to_string(format!("{root}/java/pom.xml")).unwrap();
    assert!(pom.contains(&format!("<version>{}</version>", env!("CARGO_PKG_VERSION"))));
    for field in [
        "<groupId>com.ricemath</groupId>",
        "<url>https://ricemath.com</url>",
        "<scm>",
        "<developers>",
    ] {
        assert!(pom.contains(field), "{field}");
    }
}
