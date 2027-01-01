I will inspect the Blood hypot port and the existing Rust table and replay checks.
I will add missing deterministic cases and exact replay checks within examples/ and blood/.
I will use the locked libm source and preserve the private port notice.
I will run focused offline tests and individual checks without the whole gate.
Read the locked hypot source and existing notices. The table and replay lack hypot; Blood 0.0.25 is available. Next add a failing table test and native replay access without a public library function.
The new Rust coverage test failed before implementation, then passed with 33,384 hypot cases. Added a check-only source link so the replay can compile the private port without exporting library math.
Blood refuses source symlinks by design. Replaced the link with an exact source copy and a Rust equality test. Running the declared Blood step and individual policy, lint, page and function-list checks.
The Blood step passed: 25 native tests, zero lint findings, and 34,061 exact replay lines including every hypot case. No port correction or omitted function was needed. Two generated tables are identical; broader offline checks are running.
Added full native replay tests, including a hypot line with one expected bit changed. Clippy required separators in Rust bit literals; fixed them without changing any values.
Two generated table files compare equal with cmp. The native one-bit test now corrupts a hypot result in the complete external table and requires exactly one replay problem. Importer/name tests are selected through mw-test.
The full replay tests needed an explicit Option for Blood calls with two failure types; corrected the test syntax. Clippy now passes. mw-test incorrectly selected Python collection options on its first call; retrying with --full.
The revised Blood step passes all 26 native tests, native lint and all 34,061 replay lines. Full-table hypot bit corruption is rejected with exactly one problem. Strengthened the Rust test to require the exact case count and every finite exponent.
The workspace run passed the Rust and importer tests except capi/tests/soname.rs: the development shared library was not built. Building the existing C package, then rerunning that test; no source change is needed.
All 26 Blood tests and the exact replay are green. Rust example tests run in 0.01 seconds. Focused mw-test --full passes all five selected name, page and gate-scope tests in 10 seconds.
The C shared-library build fixed both existing SONAME tests; their focused rerun passed. Added explicit one-minute budgets to both full-table Blood tests and am verifying the final Blood step with elapsed time.
Final: the timed Blood step passed in 10.63 seconds, including 26 tests, zero lint findings and 34,061 exact replay lines. Both SONAME tests pass after the required shared-library build. No function is omitted and no compiler fault was found.
Finished all task code and focused verification. Whole gate, coverage instrumentation and unrelated language gates were not run under the worker rules. No fixture, library API, Petri net or database path changed.
