//! Checks that cleared lint exceptions stay out of `tools/lint/baseline.txt`, no baseline count
//! grows, and every remaining exception carries a factual reason.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Reads the joined baseline text through `tools/parts.py --show`, or `None` in a `.crate` unpack.
#[cfg(test)]
fn joined_baseline() -> Result<Option<String>, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let parts = root.join("tools/parts.py");
    let repository = root.join(".git").exists();
    if !parts.is_file() {
        if repository {
            return Err("tools/parts.py is missing from the repository".to_owned());
        }
        return Ok(None);
    }
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("failed to run tools/parts.py: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("tools/parts.py --show failed: {stderr}"));
    }
    String::from_utf8(out.stdout)
        .map(Some)
        .map_err(|e| format!("baseline utf-8 error: {e}"))
}

/// Parses non-comment `path count` rows from `tools/lint/baseline.txt`.
#[cfg(test)]
fn parse_baseline(text: &str) -> Result<Vec<(String, usize)>, String> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let (Some(path), Some(raw_count), None) = (parts.next(), parts.next(), parts.next()) else {
            return Err(format!("malformed baseline row: {trimmed}"));
        };
        let count: usize = raw_count
            .parse()
            .map_err(|_| format!("bad count in baseline row: {trimmed}"))?;
        rows.push((path.to_owned(), count));
    }
    Ok(rows)
}

/// Extracts the reason strings from Rust attributes or C lint comments.
#[cfg(test)]
fn extract_reasons(path: &str, text: &str) -> Vec<String> {
    let mut reasons = Vec::new();
    if Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
    {
        let mut rest = text;
        while let Some(pos) = rest.find("reason = \"") {
            let after = rest.get(pos + 10..).unwrap_or("");
            if let Some(end) = after.find('"') {
                reasons.push(after.get(..end).unwrap_or("").to_owned());
                rest = after.get(end + 1..).unwrap_or("");
            } else {
                break;
            }
        }
    } else {
        for line in text.lines() {
            if let Some(pos) = line.find("NOLINT(") {
                let after = line.get(pos..).unwrap_or("");
                if let Some(colon) = after.find("):") {
                    let reason = after.get(colon + 2..).unwrap_or("").trim();
                    reasons.push(reason.to_owned());
                }
            }
        }
    }
    reasons
}

#[test]
fn baseline_counts_shrink_and_each_remaining_exception_has_a_reason() -> Result<(), String> {
    let Some(baseline_text) = joined_baseline()? else {
        return Ok(());
    };
    let before = [
        ("excel-xll/src/xll.c", 14_usize),
        ("excel-xll/tests/harness.c", 2),
        ("src/number.rs", 1),
    ];
    let rows = parse_baseline(&baseline_text)?;
    let total: usize = rows.iter().map(|(_, count)| count).sum();
    if total > 1 || rows.iter().any(|(path, _)| path != "src/number.rs") {
        return Err(format!(
            "only the required rounding exception may remain: {rows:?}"
        ));
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report_src = fs::read_to_string(root.join("examples/validation_report.rs"))
        .map_err(|e| format!("cannot read examples/validation_report.rs: {e}"))?;
    if report_src.contains(concat!("#[", "expect")) || report_src.contains(concat!("#[", "allow")) {
        return Err("examples/validation_report.rs still carries a lint suppression".to_owned());
    }
    for (path, count) in &rows {
        if path == "examples/validation_report.rs" {
            return Err("examples/validation_report.rs is still in baseline.txt".to_owned());
        }
        let Some(&(_, limit)) = before.iter().find(|&&(p, _)| p == path) else {
            return Err(format!("unexpected file in baseline.txt: {path}"));
        };
        if *count > limit {
            return Err(format!("{path}: count {count} exceeds previous {limit}"));
        }
        let source =
            fs::read_to_string(root.join(path)).map_err(|e| format!("cannot read {path}: {e}"))?;
        let reasons = extract_reasons(path, &source);
        if reasons.len() != *count {
            return Err(format!(
                "{path}: found {} reasons for {count} baseline exceptions",
                reasons.len()
            ));
        }
        for reason in &reasons {
            let lower = reason.to_ascii_lowercase();
            if reason.len() < 12
                || !reason.contains(' ')
                || lower.contains("clear later")
                || lower.contains("todo")
                || lower.contains("fixme")
            {
                return Err(format!("{path}: weak exception reason: {reason:?}"));
            }
        }
    }
    Ok(())
}
