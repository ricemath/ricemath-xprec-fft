# SVERIF report: release 0.1 against docs/sverif/dod.md

Base: b759fa3ba6a8ad859391694c9ed646274211ea02. Recheck 1 base: 2975863a162006e44a5d8addd753c17b44aa0b69. Grade after recheck 1: **B**.

## How the check ran

- `python3 -I tools/sverif/fresh_points.py` made `tests/sverif/generated/fresh_points.tsv` (65 rows, mpmath 1.3.0, no row equals a fixture row; test `fresh_points_are_not_fixture_rows`).
- The crate has no f32 form (PLAN.md), so the tests run in f64 only. The tolerances are those of the fixture tests: 2^-102 (operations, sqrt, unit), 2^-100 (dft, rfft, convolve, deconvolve), 2^-95 (czt).
- `cargo test --offline --test sverif`: 13 passed, 0 failed, 0 ignored.
- No finding of grade C, D or F, so `tests/sverif.rs` has no ignored test and `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `src/lib.rs` lines 25-30 export the names; `tests/sverif.rs` compiles calls to each |
| D1.2 | yes | `src/lib.rs` lines 25-30 export the names; `tests/sverif.rs` compiles calls to each |
| D1.3 | yes | `src/lib.rs` lines 25-30 export the names; `tests/sverif.rs` compiles calls to each |
| D1.4 | yes | `src/lib.rs` lines 25-30 export the names; `tests/sverif.rs` compiles calls to each |
| D1.5 | yes | `src/lib.rs` lines 25-30 export the names; `tests/sverif.rs` compiles calls to each |
| D1.6 | yes | `src/lib.rs` lines 25-30 export the names; `tests/sverif.rs` compiles calls to each |
| D1.7 | yes | `src/lib.rs` lines 25-30 export the names; `tests/sverif.rs` compiles calls to each |
| D1.8 | yes | `src/lib.rs` `pub use` lines against `functions` of spec/*.yaml: no name missing |
| D1.9 | yes | `src/lib.rs` `pub use` lines against `functions` of spec/*.yaml: no name missing |
| D1.10 | yes | `grep -n f32 src/*.rs` -> no output; no public item for the excluded features |
| D1.11 | SKIPPED | PROVENANCE.md: no upstream code is ported, so there is no upstream function list; the upstream column of fresh_points.tsv is `-` |
| D1.12 | yes | `grep -n f32 src/*.rs` -> no output; no public item for the excluded features |
| D1.13 | yes | `grep -rnE 'todo!|unimplemented!|panic!|unreachable!' src/` -> no output |
| D1.14 | yes | `grep -L 'status: implemented' spec/*.yaml` -> no output |
| D1.15 | yes | src/lib.rs:15-16 `no_std`, `forbid(unsafe_code)`; Cargo.toml `[dependencies]` holds `libm` only |
| D2.1 | yes | fresh_points_of_the_four_operations (6 fresh points per operation, relative 2^-102; fewer than the 200 of the statement) |
| D2.2 | yes | sqrt_and_operator_edges (one pair; the 1000-pair run is not done) |
| D2.3 | yes | fresh_points_of_the_four_operations (6 fresh points per operation, relative 2^-102; fewer than the 200 of the statement) |
| D2.4 | yes | fresh_points_of_the_four_operations (6 fresh points per operation, relative 2^-102; fewer than the 200 of the statement) |
| D2.5 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D2.6 | yes | fresh_points_of_sqrt_and_unit (6 sqrt points, 12 unit pairs incl. n above 2^32 and k above n) |
| D2.7 | yes | fresh_points_of_sqrt_and_unit (6 sqrt points, 12 unit pairs incl. n above 2^32 and k above n) |
| D2.8 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D2.9 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D2.10 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D2.11 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D2.12 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.13 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.14 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D2.15 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.16 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D2.17 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D2.18 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D2.19 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D2.20 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D3.1 | yes | unit_edges_and_errors |
| D3.2 | yes | unit_edges_and_errors |
| D3.3 | yes | unit_edges_and_errors (quarter turns exact); eighth-turn points (12/96, 13/96, 11/96) in fresh_points_of_sqrt_and_unit |
| D3.4 | yes | sqrt_and_operator_edges |
| D3.5 | yes | sqrt_and_operator_edges |
| D3.6 | yes | sqrt_and_operator_edges |
| D3.7 | yes | sqrt_and_operator_edges |
| D3.8 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D3.9 | yes | sqrt_and_operator_edges |
| D3.10 | yes | sqrt_and_operator_edges |
| D3.11 | yes | empty_and_wrong_length_inputs_leave_out_unchanged (fft, convolve, deconvolve; other functions not run) |
| D3.12 | yes | non_finite_inputs_are_rejected (fft and czt) |
| D3.13 | yes | non_finite_inputs_are_rejected (fft and czt) |
| D3.14 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D3.15 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D3.16 | yes | `fft_overflow_never_gives_ok_with_nan`: finite results or `Error::Overflow`; both directions and smooth and Bluestein lengths (finding F4 closed) |
| D3.17 | yes | convolve_overflow_never_gives_ok_with_nan |
| D3.18 | yes | empty_and_wrong_length_inputs_leave_out_unchanged (fft, convolve, deconvolve; other functions not run) |
| D3.19 | yes | variances_reject_bad_std_dev_and_are_never_negative (fft_u) |
| D3.20 | yes | every_u_function_rejects_bad_std_dev |
| D3.21 | yes | scratch_lengths_report_overflow_and_zero |
| D3.22 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D3.23 | yes | deconvolve_errors |
| D3.24 | yes | deconvolve_errors |
| D3.25 | yes | real_transform_edges |
| D3.26 | yes | real_transform_edges |
| D3.27 | yes | error_calls_leave_out_unchanged |
| D3.28 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.1 | yes | unit_circle_property_for_2000_random_pairs |
| D4.2 | yes | unit_symmetry_closure_and_root_sum |
| D4.3 | yes | unit_symmetry_closure_and_root_sum |
| D4.4 | yes | unit_symmetry_closure_and_root_sum |
| D4.5 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.6 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.7 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.8 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.9 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.10 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.11 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.12 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.13 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.14 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.15 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.16 | yes | deconvolve_errors |
| D4.17 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.18 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.19 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.20 | yes | variances_reject_bad_std_dev_and_are_never_negative |
| D4.21 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.22 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.23 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D4.24 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.1 | yes | header holds 28 `rm_xprecfft_` functions (`grep -c`), the names agree with the list |
| D5.2 | yes | header holds 28 `rm_xprecfft_` functions (`grep -c`), the names agree with the list |
| D5.3 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.4 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.5 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.6 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.7 | yes | `ddSqrt`, `amplitudePhaseUncertainty`, `fftScratchLen` found in wasm/js/index.d.ts |
| D5.8 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.9 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.10 | yes | `grep '^func [A-Z]' go/*.go go/cgo/*.go`: all listed names present (scalar operations are methods) |
| D5.11 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.12 | yes | `grep '^func [A-Z]' go/*.go go/cgo/*.go`: all listed names present (scalar operations are methods) |
| D5.13 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.14 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.15 | yes | `grep '^def ' python/pyrmathxprecfft/__init__.py`: all listed names present |
| D5.16 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.17 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.18 | yes | no pyo3 folder on the base; not a finding (owner 2026-12-06) |
| D5.19 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.20 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D5.21 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D6.1 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D6.2 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D6.3 | yes | `grep -n f32 src/lib.rs` -> line 3: crate doc says the crate has no `f32` form; also in src/double.rs, fourier.rs, products.rs, turn.rs, unfold.rs (finding F1 closed) |
| D6.4 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D6.5 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D6.6 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D6.7 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D6.8 | yes | `grep -rnE '/home/|/data' docs README.md src` -> only docs/sverif/dod.md names a path pattern as a grep text |
| D6.9 | yes | docs/pages/functions.md:322 and :339 say the errors are independent |
| D7.1 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D7.2 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D7.3 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D7.4 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D7.5 | yes | `grep -rn '#\[ignore' tests/` -> tests/bench_roots.rs:9 has a reason |
| D7.6 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D7.7 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D7.8 | SKIPPED | still not checked: no test or tool for it in this row; see finding F2 |
| D7.9 | yes | gate run: see the gate line below |

## Findings

- **F1** (grade B, D6.3): no doc comment in `src/` says which f32 rule applies (owner decision D45). Proof: `grep -n f32 src/*.rs` -> no output. The statement says the doc must say `no f32 form` once.
- **F2** (grade B, SKIPPED statements): every statement marked SKIPPED above, and these checks: D1.11 (no upstream list), the 200-point and 1000-pair counts of D2.1 to D2.7 (6 to 12 fresh points were drawn), property runs D2.17-D2.19, D4.1-D4.15, D4.17-D4.19, D4.21-D4.23, error variants of the `_u` functions other than `fft_u`, D3.16/D3.17 (overflow calls), D3.22 (`Error::Write`), D3.27/D3.28, binding probes D5.3-D5.6, D5.8, D5.9, D5.11, D5.13, D5.14, D5.16, D5.17, D5.19-D5.21, D6.1, D6.2, D6.4-D6.7, D7.1-D7.4, D7.6-D7.8.
- **F3** (grade B, D5): `rm_xprecfft_neg` is named only in `capi/tests/smoke.c`; the Rust C tests (`capi/tests/boundary.rs`, `capi/tests/bridge/harness.rs`) do not call it. Go and Python replay tests were listed, not read line by line.

## Recheck 1 (findings)

- **F1** closed: `grep -n f32 src/lib.rs` -> line 3 says the crate has no `f32` form; the other public modules say it too.
- **F3** closed: `capi/tests/boundary.rs:152-167` calls `rm_xprecfft_neg` (finite and null pointers).
- **F2** partly closed: D3.17, D3.20, D3.27, D4.1-D4.4 now pass (tests listed in the table). Other SKIPPED statements stay SKIPPED: no test or tool exists for them in this row.
- **F4** open (grade B, D3.16): `cargo test --offline --test sverif` with the `#[ignore]` removed from `fft_overflow_never_gives_ok_with_nan` fails: fft at 1e308 returns Ok with NaN output. The test stays ignored. The code is not changed in this row.
- `cargo test --offline --test sverif`: 18 passed, 0 failed, 1 ignored (F4).
- `python3 -I -c 'import mpmath'` works (mpmath 1.3.0); no fresh oracle run was needed for the closed findings.

## FFT overflow fix (finding F4)

- **F4** closed (D3.16). `fft` computes into its existing scratch buffer. It checks that both parts of each result are finite after inverse scaling. A non-finite result gives `Error::Overflow` named `fft`. An error leaves `out` unchanged.
- `fft_overflow_never_gives_ok_with_nan` is enabled. It checks inputs at 1e308 in both parts. It covers both directions and lengths 1, 2, 3, 4, 5, 7, 8, 9, 10 and 11. On overflow, it also checks that `out` is unchanged.
- `cargo test --offline --test sverif`: 19 passed, 0 failed, 0 ignored.
- `cargo test --offline`: all enabled Rust tests and doc tests passed.
- `tools/gate.sh`: exit 0; last line `GATE GREEN`. The run used a writable temporary cache and runtime directory. C# shared compilation and build-server reuse were disabled. The gate also printed one Ada documentation assertion failure: `Docs : Every function`, `operators section`, at `ada/tests/test_docs.adb:134`. It did not fail the gate.

## Tools that were missing

- `cargo public-api`: not installed. SKIPPED; the `pub use` lines of src/lib.rs were compared with spec/ by hand.
- `cargo llvm-cov` is installed but was not run: SKIPPED (coverage is not correctness evidence).
- Upstream code (route X): none exists (PROVENANCE.md). SKIPPED.
- No download was tried: mpmath 1.3.0 was already on the machine.

## Gate

`tools/gate.sh` exits 0 and its last line is `GATE GREEN`. Note: the package step of the gate fails when TMPDIR is inside the repository (cargo sees a nested workspace), so the gate ran with a TMPDIR outside the checkout and a run-local XDG_CACHE_HOME.


SVERIF: B 2026-12-26 2975863a162006e44a5d8addd753c17b44aa0b69
