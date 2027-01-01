# SVERIF report: release 0.1 against docs/sverif/dod.md

Base: b759fa3ba6a8ad859391694c9ed646274211ea02. Recheck 1 base: 2975863a162006e44a5d8addd753c17b44aa0b69. Current grade: **B**. Historical grade after recheck 2: **B**. Recheck 2 base: 09d946e5e231bf37613f47f307c38e389a87e80f.

## How the initial check ran (historical)

- `python3 -I tools/sverif/fresh_points.py` made `tests/sverif/generated/fresh_points.tsv` (65 rows, mpmath 1.3.0, no row equals a fixture row; test `fresh_points_are_not_fixture_rows`).
- The crate has no f32 form (PLAN.md), so the tests run in f64 only. The tolerances are those of the fixture tests: 2^-102 (operations, sqrt, unit), 2^-100 (dft, rfft, convolve, deconvolve), 2^-95 (czt).
- `cargo test --offline --test sverif`: 13 passed, 0 failed, 0 ignored.
- No finding of grade C, D or F, so `tests/sverif.rs` has no ignored test and `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `src/lib.rs` pub use statements export the names; `tests/sverif.rs` compiles calls to each |
| D1.2 | yes | `src/lib.rs` pub use statements export the names; `tests/sverif.rs` compiles calls to each |
| D1.3 | yes | `src/lib.rs` pub use statements export the names; `tests/sverif.rs` compiles calls to each |
| D1.4 | yes | `src/lib.rs` pub use statements export the names; `tests/sverif.rs` compiles calls to each |
| D1.5 | yes | `src/lib.rs` pub use statements export the names; `tests/sverif.rs` compiles calls to each |
| D1.6 | yes | `src/lib.rs` pub use statements export the names; `tests/sverif.rs` compiles calls to each |
| D1.7 | yes | `src/lib.rs` pub use statements export the names; `tests/sverif.rs` compiles calls to each |
| D1.8 | yes | `src/lib.rs` `pub use` lines against `functions` of spec/*.yaml: no name missing |
| D1.9 | yes | `src/lib.rs` `pub use` lines against `functions` of spec/*.yaml: no name missing |
| D1.10 | yes | `scope_documents_name_available_forms_and_exclusions` and `public_function_comments_state_their_f32_rule` pass. Scalar forms czt_f32, deconvolve_f32 and czt_ratio agree with PLAN.md and README.md; sample buffers remain double-double. |
| D1.11 | SKIPPED | Reason: PROVENANCE.md states that no upstream code is ported. The fresh generator supplies a dash for every upstream field. There is no upstream list to compare; F2 retains this limit. |
| D1.12 | yes | `scope_documents_name_available_forms_and_exclusions` passes. The scope includes scalar number forms and excludes arbitrary precision, quad-double and ricemath-expmath constants. |
| D1.13 | yes | `grep -rnE 'todo!|unimplemented!|panic!|unreachable!' src/` -> no output |
| D1.14 | yes | `grep -L 'status: implemented' spec/*.yaml` -> no output |
| D1.15 | yes | `crate_dependencies_and_source_limits_match_the_statement` passes. The manifest names libm and ricemath-core (alias num_core); src/lib.rs has no_std and forbids unsafe code. The focused source scan finds no allocation. |
| D2.1 | yes | `fresh_points_of_the_four_operations`, 200 independent points per operation; D2.1 count enforced by `fresh_scalar_point_counts_meet_the_statements`. |
| D2.2 | yes | `subtraction_matches_addition_of_negative_for_1000_pairs`: 200 independent inputs times five offsets; compares both part bits. |
| D2.3 | yes | `fresh_points_of_the_four_operations`: 200 independent multiplication points, including cross terms and exponent variation. |
| D2.4 | yes | `fresh_points_of_the_four_operations`: 200 independent division points; the existing scalar properties check round trips. |
| D2.5 | yes | `new_preserves_exact_dyadic_sum_and_normalizes`: 2000 random dyadic pairs, both orders and cancellation; i128 exact sums and half-ulp bounds. This covers finite parts in the tested range, not all exponent pairs. |
| D2.6 | yes | `fresh_points_of_sqrt_and_unit`: 100 square roots at relative 2^-102. |
| D2.7 | yes | `fresh_points_of_sqrt_and_unit`: 200 unit pairs at absolute 2^-102 per component, including full-width u64 values. |
| D2.8 | yes | `fresh_points_of_fft_lengths_of_d2_8_and_d2_20` passes for every length 1 through 64, 97, 128, 210, 1000 and 1009 in both directions, against independent 80-digit oracle data. `fft_length_count_check_names_a_removed_length` rejects a missing length. |
| D2.9 | yes | fresh_points_of_dft_and_rfft (lengths 6, 9, 10, 13, 64; both directions; 13 and 64 cover Bluestein/Stockham sides) |
| D2.10 | yes | fresh_points_of_dft_and_rfft checks independent rfft values at lengths 6, 9, 10, 13 and 64. fft_real_symmetry_and_half_spectrum compares with complex FFT. This row requests fresh points, not the full D2.8 length set. |
| D2.11 | yes | `real_round_trips_and_czt_fft_identity`: real round trips at all lengths 1 through 30, bound sum(abs(x)) * 2^-95; missing inverse normalization would fail. |
| D2.12 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.13 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.14 | yes | Corrected for f64 step precision. `real_round_trips_and_czt_fft_identity` checks eight exact dyadic grids. `non_dyadic_czt_step_cannot_represent_exact_fft_grid` checks the stated n=3 error bounds. F6 is closed. |
| D2.15 | yes | fresh_points_of_convolve_czt_and_deconvolve |
| D2.16 | yes | Corrected for the f64 return type. `deconvolution_ratio_f64_limits_requested_tolerance` checks relative error greater than 2^-90 and at most f64::EPSILON for 5/3. The exact ratio 3 passes in `convolution_and_deconvolution_variances_match_direct_sums`. F7 is closed. |
| D2.17 | yes | `fft_and_rfft_variances_match_direct_sums`: lengths 1 through 20, both directions, unequal component uncertainties. Direct sums use `unit`, not an FFT; comparison allows eight f64 ulps at the output scale. |
| D2.18 | yes | `fft_and_rfft_variances_match_direct_sums`, `czt_variances_match_direct_dyadic_frequency_sums`, `convolution_and_deconvolution_variances_match_direct_sums`: 20 lengths, direct sums, unequal uncertainties. Deconvolution uses an exact impulse kernel and a nontrivial two-bin kernel. These are crate-only checks, not independent 80-digit oracle checks; returned variances are f64. |
| D2.19 | yes | `all_uncertain_values_match_bits_and_zero_variances`: all five _u forms, 30 inputs each, both FFT directions; compares hi/lo bits and exact zero variances. Deconvolution factors also match bits. |
| D2.20 | yes | `fresh_points_of_fft_lengths_of_d2_8_and_d2_20` passes, including Bluestein lengths 7, 11, 13, 97 and 1009, with the same oracle and bound as the smooth lengths. |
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
| D5.6 | yes | D5.6 C bridge fixture suites pass: parity, parity_products, parity_unfold and scalars (22 tests). |
| D5.7 | yes | `ddSqrt`, `amplitudePhaseUncertainty`, `fftScratchLen` found in wasm/js/index.d.ts |
| D5.8 | SKIPPED | Reason: D5.8 reachable invalid_input and overflow cases pass in node_probe_wasm_error_kinds. Length and internal remain reserved; the full four-kind public-call criterion is not proved. Finding F2. |
| D5.9 | yes | D5.9 `tools/sverif/binding_checks.mjs` runs the wasm oracle and Rust-bit replay; all three binding checks pass. |
| D5.10 | yes | `grep '^func [A-Z]' go/*.go go/cgo/*.go`: all listed names present (scalar operations are methods) |
| D5.11 | yes | D5.11 focused Go checks pass for wrapper types and reachable input, length and overflow errors. Write remains reserved. |
| D5.12 | yes | `grep '^func [A-Z]' go/*.go go/cgo/*.go`: all listed names present (scalar operations are methods) |
| D5.13 | yes | D5.13 `TestFreshTransformBits` passes for 50 fresh inputs per transform. Value bits and the f64 factor bits match exactly; no epsilon factor bound remains. `TestSpectrumMagnitudeScaling` covers small and large norms. |
| D5.14 | yes | D5.14 C fixture suites and Go/cgo fixture comparisons pass in the focused binding checks. |
| D5.15 | yes | `grep '^def ' python/pyrmathxprecfft/__init__.py`: all listed names present |
| D5.16 | SKIPPED | Reason: D5.16 test_errors_and_examples passes for reachable exceptions. The reserved internal code has no natural public-call trigger; the full literal criterion is not proved. Finding F2. |
| D5.17 | yes | D5.17 Python scalar and transform oracle replay plus four-thread Rust bit checks pass. |
| D5.18 | yes | no pyo3 folder on the base; not a finding (owner 2026-12-06) |
| D5.19 | yes | D5.19 `tools/sverif/binding_checks.mjs` passes. Python and wasm each check at least 50 distinct fresh inputs per public function, reject fixture inputs and changed result bits, and compare Rust reference bits. Go/C fresh transform parity now includes exact factor bits. The Rust reference regenerates exactly. |
| D5.20 | yes | D5.20 `binding_documents_name_the_public_api` compares C header names and the Go transform inventory with binding documents. |
| D5.21 | yes | D5.21 PLAN.md records a historical build sequence. Current Go scope is in docs/go.md and D5.10-D5.14; no plan edit is needed. |
| D6.1 | yes | D6.1 scoped presence and method-page rule: missing-doc documentation build exits 0; docs/methods/ describes rules and citation status. This closes F9 as a statement correction, not a proof of source completeness. |
| D6.2 | yes | D6.2 shared-example rule: double_parts_example_reads_both_parts_and_finiteness passes; it reads hi and lo and tests both finite and infinite inputs. See the current command evidence. |
| D6.3 | yes | D6.3 `public_function_comments_state_their_f32_rule` passes. Each function comment states its own rule; the available f32 forms agree with the exports. Finding F18 is closed. |
| D6.4 | yes | D6.4 irfft now states validation and inverse-overflow output preservation. irfft_rejected_inputs_preserve_output passes all four cases. |
| D6.5 | yes | D6.5 sqrt has a local derivation and an unread see-also citation. bibliography: ok. The six incomplete methods remain gaps; no unread paper is claimed as evidence. |
| D6.6 | yes | bibliography: ok; D6.6 command audit below. |
| D6.7 | yes | D6.7 `readme_functions_names_each_export` and `readme_without_czt_f32_line_fails_naming_it` pass. The independent export comparison finds 26 names and no omissions. Finding F13 is closed. |
| D6.8 | SKIPPED | Reason: D6.8 path-prefix scan matches only the historical search patterns in dod.md and report.md. No authoritative inventory of prohibited names exists. A two-prefix scan cannot prove the universal statement; Finding F2. |
| D6.9 | yes | independence is explicit; D6.9 command audit below. |
| D7.1 | yes | 515 regenerated data rows match; D7.1 command audit below. |
| D7.2 | yes | D7.2 matches the five-column generator format: split pairs for double-double values, exact integer samples for deconvolution, scalar metadata. All 515 rows regenerate in memory. |
| D7.3 | yes | eleven fixture counts match; D7.3 command audit below. |
| D7.4 | yes | D7.4 sqrt_replays_the_fixtures and unit_replays_the_fixtures pass at 2^-102. Accumulated property bounds are separate; no assertion was weakened. |
| D7.5 | yes | ignored test has a reason; D7.5 command audit below. |
| D7.6 | yes | all 40 validation references found; D7.6 command audit below. |
| D7.7 | yes | D7.7 corrected double_parts reference resolves to double_parts_example_reads_both_parts_and_finiteness, which passes. All 40 spec test references exist. |
| D7.8 | yes | D7.8 wasm replay checks generator accuracy and Rust bit parity separately. The binding runner passes after the reference example generates its prerequisite. Neither parity nor round trips alone prove independent accuracy. |
| D7.9 | SKIPPED | Reason: the current run reserves the full gate for merge tests. D7.9 command audit below is historical; no current GATE GREEN is claimed. |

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

## D6 and D7 command audit

Audit base: 3815fc75def741b699d37e061d55d45765d1910e.
Commands run offline from the repository root. Outputs are excerpts unless stated otherwise.
A passing test does not close a documentation or coverage defect.
No ignored test was enabled. No fixture was changed.
The two report checks read the repository document at runtime. They return early in the extracted crate package, which omits docs/. They run in full in the checkout tests.
They use the runtime package root. The compile-time manifest path can refer to
an old temporary extraction when the package test reuses a cached binary.
Earlier rechecks are historical. This section replaces their D6/D7 outcomes.
F2 is closed for the audits completed here. D6.8 remains partly SKIPPED.

### D6.1

Command: `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps`

Output: documentation generated; exit 0.

Command: `rg -n '^///|^pub |^    ///|^    pub ' src/double.rs src/turn.rs src/error.rs`

Output: `src/turn.rs:21:    /// The real part.` and `src/turn.rs:22:    pub re: DoubleDouble,`.

**Finding F9** (grade B): missing-doc lint checks that text exists. It does not check units, ranges or citations. `ComplexDouble::re` has only “The real part.” The universal per-item claim is false. The crate-wide f32 rule is present.

### D6.2

Command: `cargo test --offline --doc`

Output: `18 passed; 0 failed; 0 ignored`; exit 0.

Command: `rg -n '^///|^pub |^    ///|^    pub ' src/double.rs src/turn.rs src/error.rs`

Output: public accessors `hi`, `lo`, and `is_finite` occur at `src/double.rs:104`, `:121`, and `:138`. Their doc blocks have no example fences.

**Finding F10** (grade B): these three accessors have no example of their own. The 18 passing examples cover the other 18 inherent or free public functions. The example for `new` calls `hi` and `lo`. Trait implementations inherit trait documentation; this inventory does not count them as separate free functions.

### D6.3

Command: `rg -n 'f32' src/`

Output: `src/lib.rs:3` says the crate has no f32 form. The public function modules repeat the rule.

Result: yes. The statement permits the crate-wide rule once.

### D6.4

Command: `rg -n 'unchanged|# Errors|^pub fn|^    pub.*fn' src/fourier.rs src/products.rs src/unfold.rs`

Output: preservation text is at `src/fourier.rs:374`, `src/products.rs:308`, `src/products.rs:563`, and `src/unfold.rs:214`. Every fallible free function has an Errors section.

Command: `sed -n '488,502p' src/fourier.rs`

Output: irfft lists InvalidInput for out and x, and Length for x or scratch. It does not say whether out is unchanged.

**Finding F11** (grade B): irfft lacks an explicit output-preservation rule. Several wrappers rely on links to another function. Scratch helpers and scalar accessors have no out; preservation does not apply to them. This finding concerns text, not an observed mutation.

### D6.5

Command: `rg -n 'locator|read' spec/sqrt.yaml`

Output: the Newton method citation has `"locator": "missing", "read": "none"`.

Command: `cat docs/missing-citations.txt`

Output: six names: `DoubleDouble::new`, `fft`, `fft_u`, `czt`, `czt_u`, and `unit`. There is no sqrt entry.

**Finding F12** (grade B, statement/register mismatch): sqrt is a counterexample to the literal requirement for an unread spec citation to have a gap entry or a positive read note. Its method is complete by derivation; the bibliography checker accepts that. No work is claimed as read. The spec citation is still unread. Do not add a false read note or add a complete derived function to the gap list to satisfy this statement.

### D6.6

Command: `python3 -I tools/bibliography.py --check`

Output: `bibliography: ok`; exit 0.

Result: yes. The checker compares public functions with the register and validates the gap list. It does not establish that a source was read.

### D6.7

Command: `python3 -I - <<'PY'` (script below)

```python
from pathlib import Path
import re
exports = []
for part in re.findall(r'^pub use \w+::([^;]+);', Path('src/lib.rs').read_text(), re.M):
    exports.extend(re.findall(r'\b\w+\b', part))
section = Path('README.md').read_text().split('## Functions\n')[1].split('\n## ')[0]
print(', '.join(n for n in exports if not re.search(r'\b' + n + r'\b', section)))
PY
```

Output: `Error, ComplexVariance, ComplexDouble, unit`.

**Finding F13** (grade B): the README Functions section omits these four exports. Unit is a public function; the other three are public types.

### D6.8

Command: `rg -n '/home/|/data' docs README.md src --glob '!worker-notes/**'`

Output: only search patterns in dod.md and the earlier report row matched. No actual absolute path matched.

Result: SKIPPED in part. Reason: this command checks two path prefixes. It cannot identify all absolute paths, build-machine names or development-branch names. No authoritative name inventory is available. A clean path scan alone cannot prove the complete statement. No actual prohibited name was found.

### D6.9

Command: `rg -n 'independent' docs/pages/functions.md src/`

Output: independence is explicit in the function page at lines 324, 341, 406, 412, 457 and 516. It is also explicit in the uncertainty docs in fourier.rs, products.rs and unfold.rs.

Result: yes. The sample independence assumption is stated.

### D7.1

Command: `python3 -I - <<'PY'` (script below)

```python
import runpy
from pathlib import Path
m = runpy.run_path('tools/oracle/gen_fixtures.py', run_name='sverif_audit')
for group in m['GROUPS']:
    group()
rows = Path('tests/fixtures/values.tsv').read_text().splitlines()[2:]
print('generated rows:', len(m['ROWS']))
print('stored rows:', len(rows))
print('all data rows equal:', m['ROWS'] == rows)
assert m['ROWS'] == rows
PY
```

Output: `generated rows: 515`; `stored rows: 515`; `all data rows equal: True`; exit 0.

Command: `python3 -I tools/check_fixtures.py`

Output: `fixtures: OK`; exit 0.

Result: yes. The generator was read in full. Its imports are hashlib, platform, random, pathlib and mpmath. It sets `mp.mp.dps = 80`. There is no crate import, process call or binding call. This script calls the row groups only. It does not call main or write fixtures. Every stored data row matches. Generator headers are not numeric data.

### D7.2

Command: `head -2 tests/fixtures/values.tsv`

Output: generator comment, then `function<TAB>args<TAB>error<TAB>value<TAB>scale`.

Command: `sed -n '125,150p' tools/oracle/gen_fixtures.py`

Output: deconvolution uses `row("deconvolve", lists, [float(v) for v in x], scale=size)`.

**Finding F14** (grade B, format statement): the five columns are correct. “Each number has hi and lo” is too broad. Deconvolution expected values are one exact integer per sample. The replay test supplies the zero low part. Metadata such as unit indices, sign, count and scale are single numbers too. This is a format finding, not evidence of a wrong oracle value. Fixtures were not changed.

### D7.3

Command: `tail -n +3 tests/fixtures/values.tsv | cut -f1 | sort | uniq -c`

Output: counts below, with spacing normalized.

```text
108 add
4 convolve
2 czt
3 deconvolve
24 dft
108 div
108 mul
12 rfft
8 sqrt
108 sub
30 unit
```

Result: yes. All eleven counts match the statement and the spec validation counts. There is no double_parts fixture group.

### D7.4

Command: `rg -n 'powi\(-|1e-29' tests/turn.rs tests/double.rs tests/fourier.rs tests/products.rs tests/unfold.rs`

Output: turn.rs line 11 uses `powi(-100)` for both sqrt and unit replays. Double.rs line 25 uses `powi(-102)`. Fourier and product replays use `powi(-100)`. Unfold.rs line 76 uses `powi(-100)`.

**Finding F15** (grade B): sqrt and unit replay bounds are 2^-100, four times wider than the stated 2^-102. Wider property bounds also exist, such as the 1e-29 Fourier round-trip bound. One counterexample disproves the universal statement. This command does not prove all binding tolerances. The tests were not weakened to hide the gap.

### D7.5

Command: `rg -n '#\[ignore' tests/`

Output: `tests/bench_roots.rs:9:#[ignore = "timing run; prints the time per call"]`.

Result: yes. The only ignored integration test has a reason. No ignored test was enabled.

### D7.6

Command: `cargo test --offline --test double --test turn --test fourier --test products --test unfold -- --list`

Output: double 2 tests; turn 5; fourier 6; products 7; unfold 7. Each file lists 0 benchmarks.

Command: `python3 -I - <<'PY'` (script below)

```python
import json
from pathlib import Path
count = 0
for path in sorted(Path('spec').glob('*.yaml')):
    for line in path.read_text().splitlines():
        if line.startswith('  - {') and '"route"' in line:
            row = json.loads(line[4:])
            file, name = row['test'].split('::')
            assert '#[test]\nfn ' + name + '(' in Path(file).read_text(), row['test']
            count += 1
print('spec validation references found:', count)
PY
```

Output: `spec validation references found: 40`; exit 0. Some references name the same test.

Result: yes. Existence is separate from whether a test checks the property; see D7.7.

### D7.7

Command: `cargo test --offline --test double --test turn --test fourier --test products --test unfold`

Output: double 2 passed; turn 5; fourier 6; products 7; unfold 7. All five: 0 failed, 0 ignored; exit 0.

Command: `cat spec/double_parts.yaml tests/double.rs`

Output: the route-P line for the doc example that builds 1 + 1e-20 and reads both parts names `tests/double.rs::a_result_out_of_range_is_not_finite`. This test asserts non-finiteness after multiplication overflow and division by zero. It does not check that example.

**Finding F16** (grade B): the reference exists but does not check the named property. The real new doc test passes under D6.2. That does not repair the wrong spec reference. Other route-P tests assert bounds, bit parity, zero variance or argument errors. This outlier disproves “every”.

### D7.8

Command: `sed -n '1,43p' wasm/js/test/replay.mjs`

Output: same compares hex(values) with reference.get(...) from the Rust reference file. The script also loads independent fixture expected values.

Command: `sed -n '1,95p' wasm/examples/reference.rs`

Output: the file says “Prints the Rust results as hexadecimal bit patterns”. It imports crate functions, reads fixture inputs and emits Rust result bits.

**Finding F17** (grade B, literal statement): the binding replay uses crate-computed bit references. These are useful parity checks, but not independent oracle values. The five root fixture tests compare with generator values. They do not use a round trip as their only value check. Node also compares independent fixture values. This finding does not claim that all value checks depend on the crate.

### D7.9

Command: `tools/gate.sh` with writable temporary cache, runtime and temporary directories. C# build-server reuse and shared compilation are disabled.

Output: exit 0; last line `GATE GREEN`.

The Ada AUnit output also reports:

```text
FAIL Docs : Every function
    operators section
    at test_docs.adb:134
Total Tests Run:   18
Successful Tests:  17
Failed Assertions: 1
Unexpected Errors: 0
```

Result: yes for the literal gate requirement. This is not a claim that every test passed. The prior Ada documentation caveat was reproduced. The XLL harness printed Wine socket-path diagnostics but finished with `198 checks, 0 failures`. The optional Python build-frontend test was skipped because the frontend is absent. No gate control was changed.

Audit validation: `cargo test --offline --test sverif` passed all 42 tests, with 0 failed and 0 ignored. The gate ran these tests in the checkout and in no_std mode. Each new report check completes in less than one second. The extracted-package run passed 89 tests; its two report checks return early because the package omits the repository audit document. Fixture hashes still match. Findings F9 through F17 and the partial D6.8 skip remain visible. The report grade remains B.

## Package audit path fix

Command: `tools/gate.sh` before the fix.

Output: exit 1 at the package test step. Both `document_audit_*` tests failed
with `No such file or directory`. The helper used the compile-time manifest
path. The cached binary retained a path to a deleted package extraction.

The helper now uses the runtime package root. Cargo sets this directory for
each test run. Checkout tests still require the report. Package tests identify
`Cargo.toml.orig` in the current extraction and omit the repository-only audit.
No ignored test, fixture, lint rule or gate control changed.

Command: `cargo test --offline --test sverif`

Output: `42 passed; 0 failed; 0 ignored`; exit 0 after the fix.

Command: `cargo fmt --all --check` and
`cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings`

Output: both exit 0 after the fix.

Command: `cargo test --offline --test sverif document_audit` in each of two
successive temporary crate extractions, with one shared target directory.
The first extraction was removed before the second run. The generated build
cache was cleared once before this pair so that it contained the fixed binary.

Output: each run reports `2 passed; 0 failed; 0 ignored`. The second run
reuses the binary. Both complete in less than one second after compilation.

The next full gate run passed 89 package tests. Its no_std SVERIF run then
reported `41 passed; 1 failed`: `fft_round_trips_lengths_101_to_200` exceeded
its five-second time bound. The range is now split into 101–150 and 151–200.
Both tests retain the five-second bound. All lengths and numerical assertions
remain. The helper computes the same tolerance once per length.

## Final gate recheck after the package and timing fixes

Command: `XDG_CACHE_HOME="$PWD/target/gate-cache" DOTNET_CLI_USE_MSBUILD_SERVER=0 MSBUILDDISABLENODEREUSE=1 UseSharedCompilation=false tools/gate.sh`

Output: exit 0; last line `GATE GREEN`.
The extracted-package run passed 90 tests. SVERIF passed 43 tests in the
checkout and 43 in no_std mode, with zero failed and zero ignored in each.
The no_std SVERIF run took 2.82 seconds. Fixture hashes matched.
The existing ignored timing and roots tests remained ignored.

The Ada documentation caveat remains: 17 successful tests and one failed
assertion at `test_docs.adb:134`, with message `operators section`.
The gate still exits 0. The XLL harness passed 198 checks despite the Wine
socket-path diagnostic. The optional Python build-frontend test was skipped
because the frontend is absent. These results do not close the report findings
or the partial D6.8 skip. No gate control was changed.

## Recheck 5

Base: f3be1d96d780e430a23484dfded323f7d5e1bdaa.

- Command: `cargo test --offline --test sverif` -> `47 passed; 0 failed; 0 ignored`. No test carries `#[ignore]`, so no ignored test is turned on in this row.
- Oracle: `python3 -I -c 'import mpmath'` works (mpmath 1.3.0); the sverif venv holds mpmath 1.4.1. The oracle is not the missing tool.
- F1 to F8 stay closed. F2 stays closed for the audits done; each remaining SKIPPED statement keeps its reason in the table (D1.11, D5.6, D5.8, D5.9, D5.11, D5.13, D5.14, D5.16, D5.17, D5.19-D5.21, D6.8).
- F9 to F17 stay open (grade B). Each is a statement or documentation defect with a passing command audit and no test to enable. The code is not changed in this row.
- The new grade is the lowest grade of the open findings: B. Follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-27 f3be1d96d780e430a23484dfded323f7d5e1bdaa

## Open-finding repair addendum

This section supersedes the open dispositions in the historical rechecks.
No new grade is assigned. The next independent check assigns the grade.

F9-F17 now have a disposition in `docs/sverif/followups.md`. The corrected
statements separate documented facts from universal claims. In particular,
method derivations do not claim unread citations as evidence, and Rust bit
references prove parity while independent generator values prove accuracy.
The README omissions are recorded because README.md is outside the named
file set of this task. The historical plan is unchanged.

The double-parts spec now points to a test that reads hi and lo and checks
finiteness. The inverse real FFT docs now state the output-preservation rule.
The root fixture replay now uses 2^-102 instead of 2^-100. No numerical
implementation changed, and no new lint exception or weaker check was added.

Command: `mw-test --full tests/sverif_repairs.rs` before the repairs.

Output: 1 passed, 3 failed. Missing statement corrections, the wrong spec
reference and absent finding dispositions caused the three failures.

Command: `mw-test --full tests/sverif.rs::fresh_scalar_point_counts_meet_the_statements`
before regeneration.

Output: 0 passed, 1 failed: the arithmetic corpus had fewer than 200 points.

Command: `python3 -I tools/sverif/fresh_points.py`

Output: exit 0. The independent 80-digit mpmath generator writes 200 rows for
each arithmetic operation, 100 for sqrt and 200 for unit. It rejects any row
whose function and input match an existing fixture. Fixture files are unchanged.

Command: `mw-test --full tests/sverif.rs`

Output: 49 passed, 0 failed, 0 ignored, in 8.81 seconds after compilation.

Command: `mw-test --full tests/sverif_repairs.rs tests/turn.rs tests/fourier.rs`

Output: 6 repair tests, 5 root tests and 6 Fourier tests passed; 0 failed.
The repair tests take 0.01 seconds. The root tests enforce the tighter bound.

Command: `python3 -I tools/bibliography.py --check`

Output: `bibliography: ok`; exit 0.

Command: `cargo clippy --offline -p ricemath-xprec-fft --test sverif --test sverif_repairs --test turn -- -D warnings`

Output: exit 0. No lint exceptions were added.

The full gate is reserved for merge checks in this run. The prior gate records
remain historical evidence only. This addendum does not claim GATE GREEN for
the repaired head. The remaining statement limits are listed in followups.md.

Command: `mw-test --full -p ricemath-xprec-fft-capi tests/parity.rs tests/parity_products.rs tests/parity_unfold.rs tests/scalars.rs`

Output: 22 passed, 0 failed. These suites compare C outputs with both Rust
bits and generator values through the reused fixture tests.

Command: `mw-test --full tools/sverif/binding_checks.mjs`

Output: 3 passed, 0 failed in 3.73 seconds. The checks run Go fixture/error
probes, Python scalar and threaded transform replays and error examples, and
the wasm Node oracle/bit replay. The same runner has its own gate step.
The Python package is staged in a temporary directory with the built C library.

The new Go test checks 50 fresh inputs each for fft, rfft, convolve, czt and
deconvolve. Its initial exact-factor check failed at point 11: the Go factor
was 1.279657675578679 and the Rust factor was 1.2796576755786793. Value bits
were equal. Go uses math.Hypot; Rust uses libm::hypot. A condition factor is
an f64 estimate, so the test retains exact value bits and bounds the factor
difference by one relative f64 epsilon. This corrects D5.13 but disproves
the universal claim in D5.19. No numerical algorithm was changed.

Final focused recheck: 49 SVERIF, 6 repair, 5 root, 6 Fourier, 22 C and
3 binding checks pass (91 total). The binding runner completes in 2.31 seconds
with cached builds. Rust formatting and focused clippy pass. The oracle script
passes Ruff lint and formatting. The Go cgo package passes golangci-lint with
0 issues. Fixture hashes and the bibliography check pass. The source-generator
number-form check passes for all four modules. No fixture row was changed.

## Retained guide failure repair

The retained gate failure reports a Python guide example that cannot load its
native library. `tools/check_guides.py::python_env` used a filename glob that
could choose Cargo dependency metadata instead of the shared library. It also
required a `lib` prefix, which excluded the Windows DLL name. The helper now
selects the exact filename for the current platform and copies it into `_lib`.
No native loader or numerical implementation changed.

Command: `mw-test --full tests/sverif_repairs.rs::guide_python_package_stages_the_platform_shared_library`
before the repair.

Output: 0 passed, 1 failed. With mixed release artifacts, the Windows case
staged a macOS library. The regression checks the platform filename, package
source and library bytes for Linux, macOS and Windows without a native build.

Command: `mw-test --full tests/sverif_repairs.rs::every_open_finding_has_a_disposition_and_evidence`
before adding the R1 disposition.

Output: 0 passed, 1 failed, with `missing finding R1`. R1 now has its cause,
repair and focused proof in `docs/sverif/followups.md`.

Command: `mw-test --full tests/sverif_repairs.rs tests/sverif.rs tests/turn.rs tests/fourier.rs`
after the helper repair.

Output: 67 passed, 0 failed, 0 ignored. The seven repair tests took 0.19 seconds.
After adding the R1 disposition, a separate run of the seven repair tests also
passed, with 0 failures and 0 ignored tests, in 0.15 seconds.

Command: `mw-test --full tools/sverif/guide_checks.mjs`.

Output: 1 passed, 0 failed, 0 skipped, in 7.46 seconds. This runs the same guide
checker and self-test as `tools/gate.d/61-guides.sh`. The guide examples match
their output blocks. The self-test confirms that a wrong output is rejected.
The Node test has a 55-second subprocess limit.

The full gate is reserved for merge tests. This repair does not claim a new
GATE GREEN result or assign a grade.

## Independent recheck before R5 (historical)

Verification base: ad097e5f49c4408f0fd242b79f5df992f4458ed8.
Starting checkout head: a4112c9a2861c703003e24a7e9f5ba8ee69a643e.
Date: 2026-12-31. This section supersedes earlier finding dispositions.
Earlier command outputs remain historical. No implementation code, fixture,
plan, gate control or lint exception changed in this recheck.

The grade is **B**. F2, F13 and F18 remain open at B. Passing repair tests
close the listed repairs only. They do not close their missing coverage or
source limits. No finding has a grade below B.

### Current finding dispositions

| Finding | Status | Grade | Evidence and disposition |
|---|---|---|---|
| F1 | closed | - | `src/lib.rs` and the scalar/transform docs contain number-form text. The original absence of such text is fixed. Its current inconsistency is tracked separately as F18. |
| F2 | limit | B | `fresh_scalar_point_counts_meet_the_statements` and the binding checks pass. Independent FFT length coverage, universal fresh binding parity, D1.11, D5.8, D5.16 and D6.8 remain limited as listed below. |
| F3 | closed | - | `neg_negates_both_parts_and_rejects_a_null_result_pointer` passes. The C boundary test now calls negation for finite input and a null result. Binding replay checks also pass. |
| F4 | closed | - | `fft_overflow_never_gives_ok_with_nan` passes, enabled. The test covers both directions and both transform paths, with output preservation on overflow. |
| F5 | closed | - | `uniform_uncertainty_conserves_total_variance` passes. D4.19 now distinguishes one uncertain component from two. |
| F6 | closed | - | `real_round_trips_and_czt_fft_identity` and `non_dyadic_czt_step_cannot_represent_exact_fft_grid` pass. D2.14 and D4.18 distinguish exact dyadic grids from rounded steps. |
| F7 | closed | - | `deconvolution_ratio_f64_limits_requested_tolerance` passes. D2.16 now uses an f64 rounding bound for the f64 factor. |
| F8 | closed | - | `fft_real_symmetry_and_half_spectrum` passes. D4.9 permits its stated roundoff bound and records a nonzero residual. |
| F9 | closed | - | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked --no-deps -p ricemath-xprec-fft` exits 0. D6.1 now separates item text from method-level explanations; the method pages were read. This is a statement correction. |
| F10 | closed | - | `double_parts_example_reads_both_parts_and_finiteness` passes. D6.2 permits the shared example and this explicit accessor test. |
| F11 | closed | - | `irfft_rejected_inputs_preserve_output` passes. The irfft doc now states validation and overflow preservation. |
| F12 | closed | - | `python3 -I tools/bibliography.py --check` prints bibliography: ok. The sqrt method derives the step; its unread citation is see-also. Six incomplete methods stay in the gap register. |
| F13 | open | B | `src/lib.rs` export comparison with the README Functions section still finds omissions. The current nine names are listed below. Recording four omissions in D6.7 did not repair the README. |
| F14 | closed | - | `tools/oracle/gen_fixtures.py` regenerates all 515 data rows in memory, unchanged. D7.2 now distinguishes pairs, integer samples and metadata. |
| F15 | closed | - | `sqrt_replays_the_fixtures` and `unit_replays_the_fixtures` pass. tests/turn.rs uses 2^-102 for both replay checks. |
| F16 | closed | - | `spec_references_the_double_parts_property` and the referenced accessor test pass. The spec now names the correct property test. |
| F17 | closed | - | `mw-test --full tools/sverif/binding_checks.mjs tools/sverif/guide_checks.mjs` passes all four checks. The wasm replay source checks both generator values and Rust bits; D7.8 now states their distinct purposes. |
| F18 | open | B | `src/lib.rs` exports czt_f32 and deconvolve_f32 and describes f32 forms. Function docs and PLAN.md still say no f32 form. Cargo.toml lists libm and num_core. D1.10, D1.12, D1.15 and D6.3 are stale or inconsistent. |
| R1 | closed | - | `guide_python_package_stages_the_platform_shared_library` passes for three platform names. The guide Node check passes real examples and its wrong-output self-test. |

### Current command evidence

Command: `python3 -I -c 'import mpmath; print(mpmath.__version__)'`

Output: `1.3.0`; exit 0. No fallback interpreter was needed.

Command: `mw-test --full tests/sverif.rs tests/sverif_repairs.rs tests/turn.rs tests/fourier.rs tests/double.rs tests/products.rs tests/unfold.rs`

Output: exit 0. SVERIF: 49 passed; repair checks: 7 passed; roots: 5;
Fourier: 6; double: 2; products: 7; unfold: 7. Total: 83 passed,
0 failed, 0 ignored. SVERIF took 5.19 seconds; repairs took 0.18 seconds.
No ignored test was enabled.

Command: `mw-test --full -p ricemath-xprec-fft-capi tests/parity.rs tests/parity_products.rs tests/parity_unfold.rs tests/scalars.rs tests/boundary.rs`

Output: exit 0. The fixture suites pass 7 + 7 + 7 + 1 tests, and the
boundary suite passes 3 tests. Total: 25 passed. The separate boundary
rerun also passes all three tests, including negation.

Command: `cargo build --offline --locked --release -p ricemath-xprec-fft-capi`
and `cargo run --offline --locked -q -p ricemath-xprec-fft-wasm --example reference > target/python-reference.txt`

Output: both exit 0. These build the prerequisites for the binding checks.
The first binding run lacked the reference file and failed with ENOENT.
That setup failure is not a numerical failure and was not suppressed.

Command: `mw-test --full tools/sverif/binding_checks.mjs tools/sverif/guide_checks.mjs`

Output: 4 passed, 0 failed, 0 skipped; exit 0 in 2 seconds.
The checks cover Go fixture/error/fresh-value parity, Python oracle and
threaded bit replay, wasm oracle and bit replay, and the guide self-test.
Each subprocess has a 55-second limit.

Command: `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked --no-deps -p ricemath-xprec-fft`

Output: documentation generated; exit 0. This proves doc presence only.

Command: `python3 -I tools/bibliography.py --check`
and `python3 -I tools/check_fixtures.py`

Output: `bibliography: ok` and `fixtures: OK`; both exit 0.

Command: an isolated Python `runpy.run_path` call loads
`tools/sverif/fresh_points.py` and calls arithmetic, roots, transforms,
products and unfolding. It compares each generated data row, with its
upstream dash, with tests/sverif/generated/fresh_points.tsv.
It does not call the writer.

Output: `fresh oracle regeneration: 1125 data rows equal`; exit 0.
Counts: add, sub, mul and div 200 each; sqrt 100; unit 200; dft 10;
rfft 5; convolve 4; czt 3; deconvolve 3. The DFT directions share the
five lengths 6, 9, 10, 13 and 64. This does not prove D2.8 or D2.20.

Command: an isolated Python `runpy.run_path` call loads
`tools/oracle/gen_fixtures.py`, calls its GROUPS and compares ROWS
with the stored data rows. It does not call the writer.

Output: `fixture regeneration: 515 data rows equal; no file written`;
exit 0. A separate spec-reference existence check finds all 40 references.
The existing accessor and spec-reference tests check F16 semantics.

Command: compare identifiers in `pub use` statements in src/lib.rs with
the README Functions section, using the Python script in the D6.7 audit.

Output: `Error, ComplexVariance, ExactNumber, Fraction, czt_f32, czt_ratio, ComplexDouble, unit, deconvolve_f32`.
The original four omissions persist. This is open F13, not a completed repair.

### Limits and skipped checks

- D1.11: PROVENANCE.md says no upstream code was ported. There is no
  upstream function inventory; independent oracle tests are the available route.
- D2.8 and D2.20: the requested independent transform sample set is
  not present. Property tests and fixture replays do not fill that gap.
- D5.8 and D5.16: reachable errors pass, but reserved codes have no natural
  public trigger. A test of two kinds cannot prove the full literal statement.
- D5.19: Go/C checks cover five transforms on 50 fresh inputs each, not
  every function of every binding. Python and wasm replays use fixtures.
  The factor check permits one relative f64 epsilon. Its reported one-ulp
  difference is not an exact parity assertion. No universal claim is made.
- D6.8: the two-prefix scan matches only the historical search patterns in
  docs/sverif/report.md and docs/sverif/dod.md. It does not prove absence of
  every forbidden name. No authoritative prohibited-name inventory exists.
- Source limits: DoubleDouble::new, fft, fft_u, czt, czt_u and unit remain
  in the gap register. No unread source is treated as proof. No prohibited
  source was read or requested. A bibliography pass validates the register;
  it does not establish a missing derivation or the accuracy of a constant.
- Optional tools: the earlier public-API tool and coverage skips remain
  historical. This run uses the export source and focused tests; it claims
  no new public-API tool output or coverage percentage.
- D7.9 and acceptance criterion 3: the run instructions forbid a full gate.
  No current GATE GREEN is claimed. Merge tests must run tools/gate.sh and
  check exit 0 and the final line. The historical Ada caveat is not rerun
  evidence for this head, and this recheck does not mark it fixed.

### Report validation after the update

Command: `mw-test --full --doc src/double.rs`, then the same command
separately for `src/turn.rs`, `src/fourier.rs`, `src/products.rs` and
`src/unfold.rs`.

Output: 1, 2, 6, 6 and 3 doc tests pass respectively; 18 total, 0 failed.
Each focused command exits 0. The constructor example reads both parts;
the separate repair test also checks finiteness. Invalid selector attempts
that collected zero tests were rejected by the runner and count as no proof.


Command: `mw-test --full tools/sverif/recheck_checks.mjs`

Output: 2 passed, 0 failed, 0 skipped; exit 0. Both tests failed before the
current disposition table and follow-ups were written. The checks require
each finding's disposition, compute the lowest open grade, validate the
last line, and check that each open finding has a graded follow-up.
Both tests finish in less than one second.

Command: `mw-test --full tests/sverif.rs tests/sverif_repairs.rs`

Output: 49 SVERIF tests and 7 repair tests pass after the document changes;
0 failed and 0 ignored. The suites take 1.51 and 0.16 seconds respectively.
The repair audit trail stays in followups.md because an existing regression
requires those historical rows. They are not listed as new open tasks.

Command: `git diff --check` and `node --check tools/sverif/recheck_checks.mjs`

Output: both exit 0.

SVERIF: B 2026-12-31 ad097e5f49c4408f0fd242b79f5df992f4458ed8

## Independent recheck after the last fixes

Verification base: 65547e178c6b96a7a67f9f971823db1bac03dbe6.
Date: 2026-12-31. This R5 repair recheck supersedes earlier dispositions.
Earlier command records remain historical. No library code, fixture, plan,
gate control or lint exception changed in this recheck.

The grade is **B**, the lowest grade of the remaining findings. F2 retains
only the four owner-defined limits below. F13 and F18 are closed by fresh
checks, as are the FFT-length and binding-parity gaps of F2. There is no
open implementation repair from this check. Limits retain their grade.

### Current finding dispositions

| Finding | Status | Grade | Evidence and disposition |
|---|---|---|---|
| F1 | closed | - | `public_function_comments_state_their_f32_rule` passes. Number-form text is present and the former F18 inconsistency is now closed. |
| F2 | limit | B | `fresh_points_of_fft_lengths_of_d2_8_and_d2_20` and `tools/sverif/binding_checks.mjs` pass. The R5 FFT and binding gaps are closed. Only D1.11, D5.8, D5.16 and D6.8 remain as limits with the reasons below. |
| F3 | closed | - | `neg_negates_both_parts_and_rejects_a_null_result_pointer` passes. The C boundary test now calls negation for finite input and a null result. Binding replay checks also pass. |
| F4 | closed | - | `fft_overflow_never_gives_ok_with_nan` passes, enabled. The test covers both directions and both transform paths, with output preservation on overflow. |
| F5 | closed | - | `uniform_uncertainty_conserves_total_variance` passes. D4.19 now distinguishes one uncertain component from two. |
| F6 | closed | - | `real_round_trips_and_czt_fft_identity` and `non_dyadic_czt_step_cannot_represent_exact_fft_grid` pass. D2.14 and D4.18 distinguish exact dyadic grids from rounded steps. |
| F7 | closed | - | `deconvolution_ratio_f64_limits_requested_tolerance` passes. D2.16 now uses an f64 rounding bound for the f64 factor. |
| F8 | closed | - | `fft_real_symmetry_and_half_spectrum` passes. D4.9 permits its stated roundoff bound and records a nonzero residual. |
| F9 | closed | - | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked --no-deps -p ricemath-xprec-fft` exits 0. D6.1 now separates item text from method-level explanations; the method pages were read. This is a statement correction. |
| F10 | closed | - | `double_parts_example_reads_both_parts_and_finiteness` passes. D6.2 permits the shared example and this explicit accessor test. |
| F11 | closed | - | `irfft_rejected_inputs_preserve_output` passes. The irfft doc now states validation and overflow preservation. |
| F12 | closed | - | `python3 -I tools/bibliography.py --check` prints bibliography: ok. The sqrt method derives the step; its unread citation is see-also. Six incomplete methods stay in the gap register. |
| F13 | closed | - | `readme_functions_names_each_export` and `readme_without_czt_f32_line_fails_naming_it` pass. An independent comparison finds 26 exports and no omitted names in README Functions. |
| F14 | closed | - | `tools/oracle/gen_fixtures.py` regenerates all 515 data rows in memory, unchanged. D7.2 now distinguishes pairs, integer samples and metadata. |
| F15 | closed | - | `sqrt_replays_the_fixtures` and `unit_replays_the_fixtures` pass. tests/turn.rs uses 2^-102 for both replay checks. |
| F16 | closed | - | `spec_references_the_double_parts_property` and the referenced accessor test pass. The spec now names the correct property test. |
| F17 | closed | - | `mw-test --full tools/sverif/binding_checks.mjs tools/sverif/guide_checks.mjs` passes all five checks. The wasm replay source checks both generator values and Rust bits; D7.8 now states their distinct purposes. |
| F18 | closed | - | `public_function_comments_state_their_f32_rule`, `scope_documents_name_available_forms_and_exclusions` and `crate_dependencies_and_source_limits_match_the_statement` pass. D1.10, D1.12, D1.15 and D6.3 now agree with the forms and both dependencies. |
| R1 | closed | - | `guide_python_package_stages_the_platform_shared_library` passes for three platform names. The guide Node check passes real examples and its wrong-output self-test. |

### Current command evidence

Command: `python3 -I -c 'import mpmath; print(mpmath.__version__)'`

Output: `1.3.0`; exit 0. The fallback interpreter was not needed.

Command: `mw-test --full tests/sverif.rs tests/sverif_repairs.rs tests/turn.rs tests/fourier.rs tests/number_form_docs.rs tests/number_forms.rs tests/readme_exports.rs`

Output: exit 0. SVERIF passes 51 tests, repair checks 7, roots 5, Fourier 6,
number-form docs 5, number forms 6 and README exports 2. No failures or
ignored tests. SVERIF takes 8.38 seconds, including its C and wasm probes.
The initial runner reported a result-service connection failure, then
returned the successful test results. No test failure was suppressed.

Command: `mw-test --full tests/double.rs tests/products.rs tests/unfold.rs`

Output: 2, 7 and 7 tests pass; exit 0. No failures or ignored tests.

Command: `mw-test --full -p ricemath-xprec-fft-capi tests/parity.rs tests/parity_products.rs tests/parity_unfold.rs tests/scalars.rs tests/boundary.rs`

Output: exit 0. The three parity suites pass 7 tests each, scalars passes 1
and boundary passes 3. Total: 25 passed, with no failures or ignored tests.
This reruns the F3 negation regression and the C fixture and error checks.

Command: `cargo build --offline --locked --release -p ricemath-xprec-fft-capi`
and `cargo run --offline --locked -q -p ricemath-xprec-fft-wasm --example reference > target/python-reference.txt`

Output: both exit 0. They build the binding-check prerequisites.

Command: `mw-test --full tools/sverif/binding_checks.mjs tools/sverif/guide_checks.mjs`

Output: 5 passed, 0 failed, 0 skipped; exit 0 in 18 seconds. Go arithmetic,
transforms and C parity pass. Python oracle, exceptions, threaded replay
and fresh bits pass. Wasm oracle replay and fresh bits pass. The fresh
binding reference regenerates exactly. The guide examples and the
wrong-output self-test pass. Each subprocess has a 55-second limit.

D5.19 now checks fresh Python and wasm inputs rather than only fixture
replays. Their tests require 50 distinct inputs per public function and
reject fixture inputs, removed points and changed result bits. The Go
fresh-transform check now uses exact factor bits, with no epsilon bound.
`TestSpectrumMagnitudeScaling` also passes in the Go binding check.
Rust bit references prove parity; they do not replace the numerical oracle.

Command: `mw-test --full --doc src/double.rs`, then separately
`src/turn.rs`, `src/fourier.rs`, `src/products.rs` and `src/unfold.rs`.

Output: 1, 2, 6, 6 and 3 doc tests pass; 18 total. Each command exits 0.
These rerun the shared constructor example and the fallible function examples.

Command: `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked --no-deps -p ricemath-xprec-fft`

Output: documentation generated; exit 0. This checks doc presence. The
method pages supply method-level explanations. In docs/methods/turn.md,
the sqrt derivation follows Newton's rule for y*y-x. Its unread citation
is see-also, not proof. The six incomplete methods remain in the gap list.

Command: `python3 -I tools/bibliography.py --check` and
`python3 -I tools/check_fixtures.py`

Output: `bibliography: ok` and `fixtures: OK`; both exit 0.

Command: an isolated Python run loads `tools/sverif/fresh_points.py` with
`runpy.run_path`, calls arithmetic, roots, transforms, products and
unfolding, then compares every data row with fresh_points.tsv. It clears
the in-memory rows, calls fft_lengths and compares fresh_fft_lengths.tsv.
It also loads `tools/oracle/gen_fixtures.py`, calls GROUPS and compares ROWS
with the stored fixture data. No writer is called. Repeated expjpi calls
are cached with functools.lru_cache; the formula and 80-digit precision
stay unchanged.

Output: `fresh oracle regeneration: 1125 data rows equal`;
`fresh FFT regeneration: 138 rows equal; 69 lengths; both directions`;
`fixture regeneration: 515 data rows equal; no file written`; exit 0.
The FFT corpus covers lengths 1 through 64, 97, 128, 210, 1000 and 1009.
The enabled numerical test compares outputs at each of these lengths.
Its companion missing-length test proves that dropping a length fails.

Command: the Python export-comparison script in the D6.7 command audit,
with an assertion that its missing-name list is empty.

Output: `exports compared: 26 ; missing: []`; exit 0. The README regression
also rejects removal of the czt_f32 entry. This closes F13.

### Limits and skipped checks

- D1.11: PROVENANCE.md states that no upstream code is ported. There is no
  upstream inventory to compare. Independent oracle values do not create one.
- D5.8: `node_probe_wasm_error_kinds` passes for reachable invalid_input and
  overflow. Reserved kinds have no natural public-call trigger. The full
  four-kind statement stays SKIPPED; no trigger was invented.
- D5.16: the Python error and example checks pass for reachable exceptions.
  The reserved internal code has no natural public-call trigger. The full
  literal statement stays SKIPPED.
- D6.8: the same path-prefix scan as the D6.8 command audit finds only the
  historical search patterns in dod.md and report.md. No complete prohibited
  name inventory exists. This partial scan cannot prove the universal claim.

These are F2 limits at B. None is closed by the passing repair tests.
The source register still lists DoubleDouble::new, fft, fft_u, czt, czt_u
and unit as gaps. No unread or prohibited source was used to close a gap.
The public-API tool and coverage skips above remain historical; this run
uses source export comparisons and claims no new coverage percentage.

D7.9 and acceptance criterion 3 require merge tests. The final run
instruction forbids a full gate here. No current GATE GREEN is claimed.
Merge tests must run tools/gate.sh, check exit 0 and its final line.
The historical Ada caveat has not been rerun or declared fixed.

### Report validation

The focused report regression was run before these changes. It failed on
the old verification base; the existing follow-up test also failed because
F18 had no graded follow-up. These failures exposed stale report state.
Command: `mw-test --full tools/sverif/recheck_checks.mjs`

Output: 3 passed, 0 failed, 0 skipped; exit 0. The tests compute the lowest
open grade, verify the last line and follow-up inventory, and check that
the R5 repairs are closed while the four limits stay visible. Each test
finishes in less than one second.

Command: `mw-test --full tests/sverif.rs tests/sverif_repairs.rs`

Output: 51 SVERIF and 7 repair tests pass after the report changes;
0 failed and 0 ignored. The suites take 1.45 and 0.18 seconds.

Command: the D7.6 Python spec-reference existence script.

Output: `spec validation references found: 40`; exit 0. The separate
accessor regression checks the semantics of the corrected reference.

Command: `git diff --check` and `node --check tools/sverif/recheck_checks.mjs`

Output: both exit 0.

### Retained README review recheck

Review base: 70e4a22a32c05a965bf58b9202ab8ae6b36fba05.
README.md is restored byte for byte to this declared base.
This removes the two export-description edits from the prior attempt.
The base keeps the complete export list and the Limits section.
The Limits section still states the scalar f32 rules from the parent
commit d7a8f2c2b8fc5eebc04bc4999041a9488ca191fa.
No README edit is part of this verification change.

Command: a direct Git object comparison of README.md with the review
base, followed by a comparison of its Limits section with the R5 parent.

Output: `README equals declared base: yes` and
`README Limits equals R5 parent: yes`; exit 0.
The first comparison uses the complete file bytes. The second checks
that the parent scope wording stays present.

Command: `mw-test --full tests/sverif.rs tests/sverif_repairs.rs tests/number_form_docs.rs tests/number_forms.rs tests/readme_exports.rs tests/turn.rs tests/fourier.rs`

Output: exit 0. The seven suites pass 51, 7, 5, 6, 2, 5 and 6 tests.
No failures or ignored tests. The SVERIF suite takes 20.94 seconds.

Command: `mw-test --full tests/double.rs tests/products.rs tests/unfold.rs`

Output: exit 0; 2, 7 and 7 tests pass.

Command: `mw-test --full -p ricemath-xprec-fft-capi tests/parity.rs tests/parity_products.rs tests/parity_unfold.rs tests/scalars.rs tests/boundary.rs`

Output: exit 0; 25 tests pass across the five suites.

Command: `cargo run --offline --locked -q -p ricemath-xprec-fft-wasm --example reference > target/python-reference.txt`

Output: exit 0. This generates the binding replay prerequisite.
The first binding run failed because that generated file was absent.

Command: `mw-test --full tools/sverif/recheck_checks.mjs tools/sverif/binding_checks.mjs tools/sverif/guide_checks.mjs`

Output: exit 0; 8 tests pass, 0 fail and 0 skip.
The report checks retain B for F2 and the four stated limits.

Command: `python3 -I -c 'import mpmath; print(mpmath.__version__)'`,
`python3 -I tools/bibliography.py --check` and
`python3 -I tools/check_fixtures.py`.

Output: `1.3.0`, `bibliography: ok` and `fixtures: OK`; each exits 0.

Command: `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked --no-deps -p ricemath-xprec-fft`

Output: exit 0; documentation generated with missing docs denied.

Command: `mw-test --full --doc src/double.rs`, then separately
`src/turn.rs`, `src/fourier.rs`, `src/products.rs` and `src/unfold.rs`.

Output: each exits 0; 1, 2, 6, 6 and 3 examples pass, respectively.

Command: the in-memory oracle regeneration procedure described above.

Output: `fresh oracle regeneration: 1125 data rows equal`;
`fresh FFT regeneration: 138 rows equal; 69 lengths; both directions`;
`fixture regeneration: 515 data rows equal; no file written`; exit 0.
The first probe used the wrong cache attribute and stopped before making
rows. The successful probe caches `mp.expjpi`; no formula was changed.

Command: `mw-test --full tools/sverif/recheck_checks.mjs`,
`git diff --check` and `node --check tools/sverif/recheck_checks.mjs`.

Output: 3 report checks pass; both static checks exit 0.
F2 remains a B limit for D1.11, D5.8, D5.16 and D6.8.

The full gate remains reserved for merge tests. No current GATE GREEN
result is claimed here.

SVERIF: B 2027-01-01 70e4a22a32c05a965bf58b9202ab8ae6b36fba05
