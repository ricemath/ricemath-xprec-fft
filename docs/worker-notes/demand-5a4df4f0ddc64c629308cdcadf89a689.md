# Worker notes: XPRECFFT-GATE-SHOWS-THE-GNATCHECK-FINDINGS

- The gate change (tools/gate.sh, CHANGELOG.md line) is already on the branch at HEAD.
- Review failed on four stray .proof/ files that the branch added outside the packet scope. Removing them with git rm; they are not base files.
- The prove-it step needs gnatcheck. It is not installed on this host (command -v gnatcheck is empty), so the break-and-see test cannot run here.
- Next: run the gate step checks that can run here, commit, and report.
- Last line: stray files removed; gnatcheck proof step not run here.
