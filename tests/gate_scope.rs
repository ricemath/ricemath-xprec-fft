//! The review gate shortener: `tools/gate_scope.py --self-test` checks its language rules
//! against `tools/gate.sh`. The crate package holds no `tools/` folder, so the test passes with
//! a message there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let required = std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1");
    let root = env!("CARGO_MANIFEST_DIR");
    let script = format!("{root}/tools/gate_scope.py");
    if !Path::new(&script).exists() {
        assert!(!required, "tools/gate_scope.py is missing");
        eprintln!("skipped: tools/gate_scope.py is not packaged");
        return;
    }
    let Ok(out) = Command::new("python3")
        .args(["-I", &script, "--self-test"])
        .current_dir(root)
        .output()
    else {
        assert!(!required, "MISSING TOOL: python3");
        eprintln!("skipped: python3 is not installed");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "gate_scope self-test failed:\n{text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}
