KEY_TAIL: SVERIF-FIX-R3-1-STATEMENT-DEFECTS
TITLE: Xprecfft SVERIF fix R3-1: correct the statements F5 to F8 in dod.md
SIZE: m
DEPENDS_ON: none
TEXT: Findings F5 (D4.19), F6 (D2.14, D4.18), F7 (D2.16), F8 (D4.9). Tests that record them: uniform_uncertainty_conserves_total_variance, non_dyadic_czt_step_cannot_represent_exact_fft_grid, deconvolution_ratio_f64_limits_requested_tolerance, fft_real_symmetry_and_half_spectrum. No ignored test exists. Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given dod.md, when D4.19 is read, then it states n*s^2 for real-only s and 2*n*s^2 for s in both components.
2. Given dod.md, when D2.14, D4.18, D2.16 and D4.9 are read, then each states the f64 or roundoff bound that the matching test checks.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then every test passes.

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-PROBES
TITLE: Xprecfft SVERIF fix R3-2: probe the C, Node, Go and Python bindings for D5
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (SKIPPED: D5.3-D5.6, D5.8, D5.9, D5.11, D5.13, D5.14, D5.16, D5.17, D5.19). No ignored test is turned on. Files it may change: tests/sverif.rs, docs/sverif/report.md, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D5 statement that a C test or a Node script can check, when the probe runs, then it passes in under 5 seconds.
2. Given the report, when it is read, then each D5 statement is yes, no with a finding, or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-3-DOC-AUDITS
TITLE: Xprecfft SVERIF fix R3-3: audit the D6 and D7 statements with commands
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (SKIPPED: D1.11, D6.1, D6.2, D6.4-D6.7, D7.1-D7.4, D7.6-D7.8). No ignored test is turned on. Files it may change: docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D6 or D7 statement, when its command or test runs, then the report records the command and its output.
2. Given the report, when it is read, then each of these statements is yes, no with a finding, or SKIPPED with a reason.
