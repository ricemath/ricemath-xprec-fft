//! The gate reports every absent dependency before it starts a check.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

#[cfg(test)]
fn gate_text() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !path.exists() {
        assert_ne!(std::env::var("RICEMATH_REPO_TESTS").as_deref(), Ok("1"));
        return None;
    }
    Some(fs::read_to_string(path).unwrap())
}

#[cfg(test)]
fn run_probe(text: &str, setup: &str, arguments: &str) -> Output {
    let start = text.find("require_tools() {").unwrap();
    let end = start + text[start..].find("\n}\n").unwrap() + 3;
    Command::new("bash")
        .args([
            "-c",
            &format!("{}\n{setup}\nrequire_tools {arguments}", &text[start..end]),
        ])
        .output()
        .unwrap()
}

#[test]
fn missing_tools_are_reported_together_with_exit_one() {
    let Some(text) = gate_text() else { return };
    let out = run_probe(&text, "PATH=", "bash absent-gate-tool");
    assert_eq!(out.status.code(), Some(1));
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("MISSING TOOL: bash"), "{error}");
    assert!(error.contains("MISSING TOOL: absent-gate-tool"), "{error}");
    assert_eq!(out.stdout, b"");
}

#[test]
fn installed_commands_pass_the_probe() {
    let Some(text) = gate_text() else { return };
    let out = run_probe(&text, "", "bash");
    assert!(out.status.success());
    assert_eq!(out.stderr, b"");
}

#[test]
fn aunit_is_found_in_a_project_search_path() {
    let Some(text) = gate_text() else { return };
    let text = text
        .replace("/usr/share/gpr", "/nonexistent/gpr")
        .replace("/usr/local/share/gpr", "/nonexistent/local/gpr");
    let folder = std::env::temp_dir().join(format!("gate-aunit-{}", std::process::id()));
    let project = folder.join("project files");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("aunit.gpr"), "").unwrap();
    let setup = format!(
        "PATH=; GPR_PROJECT_PATH='{}:{}'; HOME='{}'",
        folder.join("absent").display(),
        project.display(),
        folder.display()
    );
    let out = run_probe(&text, &setup, "AUnit");
    fs::remove_dir_all(folder).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, b"");
    assert_eq!(out.stderr, b"");
}

#[test]
fn missing_modules_and_targets_are_reported_together() {
    let Some(text) = gate_text() else { return };
    let out = run_probe(
        &text,
        "rustup() { printf '%s\\n' wasm32-unknown-unknown; }; python3() { return 1; }; perl() { return 1; }; Rscript() { return 1; }; node() { return 1; }; php() { return 1; }",
        "rust:thumbv7em-none-eabihf component:rustfmt python:yaml perl:Test2::V0 r:testthat node:typescript php:ffi",
    );
    assert_eq!(out.status.code(), Some(1));
    let error = String::from_utf8_lossy(&out.stderr);
    for name in [
        "rust:thumbv7em-none-eabihf",
        "component:rustfmt",
        "python:yaml",
        "perl:Test2::V0",
        "r:testthat",
        "node:typescript",
        "php:ffi",
    ] {
        assert!(error.contains(&format!("MISSING TOOL: {name}")), "{error}");
    }
}

