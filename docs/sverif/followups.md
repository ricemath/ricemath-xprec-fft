KEY_TAIL: SVERIF-FIX-R4-1-DOC-STATEMENTS
TITLE: Xprecfft SVERIF fix R4-1: correct the D6 and D7 statements F9 to F17
SIZE: m
DEPENDS_ON: none
TEXT: Findings F9 (D6.1), F10 (D6.2), F11 (D6.4), F12 (D6.5), F13 (D6.7), F14 (D7.2), F15 (D7.4), F16 (D7.7), F17 (D7.8). No ignored test is turned on. Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given dod.md, when D6.1, D6.2, D6.4, D6.5 and D6.7 are read, then each states the scope that the command audit in the report shows to be true.
2. Given dod.md, when D7.2, D7.4, D7.7 and D7.8 are read, then each states the scope that the command audit in the report shows to be true.
3. Given the report, when F9 to F17 are read, then each is closed with the command and its output.

KEY_TAIL: SVERIF-FIX-R4-2-BINDING-SKIPS
TITLE: Xprecfft SVERIF fix R4-2: close the SKIPPED binding statements of D5
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (SKIPPED: D5.6, D5.8, D5.9, D5.11, D5.13, D5.14, D5.16, D5.17, D5.19-D5.21, D1.11, D6.8). No ignored test is turned on. Files it may change: tests/sverif.rs, docs/sverif/report.md, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D5 statement that a C test or a Node script can check, when the probe runs, then it passes in under 5 seconds.
2. Given the report, when it is read, then each of these statements is yes, no with a finding, or SKIPPED with a reason that names a missing tool.
