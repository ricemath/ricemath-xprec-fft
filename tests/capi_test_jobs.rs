//! Every test file of capi/tests/ runs in each platform job, or it is listed as an exception with
//! a reason in the workflow. These tests read the workflow text and the file names of capi/tests/.

#![cfg(test)]

use core::error::Error;
use std::fs;
use std::path::PathBuf;

type TestResult = Result<(), Box<dyn Error>>;

const WORKFLOW: &str = include_str!("../.github/workflows/platform-tests.yml");
const JOBS: [&str; 3] = ["native", "musl", "emulated"];
const FULL_NATIVE_LINE: &str =
    "cargo test --release --locked -j 2 -p \"$C_LIBRARY_PACKAGE\" \"${extra[@]}\"";
const OLD_NATIVE_LINE: &str = "cargo test --release --locked -j 2 -p \"$C_LIBRARY_PACKAGE\" --test boundary --test polar --test scalars --test parity --test parity_products --test parity_unfold \"${extra[@]}\"";

// The text of one job: its header line and the lines before the next job-level key.
fn job_section(text: &str, name: &str) -> String {
    let header = format!("  {name}:");
    let mut body = String::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim_end();
        let is_key = line.starts_with("  ") && !line.starts_with("   ") && trimmed.ends_with(':');
        if is_key {
            inside = trimmed == header;
        }
        if inside {
            body.push_str(line);
            body.push('\n');
        }
    }
    body
}

// True when one command of the job runs the file: a `--test <stem>` pair, or the whole package
// with no --test filter.
fn command_covers(section: &str, file: &str) -> bool {
    let stem = file.trim_end_matches(".rs");
    section.lines().any(|line| {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if !tokens.contains(&"cargo") && !tokens.contains(&"cross") {
            return false;
        }
        if !tokens.contains(&"test") {
            return false;
        }
        let named = tokens
            .windows(2)
            .any(|pair| matches!(pair, [flag, name] if *flag == "--test" && *name == stem));
        let whole_package = tokens
            .windows(2)
            .any(|pair| matches!(pair, [flag, name] if *flag == "-p" && *name == "\"$C_LIBRARY_PACKAGE\""));
        named || (whole_package && !tokens.contains(&"--test"))
    })
}

// The exceptions: lines `# capi-test-exception: <file name> | <reason>` of the workflow.
fn exceptions(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("# capi-test-exception:"))
        .filter_map(|rest| {
            let (name, reason) = rest.split_once('|')?;
            Some((name.trim().to_string(), reason.trim().to_string()))
        })
        .collect()
}

// The files that are in neither place: not run by one of the jobs and not an exception.
fn uncovered(text: &str, files: &[String]) -> Vec<String> {
    let excepted = exceptions(text);
    files
        .iter()
        .filter(|file| {
            let in_every_job = JOBS
                .iter()
                .all(|job| command_covers(&job_section(text, job), file));
            let is_excepted = excepted.iter().any(|(name, _)| name == *file);
            !in_every_job && !is_excepted
        })
        .cloned()
        .collect()
}

fn capi_test_files() -> Result<Vec<String>, Box<dyn Error>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("capi")
        .join("tests");
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            let name = path.file_name().ok_or("a test file has no name")?;
            names.push(name.to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

#[test]
fn every_job_builds_the_c_library_before_running_its_tests() {
    for name in JOBS {
        let body = job_section(WORKFLOW, name);
        let build = body
            .find("cargo build --release --locked -j 2 -p \"$C_LIBRARY_PACKAGE\"")
            .or_else(|| {
                body.find(
                    "cross build --release --locked --target \"$TARGET\" -p \"$C_LIBRARY_PACKAGE\"",
                )
            })
            .unwrap_or_else(|| panic!("{name} does not build the C library"));
        let test = body
            .find("cargo test --release --locked -j 2 -p \"$C_LIBRARY_PACKAGE\"")
            .or_else(|| {
                body.find(
                    "cross test --release --locked --target \"$TARGET\" -p \"$C_LIBRARY_PACKAGE\"",
                )
            })
            .unwrap_or_else(|| panic!("{name} does not test the C library"));
        assert!(
            build < test,
            "{name} tests the C library before building it"
        );
    }
}

#[test]
fn every_capi_test_file_runs_in_each_job_or_is_excepted() -> TestResult {
    let files = capi_test_files()?;
    assert!(!files.is_empty(), "no test files in capi/tests");
    let missing = uncovered(WORKFLOW, &files);
    assert!(missing.is_empty(), "not run by the jobs: {missing:?}");
    Ok(())
}

#[test]
fn each_exception_names_a_real_file_and_gives_a_reason() -> TestResult {
    let files = capi_test_files()?;
    for (name, reason) in exceptions(WORKFLOW) {
        assert!(
            files.contains(&name),
            "exception for a missing file: {name}"
        );
        assert!(!reason.is_empty(), "exception without a reason: {name}");
    }
    Ok(())
}

// The workflow as it was before: the native job named each test file, and no emulated C test ran.
fn old_workflow() -> Result<String, Box<dyn Error>> {
    if !WORKFLOW.contains(FULL_NATIVE_LINE) {
        return Err("the full run is missing".into());
    }
    let old = WORKFLOW.replace(FULL_NATIVE_LINE, OLD_NATIVE_LINE);
    if old == WORKFLOW {
        return Err("the old line was not put back".into());
    }
    Ok(old)
}

#[test]
fn a_new_file_in_neither_place_is_reported() -> TestResult {
    // On the old workflow a file that no job names is in neither place.
    let files = vec!["new_capi_test.rs".to_string()];
    assert_eq!(uncovered(&old_workflow()?, &files), files);
    Ok(())
}

#[test]
fn the_old_native_filter_leaves_coverage_and_package_workflow_out() -> TestResult {
    let files = capi_test_files()?;
    let missing = uncovered(&old_workflow()?, &files);
    assert!(missing.contains(&"coverage.rs".to_string()), "{missing:?}");
    assert!(
        missing.contains(&"package_workflow.rs".to_string()),
        "{missing:?}"
    );
    Ok(())
}
