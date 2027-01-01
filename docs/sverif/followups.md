# Open verification follow-ups

Independent recheck: 2027-01-01.
Base: 70e4a22a32c05a965bf58b9202ab8ae6b36fba05.
Grade: B. F2 retains only the four limits below. F13 and F18 are closed.
No implementation repair row remains open from this recheck.

### F2 (grade B)

These limits keep grade B. Do not invent a source inventory or a public error trigger.

- D1.11: no upstream code is ported. There is no upstream inventory to compare.
  PROVENANCE.md states this. The oracle route cannot create an upstream list.
- D5.8: the wasm invalid_input and overflow probes pass. Reserved error kinds
  have no natural public trigger. The full four-kind public-call claim remains unproved.
- D5.16: Python error and example checks pass for reachable exceptions.
  The reserved internal code has no natural public trigger.
- D6.8: the path-prefix scan finds only historical search patterns.
  No complete list of prohibited names exists. This scan cannot prove the universal claim.

The R5 repairs pass independent rechecks. D2.8 and D2.20 now have oracle
points for every requested length. D5.19 has fresh Python and wasm points
and exact Go factor parity. README export coverage and the f32/dependency
statements also pass. See the current command evidence in report.md.

D7.9 is reserved for merge tests. No current gate result is claimed.
The six source gaps remain in the register. A bibliography check verifies
that register; it does not close an unread-source gap.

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
| F13 | repaired: `readme_functions_names_each_export` and `readme_without_czt_f32_line_fails_naming_it` pass (tests/readme_exports.rs). |
| F14 | repaired by the D7.2 format correction; `tools/oracle/gen_fixtures.py` regenerates all 515 rows in memory without a write. |
| F15 | repaired: `sqrt_replays_the_fixtures` and `unit_replays_the_fixtures` pass at 2^-102. |
| F16 | repaired: `spec_references_the_double_parts_property` and the referenced accessor test pass. |
| F17 | repaired by the D7.8 distinction between oracle accuracy and bit parity; `tools/sverif/binding_checks.mjs` passes all four binding checks. |
| R1 | repaired: `guide_python_package_stages_the_platform_shared_library` and `tools/sverif/guide_checks.mjs` pass. The platform-file regression and wrong-output self-test both run. |
| F18 | repaired: the function-comment, scope-document and dependency tests in `tests/number_form_docs.rs` pass, as do all six tests in `tests/number_forms.rs`. |
