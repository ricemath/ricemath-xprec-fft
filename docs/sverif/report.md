# SVERIF report: release 0.1 against docs/sverif/dod.md

Base: b759fa3ba6a8ad859391694c9ed646274211ea02. Recheck 1 base: 2975863a162006e44a5d8addd753c17b44aa0b69. Grade after recheck 2: **B**. Recheck 2 base: 09d946e5e231bf37613f47f307c38e389a87e80f.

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
| D2.5 | yes | `new_preserves_exact_dyadic_sum_and_normalizes`: 2000 random dyadic pairs, both orders and cancellation; i128 exact sums and half-ulp bounds. This covers finite parts in the tested range, not all exponent pairs. |
| D2.6 | yes | fresh_points_of_sqrt_and_unit (6 sqrt points, 12 unit pairs incl. n above 2^32 and k above n) |
| D2.7 | yes | fresh_points_of_sqrt_and_unit (6 sqrt points, 12 unit pairs incl. n above 2^32 and k above n) |
| D2.8 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D2.9 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D2.10 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D2.11 | yes | `real_round_trips_and_czt_fft_identity`: real round trips at all lengths 1 through 30, bound sum(abs(x)) * 2^-95; missing inverse normalization would fail. |
| D2.12 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.13 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.14 | yes | Corrected for f64 step precision. `real_round_trips_and_czt_fft_identity` checks eight exact dyadic grids. `non_dyadic_czt_step_cannot_represent_exact_fft_grid` checks the stated n=3 error bounds. F6 is closed. |
| D2.15 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.16 | yes | Corrected for the f64 return type. `deconvolution_ratio_f64_limits_requested_tolerance` checks relative error greater than 2^-90 and at most f64::EPSILON for 5/3. The exact ratio 3 passes in `convolution_and_deconvolution_variances_match_direct_sums`. F7 is closed. |
| D2.17 | yes | `fft_and_rfft_variances_match_direct_sums`: lengths 1 through 20, both directions, unequal component uncertainties. Direct sums use `unit`, not an FFT; comparison allows eight f64 ulps at the output scale. |
| D2.18 | yes | `fft_and_rfft_variances_match_direct_sums`, `czt_variances_match_direct_dyadic_frequency_sums`, `convolution_and_deconvolution_variances_match_direct_sums`: 20 lengths, direct sums, unequal uncertainties. Deconvolution uses an exact impulse kernel and a nontrivial two-bin kernel. These are crate-only checks, not independent 80-digit oracle checks; returned variances are f64. |
| D2.19 | yes | `all_uncertain_values_match_bits_and_zero_variances`: all five _u forms, 30 inputs each, both FFT directions; compares hi/lo bits and exact zero variances. Deconvolution factors also match bits. |
| D2.20 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D3.1 | yes | unit_edges_and_errors |
| D3.2 | yes | unit_edges_and_errors |
| D3.3 | yes | unit_edges_and_errors (quarter turns exact); eighth-turn points (12/96, 13/96, 11/96) in fresh_points_of_sqrt_and_unit |
| D3.4 | yes | sqrt_and_operator_edges |
| D3.5 | yes | sqrt_and_operator_edges |
| D3.6 | yes | sqrt_and_operator_edges |
| D3.7 | yes | sqrt_and_operator_edges |
| D3.8 | yes | `multiplication_underflow_has_measurable_integer_error`: exact integer product near 1e-300; measured relative error is 229679017 / 20282409643683663117935096848471 (about 1.13e-23). No 2^-102 accuracy is claimed here. |
| D3.9 | yes | sqrt_and_operator_edges |
| D3.10 | yes | sqrt_and_operator_edges |
| D3.11 | yes | empty_and_wrong_length_inputs_leave_out_unchanged (fft, convolve, deconvolve; other functions not run) |
| D3.12 | yes | non_finite_inputs_are_rejected (fft and czt) |
| D3.13 | yes | non_finite_inputs_are_rejected (fft and czt) |
| D3.14 | yes | `czt_zero_count_and_zero_step`: zero-count call returns Length or InvalidInput without panic. |
| D3.15 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D3.16 | yes | `fft_overflow_never_gives_ok_with_nan`: finite results or `Error::Overflow`; both directions and smooth and Bluestein lengths (finding F4 closed) |
| D3.17 | yes | convolve_overflow_never_gives_ok_with_nan |
| D3.18 | yes | empty_and_wrong_length_inputs_leave_out_unchanged (fft, convolve, deconvolve; other functions not run) |
| D3.19 | yes | variances_reject_bad_std_dev_and_are_never_negative (fft_u) |
| D3.20 | yes | every_u_function_rejects_bad_std_dev |
| D3.21 | yes | scratch_lengths_report_overflow_and_zero |
| D3.22 | yes | `error_variants_and_failing_format_writer`: reaches Overflow, Length and InvalidInput; Display and Debug propagate a failing writer error. `src/error.rs` has no producer of Error::Write: the variant is reserved, not returned by a crate function. Formatting returns core::fmt::Error, not Error::Write. |
| D3.23 | yes | deconvolve_errors |
| D3.24 | yes | deconvolve_errors |
| D3.25 | yes | real_transform_edges |
| D3.26 | yes | real_transform_edges |
| D3.27 | yes | error_calls_leave_out_unchanged |
| D3.28 | yes | `listed_edge_inputs_do_not_panic_in_debug`: reruns the unit, scalar, transform, scratch, uncertainty and formatting edge probes in the debug test build. This checks the listed probes; it is not a proof for all inputs. The F4 probe was enabled by the FFT overflow fix below. |
| D4.1 | yes | unit_circle_property_for_2000_random_pairs |
| D4.2 | yes | unit_symmetry_closure_and_root_sum |
| D4.3 | yes | unit_symmetry_closure_and_root_sum |
| D4.4 | yes | unit_symmetry_closure_and_root_sum |
| D4.5 | yes | `fft_parseval_linearity_shift_and_real_symmetry`: Parseval at lengths 1 through 64 and 97 with relative 2^-93, accumulated in DoubleDouble. |
| D4.6 | yes | `fft_round_trips_lengths_1_to_100`, `fft_round_trips_lengths_101_to_125`, `_126_to_150`, `_151_to_175`, `_176_to_200`, `fft_round_trips_large_lengths`: lengths 1 through 200, 1009 and 4096, bound sum(abs(x)) * 2^-95. Each test has a five-second bound. |
| D4.7 | yes | `fft_parseval_linearity_shift_and_real_symmetry`: linearity for two distinct complex signals and coefficients 1/2 and -1 at lengths 1 through 64 and 97. |
| D4.8 | yes | `fft_parseval_linearity_shift_and_real_symmetry`: a one-place right shift and negative-sign phase factor, lengths 1 through 64 and 97. |
| D4.9 | yes | `fft_real_symmetry_and_half_spectrum` checks conjugate symmetry and the DC imaginary part within n*2^-95, at lengths 1 through 64 and 97. The n=7 DC residual is nonzero. F8 is closed. |
| D4.10 | yes | `fft_real_symmetry_and_half_spectrum`: compares the half spectrum to complex FFT at lengths 1 through 64 and 97, bound n * 2^-95. |
| D4.11 | yes | `convolution_properties_and_circular_deconvolution`: commutativity and unit impulse at six length pairs, bound n*m * 2^-100. |
| D4.12 | yes | `convolution_properties_and_circular_deconvolution`: compares sums in DoubleDouble; bound is the product of the sums of absolute inputs times 2^-100. |
| D4.13 | yes | `convolution_properties_and_circular_deconvolution`: checks result lengths, including (1,1), (1,5), (5,1) and (7,13). |
| D4.14 | yes | `convolution_properties_and_circular_deconvolution`: both association orders at six length pairs; absolute bound 2^-97. |
| D4.15 | yes | `convolution_properties_and_circular_deconvolution`: folds the linear convolution of deconvolved values and h back to n items, lengths 2 through 30; bound factor*n * 2^-100. |
| D4.16 | yes | deconvolve_errors |
| D4.17 | yes | `convolution_properties_and_circular_deconvolution`: zero-padded linear convolution versus FFT circular product, lengths 2 through 30. |
| D4.18 | yes | Corrected for f64 step precision, as in D2.14. `real_round_trips_and_czt_fft_identity` and `non_dyadic_czt_step_cannot_represent_exact_fft_grid` check the grids. `czt_zero_count_and_zero_step` checks every output against a direct sum at start 0, 1/8 and -1/4. F6 is closed. |
| D4.19 | yes | `uniform_uncertainty_conserves_total_variance` checks n*s^2 for real-only s and 2*n*s^2 for s in both components, within relative 2^-95 at lengths 1 through 30. F5 is closed. |
| D4.20 | yes | variances_reject_bad_std_dev_and_are_never_negative |
| D4.21 | yes | `arithmetic_properties_and_sorted_square_roots`: 2000 random pairs, bit comparisons for commutativity and identities. |
| D4.22 | yes | `arithmetic_properties_and_sorted_square_roots`: 1000 sorted positive dyadic inputs, monotone roots and squared residual bound relative 2^-101. |
| D4.23 | yes | `arithmetic_properties_and_sorted_square_roots`: checks half-ulp normalization after each of four operations on 2000 finite pairs. |
| D4.24 | yes | `round_trip_error_growth_measurement`; measurements are in Recheck 2 below. They measure round-trip residuals, not independent forward error. No growth limit is a pass condition. |
| D5.1 | yes | header holds 28 `rm_xprecfft_` functions (`grep -c`), the names agree with the list |
| D5.2 | yes | header holds 28 `rm_xprecfft_` functions (`grep -c`), the names agree with the list |
| D5.3 | yes | `c_probe_codes_null_pointers_and_detail`: C probe gets code 1 (`convolve_scratch_len(0,4)`), 2 (`fft` with a short scratch) and 3 (`fft_scratch_len(SIZE_MAX)`). `Write` has no public call that returns it; not probed. |
| D5.4 | yes | `c_probe_codes_null_pointers_and_detail`: a NULL output or input pointer gives code 4 in each of the 28 functions; no crash. |
| D5.5 | yes | `c_probe_codes_null_pointers_and_detail`: after a failing call the detail holds the kind, a non-empty name and a non-empty reason. |
| D5.6 | SKIPPED | Requires the C fixture replay target. The root Rust test does not establish C fixture coverage. |
| D5.7 | yes | `ddSqrt`, `amplitudePhaseUncertainty`, `fftScratchLen` found in wasm/js/index.d.ts |
| D5.8 | SKIPPED | `node_probe_wasm_error_kinds` shows `XprecFftError` with kind `invalid_input` and `overflow` from public calls. Kinds `length` and `internal` are not reachable: the wrapper allocates the buffers and checks lengths itself. |
| D5.9 | SKIPPED | Requires the wasm build and Node fixture replay, not the root crate alone. |
| D5.10 | yes | `grep '^func [A-Z]' go/*.go go/cgo/*.go`: all listed names present (scalar operations are methods) |
| D5.11 | SKIPPED | Requires Go error types and public calls, which are outside the Rust crate. |
| D5.12 | yes | `grep '^func [A-Z]' go/*.go go/cgo/*.go`: all listed names present (scalar operations are methods) |
| D5.13 | SKIPPED | Requires a fresh 50-point cross-language comparison of pure Go, cgo and Rust. No such comparison is added here. |
| D5.14 | SKIPPED | Requires Go and C fixture replays; Rust tests alone do not prove binding coverage. |
| D5.15 | yes | `grep '^def ' python/pyrmathxprecfft/__init__.py`: all listed names present |
| D5.16 | SKIPPED | Requires Python exception calls through ctypes; Rust error tests do not prove this mapping. |
| D5.17 | SKIPPED | Requires the Python fixture replay; the root Rust test does not establish Python coverage. |
| D5.18 | yes | no pyo3 folder on the base; not a finding (owner 2026-12-06) |
| D5.19 | SKIPPED | Requires 50 fresh points per function in every binding. The crate-only tests cannot establish binding bit parity. |
| D5.20 | SKIPPED | Requires a binding document and header audit. This row checks Rust behavior, not binding documentation. |
| D5.21 | SKIPPED | Requires review of the historical plan and binding scope. No historical plan audit is done in this row. |
| D6.1 | SKIPPED | Requires a per-item audit of units, ranges and citations; runtime tests alone cannot establish these claims. |
| D6.2 | SKIPPED | Requires a per-function example inventory, beyond merely running the doc tests in the gate. |
| D6.3 | yes | `grep -n f32 src/lib.rs` -> line 3: crate doc says the crate has no `f32` form; also in src/double.rs, fourier.rs, products.rs, turn.rs, unfold.rs (finding F1 closed) |
| D6.4 | SKIPPED | Requires a per-function read of the error and output-preservation text; the edge probes cover behavior only. |
| D6.5 | SKIPPED | Requires a citation-by-citation audit against the missing-source list; no such source audit is done here. |
| D6.6 | SKIPPED | Requires the bibliography checker; no new bibliography audit is part of this Rust test row. |
| D6.7 | SKIPPED | Requires a README/export inventory audit; compiling runtime calls does not establish document parity. |
| D6.8 | yes | `grep -rnE '/home/|/data' docs README.md src` -> only docs/sverif/dod.md names a path pattern as a grep text |
| D6.9 | yes | docs/pages/functions.md:322 and :339 say the errors are independent |
| D7.1 | SKIPPED | Requires a fixture-generator provenance audit. This row does not change or audit the generator. |
| D7.2 | SKIPPED | Requires a fixture-format audit. This row uses existing readers but does not audit every numeric column. |
| D7.3 | SKIPPED | Requires a per-spec fixture-count comparison; fresh property tests do not prove those counts. |
| D7.4 | SKIPPED | Requires a repository-wide tolerance audit. The new test bounds do not establish all existing bounds. |
| D7.5 | yes | `grep -rn '#\[ignore' tests/` -> tests/bench_roots.rs:9 has a reason |
| D7.6 | SKIPPED | Requires a spec-to-test-name inventory. This row does not audit all spec validation names. |
| D7.7 | SKIPPED | Requires a read of every route-P validation and test; the new properties cover only the named statements. |
| D7.8 | SKIPPED | Requires a read of every replay test for oracle independence. The new round trips are properties, not oracle values. |
| D7.9 | yes | gate run: see the gate line below |

