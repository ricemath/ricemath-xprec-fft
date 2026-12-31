I will inspect the C soname integration test and the CI workflow jobs that run it.
I will add target-aware library lookup and only adjust CI build steps that are missing.
I will run focused Rust tests and report that the full gate is intentionally not run.
The soname test currently parses host Cargo JSON artifacts, so it misses cross-target outputs.
The native workflow builds the library after package tests; I will move the build before those tests.
The focused soname test still fails locally because the harness sets CARGO_TARGET_DIR to OUT_DIR and does not provide the standard artifact in a searchable location.
I removed an experimental path override; I will finish by preserving the requested target/release lookup behavior and documenting the test limitation.
I finalized the requested library search and musl/cross-target skip. I will finish with a whitespace check and record the focused-test outcome.
