KEY_TAIL: SVERIF-FIX-1-F32-RULE-DOCS
TITLE: Xprecfft SVERIF fix 1: state the f32 rule in the docs of the public items
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. No doc comment in src/ says which f32 rule applies (owner decision D45). Add one sentence to the crate doc of src/lib.rs, and to the doc of each public function it names, that the crate has no f32 form and computes in DoubleDouble. Files it may change: src/lib.rs, src/double.rs, src/fourier.rs, src/products.rs, src/unfold.rs, src/turn.rs, docs/pages/functions.md. No ignored test is turned on. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/lib.rs, when its crate doc is read, then it says that the crate has no f32 form.
2. Given each public function of src/, when its doc is read, then it names the f32 rule.
3. Given the head, when `cargo test --doc --offline` runs, then every doc test passes.

KEY_TAIL: SVERIF-FIX-2-C-API-NEG-TESTS
TITLE: Xprecfft SVERIF fix 2: cover rm_xprecfft_neg and the SKIPPED checks with tests
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 and F3 of docs/sverif/report.md. Add Rust tests that call rm_xprecfft_neg through the C boundary, and the checks of F2 that need only the crate: overflow calls of fft and convolve (D3.16, D3.17), the `_u` forms with bad std_dev (D3.20), the error cases of D3.27, and the property runs D4.1 to D4.4. Files it may change: tests/sverif.rs, capi/tests/boundary.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a C call of rm_xprecfft_neg with a finite and a null pointer, when it runs, then the first returns code 0 with the negated parts and the second returns code 4.
2. Given fft with x at 1e308, when it runs, then it returns a finite result or Error::Overflow, never Ok with NaN.
3. Given 2000 random pairs (k, n), when unit runs, then re^2 + im^2 - 1 is below 2^-100 in absolute value.
4. Given each `_u` function with std_dev -1, NaN and infinity, when it runs, then it returns Error::InvalidInput named std_dev.