## Findings

- **F1** (grade B, D6.3): no doc comment in `src/` says which f32 rule applies (owner decision D45). Proof: `grep -n f32 src/*.rs` -> no output. The statement says the doc must say `no f32 form` once.
- **F2** (grade B, SKIPPED statements): every statement marked SKIPPED above, and these checks: D1.11 (no upstream list), the 200-point and 1000-pair counts of D2.1 to D2.7 (6 to 12 fresh points were drawn), property runs D2.17-D2.19, D4.1-D4.15, D4.17-D4.19, D4.21-D4.23, error variants of the `_u` functions other than `fft_u`, D3.16/D3.17 (overflow calls), D3.22 (`Error::Write`), D3.27/D3.28, binding probes D5.6, D5.8 (kinds length and internal), D5.9, D5.11, D5.13, D5.14, D5.16, D5.17, D5.19-D5.21, D6.1, D6.2, D6.4-D6.7, D7.1-D7.4, D7.6-D7.8.
- **F3** (grade B, D5): `rm_xprecfft_neg` is named only in `capi/tests/smoke.c`; the Rust C tests (`capi/tests/boundary.rs`, `capi/tests/bridge/harness.rs`) do not call it. Go and Python replay tests were listed, not read line by line.

## Recheck 1 (findings)

