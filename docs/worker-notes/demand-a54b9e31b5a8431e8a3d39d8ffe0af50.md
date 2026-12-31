The task adds fixed-seed Monte Carlo checks for measured transform results.
First inspect existing tests and uncertainty APIs, then add focused Rust coverage.
Keep fixtures and production formulas unchanged unless a test shows a defect.
Run focused tests, formatting, and lint checks. The merge tests run the full gate.
Inspected uncertainty tests: direct variance checks exist, but no Monte Carlo test is present. The graph index is empty, so source reads use repository files. Next add simulation coverage for all five measured transforms.
Added fixed-seed Monte Carlo tests for FFT, real FFT, CZT, convolution, and deconvolution. The first focused run is in progress; next check formatting and strict lint rules.
The first mw-test call failed because affected-test selection passed a Python option to Cargo. Retried with --full and the named Rust file: all five Monte Carlo tests passed in 4.75 seconds. Page checks, lint standard v1, and formatting passed.
Final result: all task code and tests are written. Five Monte Carlo tests pass in 4.75 seconds; workspace clippy, formatting, page checks, lint standard v1, and whitespace checks pass. The full gate is reserved for merge tests as instructed.
