//! The `NuGet` workflow: pinned actions, tag-only publishing, no outside workflow, six platforms.

use std::fs;

#[cfg(test)]
fn workflow() -> String {
    fs::read_to_string(format!(
        "{}/.github/workflows/nuget.yml",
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
    assert!(text.contains("environment: nuget"));
    assert_eq!(text.matches("dotnet nuget push").count(), 1);
    assert!(text.contains("is not set in the environment nuget"));
    assert!(text.contains("already on NuGet"));
}

#[test]
fn all_six_platforms_are_built() {
    let text = workflow();
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
        "win-arm64",
    ] {
        assert!(text.contains(&format!("rid: {rid}")), "{rid}");
    }
}
