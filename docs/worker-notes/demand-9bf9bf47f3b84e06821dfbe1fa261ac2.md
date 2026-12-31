I will inspect the C soname integration test and the CI workflow jobs that run it.
I will add target-aware library lookup and only adjust CI build steps that are missing.
I will run focused Rust tests and report that the full gate is intentionally not run.
The soname test currently parses host Cargo JSON artifacts, so it misses cross-target outputs.
The native workflow builds the library after package tests; I will move the build before those tests.
