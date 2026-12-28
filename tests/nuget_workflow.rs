//! The `NuGet` workflow: pinned actions, no publish step, no key, five platforms.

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
    assert!(count >= 5);
    assert!(!text.contains("uses: ricemath/"));
}

#[test]
fn artifact_is_uploaded_and_nothing_is_published() {
    let text = workflow();
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("path: target/csharp/pkg/*.nupkg"));
    assert!(text.contains("run: bash csharp/pack.sh target/csharp/native"));
    assert!(!text.contains("nuget push"));
    assert!(!text.contains("secrets."));
    assert!(!text.contains("API_KEY"));
    assert!(!text.contains("environment:"));
}

#[test]
fn all_five_platforms_are_built() {
    let text = workflow();
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(text.contains(&format!("rid: {rid}")), "{rid}");
    }
}

#[test]
fn gate_runs_the_pack_script() {
    let gate = fs::read_to_string(format!("{}/tools/gate.sh", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(gate.lines().any(|l| l.trim() == "bash csharp/pack.sh"));
}
