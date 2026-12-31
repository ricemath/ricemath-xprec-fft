//! C export coverage.
#[test]
fn every_public_function_has_an_export() {
    let exports = include_str!("../src/lib.rs").to_owned() + include_str!("../src/number_forms.rs");
    let smoke = include_str!("smoke.c");
    for line in exports.lines() {
        if let Some(rest) = line.strip_prefix("pub unsafe extern \"C\" fn ") {
            let name = rest.split('(').next().unwrap();
            assert!(
                smoke.contains(&format!("{name}(")),
                "C smoke does not call {name}"
            );
        }
    }
    for source in ["double", "turn", "fourier", "products", "unfold"] {
        let path = format!("{}/../src/{source}.rs", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap();
        for line in text.lines() {
            if let Some(rest) = line
                .trim()
                .strip_prefix("pub fn ")
                .or_else(|| line.trim().strip_prefix("pub const fn "))
            {
                let name = rest.split('(').next().unwrap();
                assert!(
                    exports.contains(&format!("fn rm_xprecfft_{name}(")),
                    "missing {name}"
                );
            }
        }
    }
}
