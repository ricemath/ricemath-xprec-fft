Read the repository plan and rules, then reproduce the retained wasm coverage finding.
Keep the existing number-form implementation and correct only the stale coverage handling.
Run focused checks and required lint commands; leave the full gate to merge tests as instructed.
Reproduced all three obsolete wasm exceptions with the language coverage checker. Removed them and clarified that cztRatio carries integer inputs; next run coverage and wasm tests.
Coverage and its self-test now pass for 32 functions in 13 languages. The wasm generator is current. The first mw-test call hit its Rust collection-option bug; retry with --full for the same focused test file. Lints and wasm build are running.
Six focused Rust number-form tests pass through mw-test --full. Formatting, Clippy, TypeScript, and lint-standard checks pass. Retry Ruff with direct Python path enumeration after the shell pipeline produced a malformed path; run Node scripts directly because they require positional data arguments unsupported by mw-test.
