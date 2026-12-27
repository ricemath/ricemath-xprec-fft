KEY_TAIL: SVERIF-FIX-R2-1-FFT-OVERFLOW-NAN
TITLE: Xprecfft SVERIF fix R2-1: fft must not return Ok with NaN on overflow
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (D3.16). The ignored test fft_overflow_never_gives_ok_with_nan fails: fft of four values at 1e308 returns Ok with NaN output. Make fft return Error::Overflow (or a finite result), then remove the `#[ignore]` of that test. Files it may change: src/fourier.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fft with four inputs at 1e308 in re and im, when it runs, then it returns Error::Overflow or a finite result, never Ok with NaN.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then fft_overflow_never_gives_ok_with_nan is not ignored and passes.
3. Given the fixture tests, when `cargo test --offline` runs, then every test passes.

KEY_TAIL: SVERIF-FIX-R2-2-SKIPPED-CHECKS
TITLE: Xprecfft SVERIF fix R2-2: check the statements still SKIPPED with tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (still SKIPPED: D2.5, D2.11, D2.14, D2.16-D2.19, D3.8, D3.14, D3.22, D3.28, D4.5-D4.15, D4.17-D4.19, D4.21-D4.24, D5.3-D5.6). No ignored test is turned on. Add Rust tests for the statements that need only the crate, and mark the others SKIPPED with a reason. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each statement named above that needs only the crate, when its test runs, then it passes in under 5 seconds.
2. Given the report, when it is read, then each statement is yes, no with a finding, or SKIPPED with a reason.
