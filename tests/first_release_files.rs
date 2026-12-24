//! The first-release files: workflows are pinned and keep no secret, each registry has its own tag,
//! and the Go module has its licence files and its path.

use std::fs;

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[cfg(test)]
const FILES: [&str; 3] = [
    ".github/workflows/release.yml",
    ".github/workflows/npm.yml",
    ".github/workflows/cpan.yml",
];

#[test]
fn workflows_pin_each_action_and_keep_no_secret() {
    for file in FILES {
        let text = read(file);
        assert!(!text.contains("secrets."), "{file}");
        assert!(!text.contains("NPM_TOKEN"), "{file}");
        let mut count = 0;
        for line in text.lines() {
            if let Some(rest) = line.trim().strip_prefix("- uses: ") {
                let (_, id) = rest.split_once('@').unwrap();
                let id = id.split_whitespace().next().unwrap();
                assert!(
                    id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                    "{file}: {line}"
                );
                count += 1;
            }
        }
        assert!(count >= 2, "{file}");
    }
}

#[test]
fn workflows_parse_as_yaml_shape() {
    for file in FILES {
        let text = read(file);
        assert!(!text.contains('\t'), "{file}");
        assert!(text.contains("\non:\n"), "{file}");
        assert!(text.contains("\njobs:\n"), "{file}");
        assert!(text.contains("workflow_dispatch:"), "{file}");
    }
}

#[test]
fn each_registry_publishes_only_for_its_own_tag() {
    let release = read(".github/workflows/release.yml");
    assert!(release.contains("tags: [\"v*\"]"));
    assert!(release.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(release.contains("id-token: write"));
    assert!(release.contains("LIB_CRATE_INDEX_PATH: ri/ce/ricemath-xprec-fft"));
    assert!(read("Cargo.toml").contains("name = \"ricemath-xprec-fft\""));

    let npm = read(".github/workflows/npm.yml");
    assert!(npm.contains("tags: ['npm-v*']"));
    assert!(npm.contains("startsWith(github.ref_name, 'npm-v')"));
    assert!(npm.contains("--dry-run"));
    assert_eq!(npm.matches("npm publish --provenance").count(), 1);
    assert!(read("wasm/js/package.json").contains("\"name\": \"@ricemath/xprec-fft\""));
    assert!(read("wasm/build-npm.sh").contains("wasm32-unknown-unknown"));
    assert!(read("wasm/js/test/package.mjs").contains("npm"));

    let cpan = read(".github/workflows/cpan.yml");
    assert!(cpan.contains("tags: [\"perl-v*\"]"));
    assert!(cpan.contains("refs/tags/perl-v"));
    assert!(!cpan.contains("cpan-upload -u"));
    assert!(read("perl/Makefile.PL").contains("Math::RiceMath::XprecFft"));
}

#[test]
fn go_has_licence_files_equal_to_the_root_and_its_path() {
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert_eq!(read(&format!("go/{name}")), read(name), "{name}");
    }
    assert!(read("go/go.mod").starts_with("module ricemath.com/xprec-fft\n"));
    assert_ne!(read("go/CHANGELOG.md"), "");
    assert_ne!(read("go/INSTALL.md"), "");
}

#[test]
fn release_document_names_each_registry_tag_and_check() {
    let text = read("docs/release-first.md");
    for registry in ["## crates.io", "## npm", "## CPAN", "## Go"] {
        assert!(text.contains(registry), "{registry}");
    }
    for tag in [
        "`v<version>`",
        "`npm-v<version>`",
        "`perl-v<version>`",
        "`go/v<version>`",
    ] {
        assert!(text.contains(tag), "{tag}");
    }
    assert_eq!(text.matches("- Check:").count(), 4);
}
