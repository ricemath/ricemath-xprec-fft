Implement the Python package over the existing C interface.
Read the plan and permitted sources before changes.
Start with package tests, then add wrappers and offline packaging.
Run the focused tests and the project gate to check the result.
- 2026-12-22T23:09:21Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-441edd4dae2945739c5381cbca10fd5a.md, python/tests/test_package.py.
The first coverage test failed because the package did not exist. Added typed ctypes layouts and wrappers. Next: replay Rust bits and build the wheel offline.
Coverage passes. Added fixture and uncertainty bit replay, concurrent calls, error checks and a wheel extraction test. Checking strict lint and package examples next.
Rust transform and uncertainty bit comparisons pass, including four threads. The wheel test needed its user page; added the page with every function and error rules. Finishing strict lint and gate integration.
The focused package suite passes in under one second. Added offline gate integration. Next: check the full gate and improve scalar fixture coverage.
All scalar fixtures pass at the Rust error bounds. All transform fixtures and uncertainty bit comparisons pass. Full gate is running; fixed the wheel subprocess lint with a fixed command and temporary working directory.
Strict Ruff now passes. The full gate was restarted after the lint fix. Added explicit ctypes field annotations for static type checks.
Added a direct-sum variance check and fixed-seed Monte Carlo checks for convolution and polar uncertainty. They pass within the short package suite. Checking the source archive and final gate next.
The package suite and strict Ruff pass, including direct-sum and Monte Carlo checks. Testing an offline wheel build from the source archive. The full gate is still running its existing Rust tests.
Full project gate exited zero with GATE GREEN. Offline source-archive to wheel build also passed. Final pass checks the declared pip build command and the complete final test suite.
The offline pip wheel command succeeds. Final metadata tests check the Cargo version, Python minimum, empty dependencies and both licences. No external source or network fetch was used.
Final gate package stage passes: 7 tests in 0.414 seconds; strict Ruff passes; mypy reports not installed. The offline pip build created the platform wheel successfully.
Kept generated native binaries under target/ instead of in the source package. The gate now stages the Python package there. The wheel still includes its native library. Rechecking this final gate staging change.
The native library is generated only under target/ and inside wheels. Rust source files, fixtures and the Rust API are unchanged. Awaiting the final gate result after the staging change.
Complete: final gate exited 0 and ended with GATE GREEN. The staged Python suite passed all 7 tests in 0.338 seconds. Ruff and offline wheel builds pass. Mypy was skipped because it is not installed.
