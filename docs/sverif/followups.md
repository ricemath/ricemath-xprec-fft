# Verification repairs

Earlier report sections record historical checks. The repair addendum gives the
current scope. No new grade is assigned here.

| Finding | Disposition and proof |
|---|---|
| F2 | repaired for scalar coverage: `fresh_scalar_point_counts_meet_the_statements` requires 200 points per operation and unit, and 100 for sqrt. `subtraction_matches_addition_of_negative_for_1000_pairs` checks 1000 pairs. Binding dispositions and remaining limits are below. |
| F9 | repaired: D6.1 distinguishes item documentation from method-level units, ranges and citations. `verification_statements_distinguish_oracle_and_parity_checks` protects the audit corrections. Missing-doc lint alone proves no semantic claim. |
| F10 | repaired: D6.2 permits shared accessor examples. `double_parts_example_reads_both_parts_and_finiteness` checks both parts and finite and nonfinite values. |
| F11 | repaired: `src/fourier.rs` now states the irfft output-preservation rule. `irfft_rejected_inputs_preserve_output` checks validation and overflow. |
| F12 | repaired: D6.5 separates derived complete methods from unread see-also citations. `python3 -I tools/bibliography.py --check` checks the method register; no source is claimed read. |
| F13 | repaired disposition: D6.7 lists the four omitted names. README.md is outside this task's named file set, so its omissions cannot be repaired here. `src/lib.rs` and the function register remain the API inventory. |
| F14 | repaired: D7.2 describes paired values, integer deconvolution samples and scalar metadata separately. `verification_statements_distinguish_oracle_and_parity_checks` checks the corrected statement. |
| F15 | repaired: `tests/turn.rs` now uses the spec bound 2^-102 for sqrt and unit fixture replay. D7.4 distinguishes replay bounds from accumulated property error. `sqrt_replays_the_fixtures` and `unit_replays_the_fixtures` prove the stricter bounds. |
| F16 | repaired: `spec/double_parts.yaml` now references `double_parts_example_reads_both_parts_and_finiteness`. `spec_references_the_double_parts_property` prevents the old incorrect reference. |
| F17 | repaired: D7.8 distinguishes independent oracle accuracy from Rust bit parity. `verification_statements_distinguish_oracle_and_parity_checks` prevents the universal ban on parity references. |
| R1 | repaired: the retained gate failure came from guide package staging. `guide_python_package_stages_the_platform_shared_library` checks Linux, macOS and Windows names among mixed Cargo outputs. `mw-test --full tools/sverif/guide_checks.mjs` runs the real guide examples and rejects wrong output. |

The guide helper now selects the exact shared-library filename for the current
platform. Its former glob could select Cargo dependency metadata or another
platform's library. The staged package then lacked its required native library.
The new regression failed before the repair and passes after it. The full
guide check also passes. This is focused evidence, not a full-gate result.

## Remaining statement limits

- D1.11: no upstream port exists. An upstream function comparison cannot be
  closed in this repository. Original implementations and oracle checks apply.
- D2.8-D2.10 and D2.20: independent fresh FFT lengths remain 6, 9, 10, 13 and
  64. Property tests cover many more lengths. This is not independent oracle
  coverage of every requested length; no universal accuracy claim is made.
- D5.6 and D5.14: the C bridge reuses the Rust fixture suites in
  `capi/tests/parity.rs`, `parity_products.rs` and `parity_unfold.rs`.
  Pure Go and cgo also replay generator values. Focused results are in the report.
- D5.8: `node_probe_wasm_error_kinds` checks reachable invalid-input and
  overflow calls. Length and internal are reserved error kinds; normal wrappers
  allocate valid buffer lengths. No public trigger is invented for reserved codes.
- D5.9: `wasm/js/test/replay.mjs` checks generator values and Rust bits.
- D5.11: `TestErrors` checks all Go error wrappers. Public scratch and input
  tests reach invalid input, length and overflow. Write is a reserved variant.
- D5.13 and D5.19: fixture parity and uncertainty probes exist, but `TestFreshTransformBits` checks 50 new points each for fft, rfft,
  convolve, czt and deconvolve in pure Go and through C into Rust. Value bits
  agree. At point 11 the f64 condition factor differs by one ulp because Go
  uses math.Hypot and Rust uses libm::hypot. The test records this difference
  and bounds factor differences by one relative f64 epsilon. Thus universal
  bit parity, including factors, is false and cannot be closed as written.
  Python and wasm replays check existing fixtures, not 50 fresh points per
  function. A universal cross-language claim is not made.
- D5.16 and D5.17: Python `test_errors_and_examples`, `test_scalar_fixtures`
  and `test_fixtures_and_threads` check exceptions and oracle replays. Reserved
  internal errors have no natural public trigger.
- D5.20: binding inventories are audited by `binding_documents_name_the_public_api`.
- D5.21: PLAN.md is a historical sequence, not a current binding inventory.
  It cannot be edited in this task. D5.10-D5.17 describe the present bindings.
- D6.8: no authoritative inventory of prohibited host or branch names exists
  here. A path-prefix scan cannot prove the universal statement. No prohibited
  name is added by the repairs.
- Optional tooling: cargo-public-api and the Python build frontend are not
  prerequisites for these focused checks. Coverage and the full gate run in
  merge checks. No grade is inferred from a skipped tool.

No numerical regression is ignored. The existing ignored timing benchmark
keeps its timing-only purpose; it is not evidence for a repaired finding.