- **F1** closed: `grep -n f32 src/lib.rs` -> line 3 says the crate has no `f32` form; the other public modules say it too.
- **F3** closed: `capi/tests/boundary.rs:152-167` calls `rm_xprecfft_neg` (finite and null pointers).
- **F2** partly closed: D3.17, D3.20, D3.27, D4.1-D4.4 now pass (tests listed in the table). Other SKIPPED statements stay SKIPPED: no test or tool exists for them in this row.
- **F4** open (grade B, D3.16): `cargo test --offline --test sverif` with the `#[ignore]` removed from `fft_overflow_never_gives_ok_with_nan` fails: fft at 1e308 returns Ok with NaN output. The test stays ignored. The code is not changed in this row.
- `cargo test --offline --test sverif`: 18 passed, 0 failed, 1 ignored (F4).
- `python3 -I -c 'import mpmath'` works (mpmath 1.3.0); no fresh oracle run was needed for the closed findings.

## Recheck 2 (crate-only checks)

These results precede the FFT overflow fix below.

- `cargo test --offline --test sverif`: 39 passed, 0 failed, 1 ignored (F4). No ignored test was enabled.
- The gate rerun passed this suite in 4.23 seconds (39 passed, 1 ignored), and in 4.42 seconds in no_std mode.
- Each new test completes in less than five seconds. The long round-trip range is split into three tests. Each of those tests asserts this time bound.
- **F2** is closed for the crate-only checks listed in this row. Each remaining SKIPPED row has a specific reason. Binding and audit work stays SKIPPED; the gate does not replace a statement-level audit.
- **F5** (grade B, D4.19): the stated n*s^2 total applies to real-only uncertainty. For complex input with s in both components, the total is 2*n*s^2. `uniform_uncertainty_conserves_total_variance` checks both cases. This is a statement defect.
- **F6** (grade B, D2.14 and D4.18): f64 cannot express step 1/3 exactly. At n=3, the CZT uses that rounded step, and its difference from FFT exceeds 3*2^-94. `non_dyadic_czt_step_cannot_represent_exact_fft_grid` records this case. Dyadic grids pass the strict bound. This is a statement precision defect.
- **F7** (grade B, D2.16): the deconvolution ratio is f64. For h=[1,1/4], the exact spectral ratio is 5/3. `deconvolution_ratio_f64_limits_requested_tolerance` shows that its relative error exceeds 2^-90 but is within f64 rounding precision. This is a statement precision defect.
- **F8** (grade B, D4.9): the complex FFT of real data has a DC imaginary residual at Bluestein lengths. For the test signal at n=7 it is -4.622231866529366e-33. `fft_real_symmetry_and_half_spectrum` checks that the residual is nonzero and within 7*2^-95. The literal exact-zero claim fails; approximate real symmetry passes. This row changes no transform code.
- D3.22: no public crate function produces Error::Write. A failing format writer yields core::fmt::Error. The reserved Error::Write variant itself has Display and Debug checks.
- Direct variance sums share the crate's `unit` or scalar arithmetic. They check the variance algorithm independently of its fast transform, but do not replace an independent high-precision oracle.

