I will inspect the remaining lint exceptions and the repository rules.
I will remove correctable C exceptions without changing the public API or results.
I will update the lint baseline and change log, then run focused checks.
The session rules reserve the full gate for merge tests.
The base lint check reports 17 exceptions. I added a regression check that permits only the required Rust rounding exception; I will fix the C macro signatures and included test fragments.
The regression test failed with all 17 base exceptions, as expected. The mw-test wrapper passed an unsupported collect-only flag to Cargo, so focused Rust tests use Cargo directly. The code and baseline now remove 16 C exceptions; one required Rust cast remains.
The lint baseline check passes with one exception. Focused Rust tests, Clippy, C analysis and the Windows library build are running. The first rustfmt check requested one line wrap; I applied rustfmt. The first clang-tidy invocation used the GCC intrinsic include folder and needs the Windows system include folder instead.
All 13 focused Rust tests pass, including bit comparisons for number forms. Workspace Clippy passes. The shared UDF macro now uses a private pointer typedef, and Windows cross compilation plus the fixture-result generator are running.
Cppcheck passes. The Windows link needs the native library list from this Rust toolchain; the fallback list lacks synchronization imports. I am obtaining the list with the same cargo rustc command used by the gate before rerunning the harness build.
Clang-tidy and cppcheck pass without new exceptions. The Windows link now uses the toolchain native libraries. I will compare compiled C instructions with the exact base and run the Wine harness against generated fixture results.
The private test header bodies match the base exactly. The first base-source capture was truncated by the git wrapper; direct read-only Git reads give the complete base. Final focused Rust tests and the baseline check are being rerun after formatting.
The XLL compiled instruction bytes equal the base. The Wine harness passes 198 checks with zero failures, and fixture replay reports zero differences. All 13 focused Rust tests pass. Final result: 16 exceptions removed, one required rounding cast remains; the full gate is reserved for merge tests.
