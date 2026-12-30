# Changelog

## Unreleased

<!-- parts -->
- The GitHub check runs in the shared tool image: `.github/workflows/ci.yml` runs `tools/gate.sh` in the pinned gate image after `gate-setup.sh` fetches the crates of each `Cargo.lock`.

- Verified a `no_std` consumer with `default-features = false` using `cargo check --offline --manifest-path /tmp/xprecfft-no-std-check/Cargo.toml --target thumbv7em-none-eabihf`.

- `csharp/pack.sh` builds the NuGet package `RiceMath.XprecFft`, checks its metadata and replays the C# fixtures against it from a local folder; `tools/gate.sh` runs it. `.github/workflows/nuget.yml` builds and tests the package on five platforms and uploads the artifact `nuget-package`. It publishes nothing.
- The shared C library on Linux and macOS has its install name, not the folder of the build machine, so a program that is linked with it starts on another computer. The release workflow checks the name and runs the library from a new folder.
- The npm page example runs as written after `npm install @ricemath/xprec-fft`: it imports the package by name and finds its WebAssembly file inside the package. The gate runs each Node example of the page (`wasm/js/test/npm_page.mjs`).
- `NOTICE` has the licence text of each crate that a compiled package contains (`tools/third_party_notices.py`, checked by the gate). The wheel, the npm package and the C archive carry `NOTICE`, `LICENSE-MIT` and `LICENSE-APACHE`; the Go and Fortran folders have the same `NOTICE`.
- `platform-tests.yml`: every platform job runs all tests of the C package (`cargo test -p` with no `--test` filter), so a new file of `capi/tests/` runs on each platform. The emulated job runs the C package tests under cross and QEMU. `tests/capi_test_jobs.rs` fails when a test file is in neither a job nor the exception list, and the exception list is a comment line of the workflow.

## 0.1.0 - 2026-12-24

- Pages for Kotlin, PHP, Swift and Visual Basic (package in preparation); the Languages line links them; the gate has a step for each.
- User pages: each page has the language line and the footer; `tools/check_pages.py` checks them in the gate. README.md has Install, Quick start, Functions and Release notes. `docs/pages/under-construction.md` lists the languages with no package yet.
- `tools/check_language_functions.py` compares each language folder with the C header; the gate runs it and its self-test. The exceptions are in `docs/language-coverage.md`.
- `gate`: when gnatcheck fails, the Ada step prints the file, line, column and rule text of each finding from `gnatcheck.out`, and it removes the old file before the run.
- Every public function has a register entry, a method section and a `# References` part in its rustdoc. `tools/bibliography.py --check` runs in the gate. Six functions are in the gap list. No result changes.
- `fft`: the table of roots of unity is faster. It runs one eighth of the series for lengths that are a multiple of 8. The results have the same bits.

- `gate` and the platform tests run `cargo test` on the unpacked crate package; tests that read the repository (the workflow and bibliography tests) are left out of the package and still run in the gate.
- `platform-tests.yml`: the Alpine job turns star expansion on before it looks for the `.crate` file and before the cd into the unpacked folder, so the `.crate` search works. The emulated job registers the QEMU emulators with binfmt before the tests, and for s390x and powerpc64le it fails when the binfmt version is missing or below 8. A test in `tests/platform_tests_workflow.rs` checks both.
- The wheel and test workflows call `platform-wheels.yml` and `platform-tests.yml` of this repository. No workflow calls another repository.

- Prebuilt C library archives for Linux, macOS and Windows, built by `.github/workflows/c-release.yml`.
- `fortran`: ISO C module and fpm package for all C functions, with optional uncertainties, fixture replay, and status errors.

- Python wheels use the C library staged in `_lib/` and load it first.

- Seed: type `DoubleDouble` with `+`, `-`, `*` and `/`, the error type, the fixtures and the gate.
- `fourier`: `fft`, `rfft`, `irfft`, `fft_u`, `rfft_u` (radix 2, 3, 5 and Bluestein).
- `products`: `convolve`, `czt`, `convolve_u`, `czt_u` (FFT convolution; Bluestein chirp with the phase reduced modulo 1 in double-double).
- `unfold`: `deconvolve`, `deconvolve_u`, `deconvolve_scratch_len` (circular deconvolution by spectral division; returns the largest over the smallest spectral size of `h`; exact variances through the inverse kernel).

- `capi`: C99 exports, checked header, fixture parity, concurrent calls, and C examples.
- `wasm`: WebAssembly package `@ricemath/xprec-fft` (not published), with a JavaScript module, types, a Node replay of the fixtures and the uncertainty cases.
- `python`: package `pyrmathxprecfft` over the C library, with types, uncertainty inputs, offline wheels and fixture replay. Not published.
- `java`: Maven artifact `com.ricemath:ricemath-xprec-fft` with the C library of each platform in the jar, and the Maven Central workflow. Not published.

- `spec/`: one spec file for each public function (12 files), checked by `tools/check_specs.py`; `examples/validation_report.rs` writes `docs/validation-report.json`, and the gate makes it again and compares it with `cmp`.
- `tools/gate_scope.py`: a review (`SKYBUILD_REVIEW_BASE` set) runs only the gate steps of the languages its change touches; the merge gate runs every step.
