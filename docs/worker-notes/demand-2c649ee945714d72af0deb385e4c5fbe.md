Review the existing verification followups and the retained Python wheel failure.
Add a focused regression before repairing the missing native library in the test package.
Run focused checks through mw-test; leave the full gate to merge tests.
The retained failure comes from Python binding verification; checking native staging and child-process imports before repair.
Found the guide staging bug: a glob can select Cargo dependency metadata (.d) instead of the shared library. Added a platform-selection regression and started it before changing the helper.
The new regression failed on the original helper (Windows staging chose a dylib). Replaced the glob with the exact platform library name; running repair and numerical suites.
All 67 selected Rust tests pass, including the new staging regression. mw-test does not dispatch Python scripts directly (zero collected); use a named Rust or Node check for the guide integration.
Focused numerical and repair checks pass. Added a Node entry point for the real guide command because mw-test supports Node scripts, not standalone Python scripts.
The real guide checker and its wrong-output self-test pass in 7.46 seconds. The disposition test failed without R1, then passed with the evidence row. Focused clippy passes after removing redundant raw-string hashes.
Complete: repaired platform library selection, added regression and real guide checks, recorded R1 proof and changelog. Seven repair tests, the 67-test focused run, guide integration, formatting and focused lint pass; full gate remains a merge check.