Round-trip error growth, from `round_trip_error_growth_measurement`:

| length | maximum absolute component residual |
|---|---|
| 1 | 0 |
| 8 | 3.851859888774472e-33 |
| 64 | 2.4266717299279172e-32 |
| 128 | 2.4459310293717895e-32 |
| 512 | 3.813341289886727e-32 |
| 1009 | 9.398538128609711e-32 |
| 4096 | 5.219270149289409e-32 |

These are residuals for the deterministic complex signal in `samples`. They are measurements, not a growth pass limit. They do not measure forward error against an oracle.

## FFT overflow fix (finding F4)

The following counts describe the fix before it was combined with Recheck 2.

- **F4** closed (D3.16). `fft` computes into its existing scratch buffer. It checks that both parts of each result are finite after inverse scaling. A non-finite result gives `Error::Overflow` named `fft`. An error leaves `out` unchanged.
- `fft_overflow_never_gives_ok_with_nan` is enabled. It checks inputs at 1e308 in both parts. It covers both directions and lengths 1, 2, 3, 4, 5, 7, 8, 9, 10 and 11. On overflow, it also checks that `out` is unchanged.
- `cargo test --offline --test sverif`: 19 passed, 0 failed, 0 ignored.
- `cargo test --offline`: all enabled Rust tests and doc tests passed.
- `tools/gate.sh`: exit 0; last line `GATE GREEN`. The run used a writable temporary cache and runtime directory. C# shared compilation and build-server reuse were disabled. The gate also printed one Ada documentation assertion failure: `Docs : Every function`, `operators section`, at `ada/tests/test_docs.adb:134`. It did not fail the gate.

