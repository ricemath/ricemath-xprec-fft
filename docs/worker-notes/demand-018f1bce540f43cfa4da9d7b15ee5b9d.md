Read the repository rules and inspect the gate entry and its called scripts.
Add a focused failing test for absent tools before changing the gate.
Make missing dependencies fail early with one complete diagnostic list.
Run focused checks only; the full gate belongs to merge tests.
Found late skips for Rust targets, Perl modules, Excel tools and four package gates; added preflight regression tests and ran them before implementation.
Added the aggregate dependency probe and replaced tool skips; mw-test file-only invocation failed because it passed a pytest option to cargo, so switched to its command form.
The mw-test wrapper adds --collect-only to Cargo and cannot run Rust tests here. Running the same focused Cargo targets directly; added strict repository-mode checks to package-optional tests.
Focused Cargo tests now pass, including aggregate missing dependencies and all four package gates. Clippy and Ruff pass. Extending the probe edge cases and checking the existing lint-script regression next.
All eight new probe tests pass. The existing lint-script test exposed Python-dependent command wrappers in its restricted PATH; added the required interpreter and rerun the test. The lint standard and its self-test pass.
The restricted-PATH lint test also needed launchers in place of symlinks so command wrappers can find their own support files. Its rerun is in progress; the gate probe tests remain green.
Stopped the wrapper-dependent lint-script run and reverted its setup edits. Kept its new missing-tool assertion. Added a Rust test of the lint dependency probe in isolation. Full gate remains reserved for merge tests.
Finished the code and tests. Nine gate-tool tests, the gate-scope test and three parts tests pass; Clippy, the lint standard, its self-test, shell syntax and formatting pass. The full gate and wrapper-dependent lint-script integration test need merge verification.