#[test]
fn gate_preflight_runs_before_any_step_with_an_empty_path() {
    let Some(text) = gate_text() else { return };
    let prefix = text.split("# A review names").next().unwrap();
    let out = Command::new("bash")
        .args(["-c", &format!("PATH=\n{prefix}"), "tools/gate.sh"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("HOME", "/nonexistent")
        .env("RICEMATH_JS_TOOLS", "/nonexistent")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let error = String::from_utf8_lossy(&out.stderr);
    for tool in [
        "cargo", "python3", "node", "go", "kotlinc", "swift", "maturin", "readelf",
    ] {
        assert!(
            error.contains(&format!("MISSING TOOL: {tool}\n")),
            "{error}"
        );
    }
    assert_eq!(out.stdout, b"");
}

#[test]
fn gate_scripts_have_no_missing_tool_skip() {
    let Some(text) = gate_text() else { return };
    assert!(!text.contains("SKIPPED"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for folder in ["kotlin", "php", "swift", "vb"] {
        let path = root.join(folder).join("gate.sh");
        let script = fs::read_to_string(path).unwrap();
        assert!(!script.contains("SKIPPED"), "{folder}");
        assert!(script.contains("MISSING TOOL:"), "{folder}");
    }
    for entry in fs::read_dir(root.join("tools/gate.d")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "sh") {
            assert!(!fs::read_to_string(path).unwrap().contains("SKIPPED"));
        }
    }
}

#[test]
fn language_gates_fail_when_their_compiler_is_absent() {
    let Some(_) = gate_text() else { return };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (folder, tool) in [
        ("kotlin", "kotlinc"),
        ("php", "php"),
        ("swift", "swift"),
        ("vb", "dotnet"),
    ] {
        let script = fs::read_to_string(root.join(folder).join("gate.sh")).unwrap();
        let out = Command::new("bash")
            .args(["-c", &format!("PATH=\n{script}")])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{folder}");
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains(&format!("MISSING TOOL: {tool}")), "{error}");
    }
}

#[test]
fn one_missing_tool_does_not_hide_an_installed_tool() {
    let Some(text) = gate_text() else { return };
    let out = run_probe(
        &text,
        "PATH=; present_tool() { :; }",
        "present_tool absent-gate-tool",
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stderr, b"MISSING TOOL: absent-gate-tool\n");
}

#[test]
fn available_modules_and_targets_pass_the_probe() {
    let Some(text) = gate_text() else { return };
    let out = run_probe(
        &text,
        "rustup() { printf '%s\\n' wasm32-unknown-unknown clippy-host; }; python3() { return 0; }; perl() { return 0; }; Rscript() { return 0; }; node() { return 0; }; php() { return 0; }",
        "rust:wasm32-unknown-unknown component:clippy python:yaml perl:Test2::V0 r:testthat node:typescript php:ffi",
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn language_lint_reports_missing_tools_before_linting() {
    let Some(_) = gate_text() else { return };
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh");
    let text = fs::read_to_string(path).unwrap();
    let start = text.find("required_tools() {").unwrap();
    let end = text.find("\ncase \"${1-}\" in").unwrap();
    let out = Command::new("bash")
        .args([
            "-c",
            &format!("{}\nPATH=; language_tools wasm", &text[start..end]),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stderr, b"MISSING TOOL: node\nMISSING TOOL: tsc\n");
}

#[test]
fn gate_requires_maturin_command_without_its_python_module() {
    let Some(text) = gate_text() else { return };
    let list = text.split("\nrequire_tools bash ").nth(1).unwrap();
    let list = list.split("|| exit 1").next().unwrap();
    assert!(list.split_whitespace().any(|tool| tool == "maturin"));
    assert!(!list.contains("python:maturin"));
    assert!(!list.contains("python:build"));
    let out = run_probe(&text, "PATH=; maturin() { :; }", "maturin");
    assert!(out.status.success());
    assert_eq!(out.stderr, b"");
    let out = run_probe(&text, "PATH=", "maturin");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stderr, b"MISSING TOOL: maturin\n");
}

#[test]
fn python_wheel_check_has_an_offline_frontend_without_a_build_module() {
    let Some(text) = gate_text() else { return };
    assert!(text.contains("python:pip"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = fs::read_to_string(root.join("python/tests/test_wheel_contract.py")).unwrap();
    let frontend = script
        .split("def test_build_frontend_uses_staged_library")
        .nth(1)
        .unwrap();
    assert!(!frontend.contains("find_spec(\"build\")"));
    assert!(frontend.contains("\"--no-build-isolation\""));
    assert!(frontend.contains("\"--no-index\""));
}