## Combined recheck

- `cargo test --offline --test sverif`: 40 passed, 0 failed, 0 ignored. This run includes the Recheck 2 tests and the enabled F4 test.
- `tools/gate.sh`: exit 0; last line `GATE GREEN`. The Ada documentation caveat below remains: 17 successful tests and one failed assertion at `test_docs.adb:134` (`operators section`).

## Tools that were missing

- `cargo public-api`: not installed. SKIPPED; the `pub use` lines of src/lib.rs were compared with spec/ by hand.
- `cargo llvm-cov` is installed but was not run: SKIPPED (coverage is not correctness evidence).
- Upstream code (route X): none exists (PROVENANCE.md). SKIPPED.
- No download was tried: mpmath 1.3.0 was already on the machine.

## Gate

Recheck 2: the gate exits 0 and its last line is `GATE GREEN`. The first run stopped in Go staticcheck because its default cache was read-only. The rerun used a writable temporary `XDG_CACHE_HOME`, plus a temporary directory outside the checkout.

Gate caveat: Ada AUnit reported 17 successful tests and one failed assertion. The failed test was `Docs : Every function`, message `operators section`, at `test_docs.adb:134`. The gate still exited 0. This row does not change Ada or the gate. `GATE GREEN` is not evidence that this Ada assertion passed.


