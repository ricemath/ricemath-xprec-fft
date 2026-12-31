Task: close F18 documentation and dependency statements.
Read the plan, repository rules, and verification evidence first.
Add a failing Rust test, then correct function comments and the named documents.
Run focused checks with mw-test; the full gate belongs to merge tests.
Read F18, the four stale statements, exports and generated lists; added the documentation regression before edits.
The regression is running through mw-test. Existing czt and deconvolve comments already name their forms; 19 remaining comments still make the false crate-wide claim.
Initial regression failed on the stale function comment and scope sentence. The allocation scan also matched a doc example; corrected it to scan production code lines. Updated the 19 stale comments and four statements.
All 17 focused documentation, number-form and repair tests pass. Added the F18 disposition and change log; testing affected modules and lint next. The report stays unchanged.
Affected module tests passed. Focused Clippy found one std/core import; fixed it without an exception. Added an absent-file regression for package behavior and retained the original manifest check for normalized packages.
Final focused run passes 18 tests. A plain Clippy invocation does not set cfg(test) for the required crate-level test guard here; investigating a focused lint invocation. A base-text byte comparison was invalid because git-show output is abbreviated by the runner; the scoped diff remains the evidence.
Regenerated the four existing number-form modules and joined their lists. Formatting and whitespace checks pass; the independent report has no diff. Full gate remains reserved for merge tests.
Direct clippy-driver with the test harness and all repository Rust/Clippy settings found one empty-assert lint; fixed it. The focused lint check now passes. Cargo-level cfg(test) attempts exposed existing unused test helpers, so no source exception was added.
Complete: final focused run passes all 18 tests; affected module tests, direct focused Clippy, formatting and diff checks pass. F18 is repaired, the report is unchanged, and the full gate is deferred to merge tests as required.
