I will check PLAN.md and the SONAME test against the task requirements.
I will fix the reported formatting and clippy findings in the permitted test file.
I will inspect existing platform CI evidence and run focused checks, not the full gate.
The workflow already built the C library before native and Alpine C tests, but not before emulated C tests; I added that build step.
I replaced the clippy-rejected Option chain and will now format and run focused C package checks.
The initial SONAME run failed because no C shared library had been built; after building first, both tests passed, as did focused clippy and formatting.
I am reviewing the final diff and will leave a final note with the evidence.
Final review: the test already searches target directories and keeps errors on native Linux/macOS; emulated CI now builds before testing. Focused checks pass. The full gate is intentionally not run under the task instructions.
