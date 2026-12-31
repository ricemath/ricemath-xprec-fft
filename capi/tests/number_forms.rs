//! Number forms must follow the shared register and retain C boundary rules.
use std::{fs, path::Path};

#[test]
fn register_forms_have_c_exports_and_calls() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let register = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_xprec_fft.h")).unwrap();
    let tests = fs::read_to_string(root.join("capi/tests/number_forms.rs")).unwrap();
    for line in register.lines().skip(1).filter(|line| !line.is_empty()) {
        let fields: Vec<_> = line.split('\t').collect();
        for (column, ending) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            let name = format!("rm_xprecfft_{}_{ending}(", fields[1]);
            if fields[column] != "-" {
                assert!(header.contains(&name), "missing export {name}");
                assert!(tests.contains(&name), "missing test call {name}");
            } else {
                assert!(!header.contains(&name), "unexpected export {name}");
            }
        }
    }
}