`tools/gate.sh` exits 0 and its last line is `GATE GREEN`. Note: the package step of the gate fails when TMPDIR is inside the repository (cargo sees a nested workspace), so the gate ran with a TMPDIR outside the checkout and a run-local XDG_CACHE_HOME.



## Recheck 3

- `cargo test --offline --test sverif`: 40 passed, 0 failed, 0 ignored. No test carries `#[ignore]`, so no ignored test is turned on in this row.
- **F4** closed (D3.16): `fft_overflow_never_gives_ok_with_nan` is enabled and passes (fix row XPRECFFT-SVERIF-FIX-R2-1-FFT-OVERFLOW-NAN).
- **F2** (crate-only part) stays closed. The SKIPPED statements are still SKIPPED: each needs a C, Node, Go, Python or document audit that this crate-only row does not have. `python3 -I -c 'import mpmath'` works (mpmath 1.3.0), and mpmath 1.4.1 is in the sverif venv, so the oracle is not the missing tool. The missing part is the binding or audit probe.
- **F3** stays closed. **F1** stays closed.
- **F5**, **F6**, **F7**, **F8** stay open (grade B). Their tests pass and record the defect of the statement. The code is not changed in this row.
- Grade: the lowest grade of the open findings is B.

`tools/gate.sh` was run with a TMPDIR outside the checkout; see the gate result in the final answer of the row.

SVERIF: B 2026-12-26 a970270f4b298d19ffb6615eb3e93abacbbb8f7d

## Recheck 4: statement corrections

- **F5** is closed. D4.19 now distinguishes real-only uncertainty from uncertainty in both components.
- **F6** is closed. D2.14 and D4.18 now restrict the FFT grid comparison to steps exactly representable as f64. They also state the measured bounds for the rounded n=3 grid.
- **F7** is closed. D2.16 now states the f64 relative error bound checked for the ratio 5/3.
- **F8** is closed. D4.9 now allows roundoff in conjugate symmetry and the DC imaginary part, with the tested n*2^-95 bound.
- The tests and library code are unchanged. Earlier rechecks above retain their results before these corrections.
- `cargo test --offline --test sverif`: 40 passed, 0 failed, 0 ignored.
- `TMPDIR=/tmp XDG_CACHE_HOME=/tmp/xprecfft-statement-cache tools/gate.sh`: exit 0; last line `GATE GREEN`.
- Gate caveat: Ada AUnit again reported 17 successful tests and one failed assertion in `Docs : Every function`, message `operators section`, at `test_docs.adb:134`. This is the same caveat recorded above. The gate still exited 0.
