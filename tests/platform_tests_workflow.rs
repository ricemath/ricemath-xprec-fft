//! The platform workflow must find exactly one .crate file in the Alpine job and register the
//! QEMU emulators before the emulated tests. These tests read the workflow text and run its
//! Alpine find step with sh in a scratch folder.

#![cfg(test)]

use core::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const WORKFLOW: &str = include_str!("../.github/workflows/platform-tests.yml");

fn find_index(text: &str, needle: &str) -> Result<usize, String> {
    text.find(needle)
        .ok_or_else(|| format!("missing text: {needle}"))
}

fn tail(text: &str, from: usize) -> &str {
    text.get(from..).unwrap_or("")
}

// The Alpine find step: from the package_dir line to the line that exits with the reason.
fn alpine_find_snippet() -> Result<String, String> {
    let start = find_index(
        WORKFLOW,
        "package_dir=\"${CARGO_TARGET_DIR:-target}/package\"",
    )?;
    let mut lines = Vec::new();
    for line in tail(WORKFLOW, start).lines() {
        let trimmed = line.trim();
        lines.push(trimmed.to_string());
        if trimmed.contains("expected exactly one .crate file") {
            return Ok(lines.join("\n"));
        }
    }
    Err("the Alpine find step has no exit line".to_string())
}

fn scratch_dir(tag: usize) -> Result<PathBuf, Box<dyn Error>> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "xprecfft-find-{}-{tag}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

// Runs the find step with `count` .crate files in target/package; returns the exit code and output.
fn run_find(count: usize) -> Result<(i32, String), Box<dyn Error>> {
    let dir = scratch_dir(count)?;
    let package = dir.join("target").join("package");
    fs::create_dir_all(&package)?;
    for n in 0..count {
        fs::write(
            package.join(format!("ricemath-xprec-fft-0.1.{n}.crate")),
            b"",
        )?;
    }
    let script = format!(
        "set -eu\nCRATE_NAME=ricemath-xprec-fft\n{}\necho found\n",
        alpine_find_snippet()?
    );
    let out = Command::new("sh")
        .arg("-c")
        .arg(&script)
        .current_dir(&dir)
        .env_remove("CARGO_TARGET_DIR")
        .output()?;
    fs::remove_dir_all(&dir)?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok((out.status.code().unwrap_or(-1), text))
}

#[test]
fn alpine_find_step_exits_0_1_1_for_0_1_2_crate_files() -> TestResult {
    let (zero_code, zero_text) = run_find(0)?;
    assert_eq!(zero_code, 1, "no .crate file: {zero_text}");
    assert!(
        zero_text.contains("expected exactly one .crate file"),
        "{zero_text}"
    );

    let (one_code, one_text) = run_find(1)?;
    assert_eq!(one_code, 0, "one .crate file: {one_text}");
    assert!(one_text.contains("found"), "{one_text}");

    let (two_code, two_text) = run_find(2)?;
    assert_eq!(two_code, 1, "two .crate files: {two_text}");
    assert!(
        two_text.contains("expected exactly one .crate file"),
        "{two_text}"
    );
    Ok(())
}

#[test]
fn alpine_star_expansion_is_on_except_while_extra_args_are_split() -> TestResult {
    let alpine = tail(WORKFLOW, find_index(WORKFLOW, "rust:1.100.1-alpine")?);
    let find_line = find_index(alpine, "set -- \"$package_dir\"")?;
    let first_on = find_index(alpine, "set +f")?;
    assert!(
        first_on < find_line,
        "set +f must come before the .crate search"
    );

    let off = find_index(alpine, "set -f\n")?;
    let after_off = tail(alpine, off + "set -f".len());
    let on_again = find_index(after_off, "set +f")?;
    let split: Vec<&str> = after_off
        .get(..on_again)
        .unwrap_or("")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    assert_eq!(split, vec!["set -- $EXTRA_ARGS"]);
    Ok(())
}

#[test]
fn emulators_are_registered_before_the_emulated_tests() -> TestResult {
    let emulated = tail(WORKFLOW, find_index(WORKFLOW, "  emulated:")?);
    let install = find_index(
        emulated,
        "docker run --privileged --rm tonistiigi/binfmt --install all",
    )?;
    let version = find_index(emulated, "tonistiigi/binfmt --version")?;
    let tests = find_index(emulated, "Test the unpacked package under cross and QEMU")?;
    assert!(
        install < version,
        "the install step must come before the version step"
    );
    assert!(
        version < tests,
        "the version step must come before the tests"
    );
    assert!(
        emulated.contains("matrix.target == 's390x-unknown-linux-gnu' || matrix.target == 'powerpc64le-unknown-linux-gnu'"),
        "the version step must run for s390x and powerpc64le"
    );
    assert!(
        emulated.contains("if [ -z \"$version\" ]"),
        "no version must fail"
    );
    assert!(
        emulated.contains("-lt 8"),
        "a major number below 8 must fail"
    );
    Ok(())
}
