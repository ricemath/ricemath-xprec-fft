# Open verification follow-ups

Independent recheck: 2026-12-31.
Base: ad097e5f49c4408f0fd242b79f5df992f4458ed8.
Grade: B. Only the three sections below require further work or retain limits.
The report holds the command outputs. A passing regression does not close a
coverage gap or a documentation omission.

### F2 (grade B)

Scalar coverage is repaired and passes. Remaining limits are:

- D1.11: no upstream port exists. There is no upstream inventory to compare.
- D2.8 and D2.20: repaired. `fresh_points_of_fft_lengths_of_d2_8_and_d2_20`
  of tests/sverif.rs compares `fft` (forward and inverse) with oracle points
  of each length 1 to 64 and of 97, 128, 210, 1000 and 1009. The points come
  from `tools/sverif/fresh_points.py`. `fft_length_count_check_names_a_removed_length`
  shows that a missing length fails the test.
- D5.8 and D5.16: reachable errors pass. Reserved error codes have no
  natural public trigger; do not invent one or claim full public coverage.
- D5.19: the Go/C suite checks five transforms on 50 fresh inputs each.
  Python and wasm replays do not establish 50 fresh points per function.
  The Go test allows an epsilon difference in the f64 condition factor.
  Its historical point-11 difference is not proof of exact factor parity.
- D6.8: a path-prefix scan is partial evidence only. There is no complete
  inventory of prohibited names with which to prove the universal claim.

Evidence: `mw-test --full tests/sverif.rs` and the focused binding checks
pass. In-memory regeneration matches all 1125 fresh data rows. Neither
result closes the limits above. D7.9 is reserved for merge tests; it is not
claimed as a fresh gate pass or assigned a separate numerical grade.

The source gaps remain visible: DoubleDouble::new, fft, fft_u, czt, czt_u
and unit. `python3 -I tools/bibliography.py --check` passes, but that checks
the register only. No unread source or prohibited source closes a gap.
No outside source was needed to determine the current dispositions.

### F13 (grade B)

The README Functions section omits these exports:
`Error`, `ComplexVariance`, `ExactNumber`, `Fraction`, `czt_f32`,
`czt_ratio`, `ComplexDouble`, `unit`, and `deconvolve_f32`.

Evidence: the D6.7 export-comparison script produces this list against the
current source. D6.7 now records four historical omissions, but a record of
an omission does not repair it. README.md is outside this recheck's named
edit set. A separate documentation task must reconcile that inventory.

### F18 (grade B)

The report and public documentation disagree on number forms and dependencies.
`src/lib.rs` describes f32 forms and exports `czt_f32` and `deconvolve_f32`.
Function docs and PLAN.md still say no f32 form. Cargo.toml depends on
both `libm` and `num_core`, while D1.15 says libm only.

Evidence: read `src/lib.rs`, the public function doc blocks and Cargo.toml.
D1.10, D1.12, D1.15 and D6.3 are marked no in the report. Reconcile the
statements and documentation through an authorized task. Do not alter the
fixed plan in this recheck. The implementation is unchanged.

## Repair regression dispositions

These rows retain the audit trail required by the existing
`every_open_finding_has_a_disposition_and_evidence` regression. Closed rows
below are not new follow-up tasks. The current report table assigns status
and grade. The word repaired alone is not proof.

| Finding | Disposition and proof |
|---|---|
| F2 | partly repaired; still open at B for the limits above. `fresh_scalar_point_counts_meet_the_statements` passes; 1125 fresh data rows regenerate exactly. |
| F9 | repaired by the D6.1 statement correction. The missing-doc build `cargo doc --offline --locked --no-deps -p ricemath-xprec-fft` passes with missing docs denied; method pages were read. |
| F10 | repaired under D6.2's shared-example rule. `double_parts_example_reads_both_parts_and_finiteness` passes for both parts and finite/nonfinite values. |
| F11 | repaired: irfft states its output rule and `irfft_rejected_inputs_preserve_output` passes. |
| F12 | repaired as a statement/register mismatch. The sqrt derivation was read and `python3 -I tools/bibliography.py --check` passes. Unread sources remain unread. |
| F13 | not repaired; open at B. The `src/lib.rs` export comparison still finds README omissions. Recording them is not a fix. |
| F14 | repaired by the D7.2 format correction; `tools/oracle/gen_fixtures.py` regenerates all 515 rows in memory without a write. |
| F15 | repaired: `sqrt_replays_the_fixtures` and `unit_replays_the_fixtures` pass at 2^-102. |
| F16 | repaired: `spec_references_the_double_parts_property` and the referenced accessor test pass. |
| F17 | repaired by the D7.8 distinction between oracle accuracy and bit parity; `tools/sverif/binding_checks.mjs` passes all three binding checks. |
| R1 | repaired: `guide_python_package_stages_the_platform_shared_library` and `tools/sverif/guide_checks.mjs` pass. The platform-file regression and wrong-output self-test both run. |
