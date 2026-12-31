Read the repository plan and rules, then reproduce the retained wasm coverage finding.
Keep the existing number-form implementation and correct only the stale coverage handling.
Run focused checks and required lint commands; leave the full gate to merge tests as instructed.
Reproduced all three obsolete wasm exceptions with the language coverage checker. Removed them and clarified that cztRatio carries integer inputs; next run coverage and wasm tests.
Coverage and its self-test now pass for 32 functions in 13 languages. The wasm generator is current. The first mw-test call hit its Rust collection-option bug; retry with --full for the same focused test file. Lints and wasm build are running.
Six focused Rust number-form tests pass through mw-test --full. Formatting, Clippy, TypeScript, and lint-standard checks pass. Retry Ruff with direct Python path enumeration after the shell pipeline produced a malformed path; run Node scripts directly because they require positional data arguments unsupported by mw-test.
Finished: obsolete exceptions removed; integer alias reason updated. Rust tests (6), Node number forms, fixture replay (63 bit comparisons, 26 functions), generator checks, language coverage, formatting, Clippy, lint-standard checks, Ruff, and TypeScript pass. Full gate is reserved for merge tests and was not run.
The optional npm page test ran two examples, then npm pack failed with exit 226. Check it again with a writable temporary npm cache and the built wasm package asset.
Final verification: the required language coverage failure is fixed and focused number-form, fixture, generation, type, and lint checks pass. The full gate remains for merge tests.
