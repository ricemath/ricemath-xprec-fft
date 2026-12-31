//! Marks of the functions of task XPRECFFT-UNCERTAIN-REST-1: no `uncertain: to do` remains.
#![cfg(test)]

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 1] = [("fourier", "irfft")];

#[test]
fn no_function_has_the_to_do_mark() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        std::eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let path = root.join(format!("docs/number-forms/{module}.tsv"));
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let line = text.lines().find(|l| l.split('\t').next() == Some(name));
        let Some(line) = line else {
            panic!("{module}::{name}: line is absent");
        };
        assert!(
            !line.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}
