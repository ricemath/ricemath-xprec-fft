SVERIF definitions of done, written from the inputs only, 2026-12-26, base b759fa3ba6a8ad859391694c9ed646274211ea02

## Input limits

Inputs read: PLAN.md, AGENTS.md, PROVENANCE.md, the 12 files of spec/, the `pub use` lines of src/lib.rs, the header capi/include/ricemath_xprec_fft.h (names only), and the public names of wasm/js/index.d.ts, go/ and python/pyrmathxprecfft/. No function body in src/, no test, no fixture and no oracle code was read. No test was run.

SKIPPED: upstream sources. PROVENANCE.md says no upstream code is ported, so there is no upstream function list. The method papers (Dekker 1971, Knuth vol. 2, Joldes, Muller and Popescu 2017, Bluestein 1970) are not on this machine and the run has no network. Route X (upstream) has no use here; SVERIF-2 uses route O only.

SKIPPED: the crates.io copy of the published crate. The base is the reference.

A statement says what must be true. The last column says how SVERIF-2 checks it. Draw fresh oracle points with tools/oracle in a scratch folder; do not add them to tests/fixtures/.

## Statements

| id | statement | input | check by SVERIF-2 |
|---|---|---|---|
| D1.1 | Type `DoubleDouble` exists with `new`, `hi`, `lo`, `is_finite`, `From<f64>`, and the operators `+ - * /` (and unary `-`). | PLAN.md:10; spec/double_parts.yaml signatures | `grep -n 'pub use' src/lib.rs`; `cargo doc` item list; compile a probe that calls each. |
| D1.2 | `DoubleDouble::sqrt(self) -> Result<Self, Error>` exists. | PLAN.md:11; spec/sqrt.yaml signatures | compile a probe that calls it. |
| D1.3 | `unit(k: u64, n: u64) -> Result<ComplexDouble, Error>` exists and `ComplexDouble { re, im }` is public with both fields. | PLAN.md:11; spec/unit.yaml | compile a probe that builds and reads `ComplexDouble`. |
| D1.4 | `Direction`, `fft_scratch_len(n)`, `fft`, `rfft`, `irfft`, `fft_u`, `rfft_u` exist with the spec signatures. | PLAN.md:12; spec/dft.yaml, spec/rfft.yaml | compare `grep -n 'pub fn' src/fourier.rs` with the spec signature text. |
| D1.5 | `convolve`, `czt`, `convolve_u`, `czt_u`, `convolve_scratch_len`, `czt_scratch_len` exist with the spec signatures. | PLAN.md:13; spec/convolve.yaml, spec/czt.yaml | same grep on src/products.rs. |
| D1.6 | `deconvolve`, `deconvolve_u`, `deconvolve_scratch_len` exist; `deconvolve` returns `Result<f64, Error>`. | PLAN.md:14; spec/deconvolve.yaml | same grep on src/unfold.rs. |
| D1.7 | `ComplexVariance` and `Error` are public and exported by `src/lib.rs`. | spec/dft.yaml types; PLAN.md:16 | `grep -n 'pub use' src/lib.rs`. |
| D1.8 | Every function named in `functions` of the 12 spec files exists in the crate (the spec list: add, convolve, czt, deconvolve, dft, div, double_parts, mul, rfft, sqrt, sub, unit; functions fft, fft_u, fft_scratch_len, rfft, rfft_u, irfft, convolve, convolve_u, convolve_scratch_len, czt, czt_u, czt_scratch_len, deconvolve, deconvolve_u, deconvolve_scratch_len, sqrt, unit, new, hi, lo, is_finite, add, sub, mul, div). | spec/*.yaml `functions` | script: read each `functions` list, grep the name in src/. |
| D1.9 | The spec set names no `irfft_u`. PLAN.md:12 lists `irfft(..)` only. No function of PLAN.md:10-14 is missing from the spec `functions` lists, and none in the spec lists is missing from PLAN.md, except the scratch-length helpers for convolve, czt and deconvolve that only the spec names (a doc finding, not a code finding). | PLAN.md:10-14; spec/*.yaml | diff the two name sets. |
| D1.10 | The PLAN.md scope has no f32 form. No `f32` public function exists in `src/lib.rs`. | PLAN.md:21 (`No f32 form`) | `grep -n 'f32' src/*.rs` shows no public item. |
| D1.11 | Upstream module: the PROVENANCE.md says no upstream code is ported (PROVENANCE.md:3). There is no upstream public function list to compare; every PLAN.md function is original. SKIPPED: upstream function list (none exists). The named method sources (Dekker 1971, Knuth vol. 2, Joldes-Muller-Popescu 2017, Bluestein 1970) were not available as text on this machine; the names come from the spec fields. | PROVENANCE.md:3,7 | read PROVENANCE.md; no download is needed. |
| D1.12 | The PLAN.md items not in 0.1 are named in PLAN.md:21: arbitrary precision, quad-double, f32 form, use of `ricemath-expmath` constants. No public function of the crate offers any of them. | PLAN.md:21 | `grep -n 'pub fn' src/*.rs` against this list. |
| D1.13 | No `todo!`, `unimplemented!`, `unreachable!` stub or `panic!` appears in `src/`. | PLAN.md:28; AGENTS.md:4.3 | `grep -rn 'todo!\/unimplemented!\/panic!' src/` is empty. |
| D1.14 | No spec file has `status: planned`; all 12 have `status: implemented`. | spec/*.yaml status | `grep -L 'status: implemented' spec/*.yaml` is empty. |
| D1.15 | The crate has `no_std`, depends on `libm` only, uses no `unsafe` and no allocation in `src/`. | PLAN.md:25; AGENTS.md:4.3 | `grep -n 'no_std\/forbid(unsafe' src/lib.rs`; `grep -n '^\[dependencies\]' -A3 Cargo.toml`; `grep -rn 'Vec\/Box\/alloc' src/`. |
| D2.1 | `add`, `sub`, `mul`, `div` agree with the oracle (route O, 80 digits) at 200 fresh points per operation, outside tests/fixtures/, within relative 2^-102. | spec/add.yaml range_note; sub, mul, div | draw points with the oracle generator in a scratch folder; compare through a probe. |
| D2.2 | `a - b` equals `a + (-b)` bit for bit for 1000 random pairs. | spec/sub.yaml formula | property run. |
| D2.3 | `mul` agrees with the oracle at fresh points including cross-term-dominated pairs (hi parts near 1, lo parts near 2^-53). | spec/mul.yaml formula | fresh oracle points, tolerance 2^-102. |
| D2.4 | `div` agrees with the oracle at fresh points; `(a / b) * b` is within 2^-101 relative of `a`. | spec/div.yaml | fresh oracle points; round-trip property. |
| D2.5 | `DoubleDouble::new(hi, lo)` has `hi() + lo()` equal to the exact sum hi + lo for random finite parts, and `/lo/ <= ulp(hi)/2`. | spec/double_parts.yaml formula | exact rational check in Python `fractions`. |
| D2.6 | `sqrt` agrees with the oracle at 100 fresh points within relative 2^-102. | spec/sqrt.yaml range_note | fresh oracle points. |
| D2.7 | `unit(k, n)` agrees with the oracle (cos and sin of 2 pi k / n) at 200 fresh pairs (k, n) within absolute 2^-102 per part, including n above 2^32 and k above n. | spec/unit.yaml range_note | fresh oracle points. |
| D2.8 | `fft` forward agrees with the oracle sum y_k = sum x_j e^(-2 pi i j k / n) at fresh lengths n in {1..64, 97, 128, 210, 1000} within 2^-95 of the sum of the sizes of x. | spec/dft.yaml formula, range_note | fresh oracle points. |
| D2.9 | `fft` inverse agrees with the oracle (sign + and factor 1/n) at fresh points. | spec/dft.yaml formula | fresh oracle points. |
| D2.10 | `rfft` gives outputs 0 to n/2 of the forward transform of the same real data as complex `fft`, and agrees with the oracle at fresh points. | spec/rfft.yaml formula | fresh oracle points; compare with `fft` of the same data. |
| D2.11 | `irfft` of `rfft` returns the input within 2^-95 of the sum of the sizes; `irfft` carries the factor 1/n. | spec/rfft.yaml formula | round trip at 30 lengths. |
| D2.12 | `convolve` agrees with the exact direct sum (oracle, 80 digits) at fresh lengths (n, m) within 2^-100 of the product of the sums of sizes. | spec/convolve.yaml range_note | fresh oracle points. |
| D2.13 | `czt` agrees with the oracle sum at fresh `start`, `step`, `count` within 2^-95 of the sum of the sizes of x. | spec/czt.yaml formula, range_note | fresh oracle points. |
| D2.14 | `czt` with start 0, step 1/n and count n agrees with forward `fft` within 2^-94 of the sum of the input sizes per component when 1/n is exactly representable as f64. A rounded f64 step changes the grid: at n=3, the sum of the absolute real and imaginary errors in bin 1 is greater than 3*2^-94 and less than 1e-14 for the test input. | spec/czt.yaml formula; `tests/sverif.rs` f64 grid checks | `real_round_trips_and_czt_fft_identity` at n=1,2,4,8,16,32,64,128; `non_dyadic_czt_step_cannot_represent_exact_fft_grid`. |
| D2.15 | `deconvolve` agrees with the oracle solution at fresh well-conditioned (y, h) within 2^-100 times the returned number times the size of the data. | spec/deconvolve.yaml range_note | fresh oracle points. |
| D2.16 | The f64 number returned by `deconvolve` estimates the largest over the smallest spectral size of h. Use f64 precision, not relative 2^-90: for h=[1,1/4], the exact ratio is 5/3 and the returned ratio has relative error greater than 2^-90 and at most f64::EPSILON. | spec/deconvolve.yaml formula; PLAN.md:14; `tests/sverif.rs` ratio check | `deconvolution_ratio_f64_limits_requested_tolerance`; the exact ratio 3 is checked by `convolution_and_deconvolution_variances_match_direct_sums`. |
| D2.17 | `fft_u` variances equal the direct sums var(y_k) = sum (A_kj std_dev_j)^2 for the real part, the imaginary part and the covariance, at 20 fresh lengths. | spec/dft.yaml formula; PLAN.md:36 | oracle direct sum. |
| D2.18 | `rfft_u`, `czt_u`, `convolve_u`, `deconvolve_u` variances equal the direct sums at fresh points (convolve: conv(sa^2,b^2)+conv(a^2,sb^2)+conv(sa^2,sb^2)). | spec/rfft.yaml, czt.yaml, convolve.yaml, deconvolve.yaml formula | oracle direct sums. |
| D2.19 | Every `f_u` returns value bits equal to `f` for the same input; a `std_dev` of all zeros gives variance exactly 0. | PLAN.md:37 | compare bits at 30 inputs per function. |
| D2.20 | The Bluestein path (length with a prime factor above 5) agrees with the oracle as well as the Stockham path (lengths 2^a 3^b 5^c), at lengths 7, 11, 13, 97, 1009. | spec/dft.yaml range_note | fresh oracle points. |
| D3.1 | `unit(k, 0)` returns `Error::InvalidInput` named `n`. | spec/unit.yaml range_note | one call. |
| D3.2 | `unit(k, n)` with k = u64::MAX, k = n, k = 0, n = u64::MAX returns a finite result without error; `unit(k, n)` equals `unit(k mod n, n)`. | spec/unit.yaml range_note | calls and equality. |
| D3.3 | `unit` at quarter and eighth turns (k/n = 0, 1/8, 1/4, 1/2, 3/4, 7/8 of a turn): the exact points (1,0), (0,1), (-1,0), (0,-1) are exact, and the eighth points agree with the oracle at the branch edge of the one-eighth reduction. | PLAN.md; spec/unit.yaml formula | oracle points at the reduction edges. |
| D3.4 | `sqrt`: 0 gives 0; a negative number and a non-finite number give `Error::InvalidInput` named `self`; the largest finite DoubleDouble and the smallest subnormal give a finite result or a defined error, never a panic. | spec/sqrt.yaml range_note | calls with these inputs. |
| D3.5 | `sqrt` of NaN, -infinity, +infinity returns `Error::InvalidInput`. | spec/sqrt.yaml range_note | three calls. |
| D3.6 | `add`, `sub`, `mul`, `div` with NaN or infinity input give a not-finite result (`is_finite` false), and do not panic. | spec/add.yaml range_note | calls; `is_finite`. |
| D3.7 | `mul` and `add` of values whose result is above f64::MAX give a not-finite part; `is_finite` reports false. | spec/mul.yaml range_note | one call each. |
| D3.8 | `mul` below about 1e-290 loses digits as the range_note says: the check states the measured relative error at 1e-300 and does not claim 2^-102 there. | spec/mul.yaml range_note | fresh oracle points near 1e-290..1e-310; report the error. |
| D3.9 | `div` by zero gives a not-finite result and no panic; `0 / b` gives 0. | spec/div.yaml | calls. |
| D3.10 | Subnormal, zero, negative zero and f64::MAX as `hi` of `DoubleDouble::new` give no panic; `new(NaN, 0)` has `is_finite` false. | spec/double_parts.yaml range_note | calls. |
| D3.11 | Each of the 12 explicit transform functions (`fft`, `rfft`, `irfft`, `fft_u`, `rfft_u`, `convolve`, `convolve_u`, `czt`, `czt_u`, `deconvolve`, `deconvolve_u`, and the same with an empty input) returns an error for an empty input (Error::InvalidInput or Error::Length as the spec says) and leaves `out` unchanged. | spec/dft.yaml, convolve.yaml, czt.yaml range_note; PLAN.md:26 | calls with empty slices; compare out before and after. |
| D3.12 | Each transform function returns `Error::InvalidInput` for NaN and for +-infinity in x (or a, b, y, h), naming the argument. | spec range_note of dft, convolve, czt, deconvolve | calls with NaN, inf, -inf in the first, middle and last item. |
| D3.13 | `czt` returns `Error::InvalidInput` for NaN or infinite `start` or `step`; it accepts 0, negative and subnormal start and step. | spec/czt.yaml range_note | calls. |
| D3.14 | `czt` with count 0 returns a defined error (Length or InvalidInput), not a panic. | spec/czt.yaml range_note | one call. |
| D3.15 | `fft` of length 1 returns the input; `fft` of length 2, 3, 4, 5, 7 (prime above 5) and 2^k+1 each agree with the oracle (regime change: Stockham for 2,3,5 factors, Bluestein for others). | spec/dft.yaml range_note | oracle points at the switch lengths 6, 7, 8, 9, 10, 11. |
| D3.16 | `fft` of data with the largest finite value in x: either a finite result or `Error::Overflow` naming `fft`; never a NaN output with `Ok`. | PLAN.md:28; spec/dft.yaml range_note | call with 1e308; check output finite on Ok. |
| D3.17 | `convolve` of two items at 1e200 and 1e200 gives `Error::Overflow` or a not-silent result; an intermediate value that is not finite gives `Error::Overflow`. | spec/convolve.yaml range_note | one call. |
| D3.18 | `Error::Length` is returned for a wrong `out` length and for a short `scratch` for each of fft, rfft, irfft, convolve, czt, deconvolve and the `_u` forms; `expected` and `found` carry the right numbers. | spec range_note; src/error.rs variant fields | calls with len-1 and len+1 buffers. |
| D3.19 | A `variance` or `std_dev` slice of the wrong length gives `Error::Length` naming that slice. | spec/dft.yaml | calls. |
| D3.20 | `std_dev` with a negative, NaN or infinite item gives `Error::InvalidInput` named `std_dev`, for every `_u` function. | PLAN.md:34; spec validation lines | calls with -1, NaN, inf, -0.0 (the last is accepted or rejected as PLAN.md says: not negative). |
| D3.21 | `*_scratch_len(usize::MAX)` and a huge n return `Error::Overflow`, not a panic or a wrap. | spec range_note of dft, convolve, czt; PLAN.md:28 | calls. |
| D3.22 | `Error::Overflow` is reachable from `fft_scratch_len`; `Error::Length` from `fft`; `Error::InvalidInput` from `unit`; `Error::Write` is reachable from `Display`/`Debug` formatting into a failing writer, or the file says it is unreachable. | src/error.rs variants | probe with a failing `core::fmt::Write`. |
| D3.23 | `deconvolve` returns `Error::InvalidInput` named `h` when the spectrum of h has an exact zero (for example h all zeros, h = [1, -1] with n = 2, h = [1,1] with n = 2 at frequency 1). | spec/deconvolve.yaml range_note | calls. |
| D3.24 | `deconvolve` with `y`, `h`, `out` of different lengths gives `Error::Length`. | spec/deconvolve.yaml range_note | call. |
| D3.25 | `irfft` ignores the imaginary parts of x[0] and, for an even length, of the last item: changing them leaves out bits unchanged. | spec/rfft.yaml range_note | property run. |
| D3.26 | `rfft` output length is x.len()/2 + 1 for even and odd n. | spec/rfft.yaml range_note | n = 1, 2, 3, 4, 5. |
| D3.27 | Error returned from a function leaves `out` unchanged where that costs nothing, and the doc comment says so. | PLAN.md:26 | compare out before and after for 10 error cases; `grep` the doc. |
| D3.28 | No public function panics for any input of this list in a debug build. | PLAN.md:28 | run the probe in `cargo run` debug mode. |
| D4.1 | Unit circle: re^2 + im^2 - 1 has absolute value below 2^-100 for 2000 random n and k. | spec/unit.yaml validation | fresh random pairs. |
| D4.2 | Symmetry: `unit(n-k, n)` is the complex conjugate of `unit(k, n)`; `unit(k + n/2, n)` is the negative of `unit(k, n)` for even n, bit for bit or within 2^-102. | spec/unit.yaml; root of unity | property run. |
| D4.3 | Closure: the product of `unit(a, n)` and `unit(b, n)` equals `unit(a + b, n)` within 2^-100. | spec/unit.yaml | property run. |
| D4.4 | Sum of the n roots of unity is 0 within n * 2^-102. | root of unity | one run per n. |
| D4.5 | Parseval: sum /y_k/^2 = n * sum /x_j/^2 within 2^-93 relative for `fft` forward, lengths 1 to 64 and 97. | spec/dft.yaml formula (conservation law) | property run in the oracle. |
| D4.6 | Round trip: inverse(forward(x)) = x within 2^-95 of the sum of the sizes, for lengths 1 to 200 and for 1009, 4096. | spec/dft.yaml validation | property run. |
| D4.7 | Linearity: fft(a x + b y) = a fft(x) + b fft(y) within the stated error. | spec/dft.yaml | random run. |
| D4.8 | Shift theorem: fft of x shifted by one place equals fft(x) times e^(-2 pi i k / n). | spec/dft.yaml formula | random run. |
| D4.9 | For real input, y_(n-k) agrees with the conjugate of y_k within roundoff. In the test at lengths 1 through 64 and 97, each component differs by at most n*2^-95, and the imaginary part of y_0 has absolute size at most n*2^-95. At n=7 the DC imaginary part is nonzero. | spec/rfft.yaml formula; `tests/sverif.rs` roundoff check | `fft_real_symmetry_and_half_spectrum`. |
| D4.10 | `rfft` equals the first n/2+1 outputs of complex `fft` of the same data, bit for bit or within 2^-95. | spec/rfft.yaml | property run. |
| D4.11 | Convolution theorem: `convolve(a, b)` equals `convolve(b, a)` (commutative) within the stated error; `convolve(a, [1])` equals a. | spec/convolve.yaml formula | property run. |
| D4.12 | Sum law: sum of `convolve(a, b)` equals (sum a) times (sum b) within 2^-100 relative to the product of the sums of the sizes. | spec/convolve.yaml (conservation law) | property run. |
| D4.13 | Output length of `convolve` is a.len() + b.len() - 1. | spec/convolve.yaml formula | lengths (1,1), (1,5), (5,1), (7,13). |
| D4.14 | `convolve` associativity: convolve(convolve(a,b),c) equals convolve(a,convolve(b,c)) within 2^-97. | spec/convolve.yaml | random run. |
| D4.15 | Round trip: `convolve` of `deconvolve(y, h)` (circular) with h gives y back within 2^-100 times the returned number times n. | spec/deconvolve.yaml validation | property run. |
| D4.16 | The returned number of `deconvolve` is at least 1 and equals 1 for h = delta (a unit impulse). | spec/deconvolve.yaml formula | two calls. |
| D4.17 | Linear `convolve` with zero padding agrees with the circular form of the same length. | spec/deconvolve.yaml validation | property run. |
| D4.18 | `czt` with start 0 and step 1/n agrees with the DFT within the D2.14 bound when 1/n is exactly representable as f64. A rounded f64 step changes the grid, as the n=3 error bounds in D2.14 show. With start s and step 0, every output agrees with sum x_j e^(-2 pi i j s) within 7*2^-95 per component for the test input of length 7 at s=0, 1/8 and -1/4. | spec/czt.yaml formula; `tests/sverif.rs` f64 grid checks | `real_round_trips_and_czt_fft_identity`; `non_dyadic_czt_step_cannot_represent_exact_fft_grid`; `czt_zero_count_and_zero_step`. |
| D4.19 | For forward `fft_u`, the variance sum (Re plus Im) for each output is within 2^-95 relative of n*s^2 when every input has real-only standard uncertainty s. With standard uncertainty s in both components of every input, the sum is within 2^-95 relative of 2*n*s^2. | PLAN.md:36; `tests/sverif.rs` variance check | `uniform_uncertainty_conserves_total_variance` checks both cases at s=1/4 and lengths 1 through 30. |
| D4.20 | Variances are never negative; the covariance satisfies /cov/^2 <= var Re * var Im (within 2^-95). | PLAN.md:35 | property run. |
| D4.21 | `add` is commutative, `mul` is commutative, bit for bit; `a + 0 = a`, `a * 1 = a`. | spec/add.yaml, mul.yaml | property run. |
| D4.22 | `sqrt(x)^2` equals x within relative 2^-101 for x > 0; `sqrt` is monotone non-decreasing. | spec/sqrt.yaml | property run on 1000 sorted points. |
| D4.23 | `hi() + lo()` renormalised: /lo/ <= half an ulp of hi for every result of the four operations when finite. | spec/double_parts.yaml formula | property run. |
| D4.24 | Error growth with the length is reported in docs/ (not a pass condition). | PLAN.md:41 | `grep -n 'growth' docs/benchmarks.md`. |
| D5.1 | C library `capi/` exposes 28 functions: `rm_xprecfft_` new, from, hi, lo, is_finite, add, sub, mul, div, neg, sqrt, unit, fft_scratch_len, convolve_scratch_len, czt_scratch_len, deconvolve_scratch_len, fft, rfft, irfft, fft_u, rfft_u, convolve, convolve_u, czt, czt_u, deconvolve, deconvolve_u, amplitude_phase_uncertainty. | capi/include/ricemath_xprec_fft.h:38-65 | `grep -c '^int32_t rm_xprecfft_' header` and compare with the list. |
| D5.2 | Every public Rust function has a C function (fft, rfft, irfft, fft_u, rfft_u, convolve, convolve_u, czt, czt_u, deconvolve, deconvolve_u, unit, sqrt, the four scratch lengths, the operators, new/hi/lo/is_finite). | src/lib.rs:25-30; header | name diff. |
| D5.3 | C error codes: SUCCESS 0, INVALID_INPUT 1, LENGTH 2, OVERFLOW 3, NULL_POINTER 4, INTERNAL 5; the Rust variants InvalidInput, Length, Overflow map to 1, 2, 3 and `Write` maps to a documented code (INTERNAL). | header:9-11; src/error.rs | read the C mapping with a line filter; call each failing case from a C probe. |
| D5.4 | A null pointer in any C argument gives code 4 and no crash, for each of the 28 functions. | header; AGENTS.md:4.3 | C probe calling with NULL. |
| D5.5 | The C `detail` struct carries the name and the reason of the error. | header:33 | C probe. |
| D5.6 | C replays the fixtures within the route tolerances (same tolerance as Rust). | tests/fixtures/values.tsv; spec fixture fields | run the C replay target of the gate. |
| D5.7 | Wasm `wasm/` exposes ddNew, ddFrom, ddHi, ddLo, ddIsFinite, ddAdd, ddSub, ddMul, ddDiv, ddNeg, ddSqrt, unit, fftScratchLen, convolveScratchLen, cztScratchLen, deconvolveScratchLen, fft, rfft, irfft, convolve, czt, deconvolve, amplitudePhaseUncertainty; the `_u` forms come through `stdDev` options. | wasm/js/index.d.ts:54-86 | `grep -n` on `index.d.ts` and `index.js`. |
| D5.8 | Wasm errors are `XprecFftError` with kind `invalid_input`, `length`, `overflow` or `internal`. | wasm/js/index.d.ts:2,8 | call each failing case under Node. |
| D5.9 | Wasm replays the fixtures within the route tolerances under Node. | AGENTS.md:4.7 | gate Node step. |
| D5.10 | Go pure `go/` exposes NewDoubleDouble, FromFloat64, Zero, One, Hi, Lo, IsFinite, Neg, Add, Sub, Mul, Div, Sqrt, Unit, FftScratchLen, ConvolveScratchLen, CztScratchLen, DeconvolveScratchLen, Fft, Rfft, Irfft, FftU, RfftU, Convolve, ConvolveU, Czt, CztU, Deconvolve, DeconvolveU. | `grep -n '^func [A-Z]' go/*.go` | name diff against the Rust list. |
| D5.11 | Go errors: `ErrInvalidInput`, `ErrLength`, `ErrOverflow`, `ErrWrite` with `errors.Is` through `*InvalidInputError`, `*LengthError`, `*OverflowError`, `*WriteError`; each of the three reachable variants is returned from a public call. | go/errors.go:13-65 | Go probe with `errors.Is` and `errors.As`. |
| D5.12 | Go cgo `go/cgo/` exposes Unit, the four scratch lengths, Fft, Rfft, Irfft, FftU, RfftU, Convolve, ConvolveU, Czt, CztU, Deconvolve, DeconvolveU and maps the C code 5 to `*InternalError`. | go/cgo/xprecfftcgo.go:47,127-245 | `grep -n '^func [A-Z]'`. |
| D5.13 | Go pure and Go cgo agree bit for bit with each other and with Rust on 50 fresh points of fft, convolve, czt and deconvolve. | go/, go/cgo/ | probe that prints bits; compare. |
| D5.14 | Go and C each replay the fixtures within the route tolerances. | tests/fixtures/values.tsv | gate Go step. |
| D5.15 | Python ctypes `python/pyrmathxprecfft/` exposes fft, rfft, irfft, czt, convolve, deconvolve (with optional `std_dev`), new, from_float, hi, lo, is_finite, add, sub, mul, div, neg, sqrt, unit, the four scratch lengths, amplitude_phase_uncertainty. | python/pyrmathxprecfft/__init__.py (`grep -n '^def '`) | name diff. |
| D5.16 | Python errors: `XprecFftError` (a `ValueError`) and `XprecFftOverflowError` (also an `OverflowError`) map invalid input, length, overflow and internal codes. | python/pyrmathxprecfft/__init__.py:26-37 | call each failing case. |
| D5.17 | Python replays the fixtures within the route tolerances. | AGENTS.md:4.8 | gate Python step. |
| D5.18 | pyo3 is named as a done-bar surface by owner decision (plans 13 and 41); it is not on the base, so no D5 finding is raised for its absence. | task text D5 | `ls` shows no pyo3 folder. |
| D5.19 | Each binding returns the same value bits as Rust for the same input on 50 fresh points per function (the Rust `reference` is the baseline). | spec fixture fields | probe per binding. |
| D5.20 | The binding documents (docs/c-api.md, docs/go.md) list the same functions as the headers. | docs/c-api.md, docs/go.md | `grep` function names. |
| D5.21 | PLAN.md:54 (`C library, then wasm, then Python`) is outdated for Go; this is a doc finding at most. | PLAN.md:54; task text D5 | read. |
| D6.1 | Each public item of `src/` has a doc comment with units, the valid range, the citation and the f32 rule. | AGENTS.md:4.2; task text D6 | `RUSTDOCFLAGS='-D missing_docs' cargo doc`; read of the doc text with grep. |
| D6.2 | Each public function has one example that compiles (a doc test that passes). | AGENTS.md:4.2 | `cargo test --doc`. |
| D6.3 | The doc of each function says which f32 rule applies. The crate has no f32 form (PLAN.md:21), so the doc says `no f32 form` or the doc text of the crate does, once. | task text D6; PLAN.md:21 | grep `f32` in `src/` docs. |
| D6.4 | Each doc names its errors and says whether `out` is unchanged on error. | PLAN.md:26 | grep `# Errors` in docs. |
| D6.5 | Each spec `citations` entry with `locator: missing` and `read: none` is listed in docs/missing-citations.txt or has a read note. | spec/*.yaml citations; AGENTS.md:1.1 | compare the lists. |
| D6.6 | `docs/bibliography/functions.toml` has an entry for each public function. | AGENTS.md:3.4 | `python3 -I tools/bibliography.py --check`. |
| D6.7 | `README.md` function list matches `src/lib.rs` exports. | AGENTS.md:3.1 | name diff. |
| D6.8 | The documents name no build machine, no development branch, no absolute path of a machine. | AGENTS.md:1.4 | `grep -rn '/home/\//data' docs README.md src`. |
| D6.9 | The uncertainty documents say that sample errors are independent. | PLAN.md:35 | `grep -rn 'independent' docs src`. |
| D7.1 | Every value in tests/fixtures/values.tsv comes from `tools/oracle/gen_fixtures.py` (80-digit mpmath); the generator does not call the crate. | AGENTS.md:2.1; PLAN.md:46 | after the reads of SVERIF-2: grep the generator for crate calls; `tests/fixtures/MANIFEST` hash check. |
| D7.2 | The columns of values.tsv are function, args, error, value, scale; each number has hi and lo. | PLAN.md:46 | `head -1 tests/fixtures/values.tsv`. |
| D7.3 | The fixture row counts match the spec validation lines: add, sub, mul, div 108 each; unit 30; dft 24; rfft 12; convolve 4; czt 2; deconvolve 3; sqrt 8. | spec/*.yaml validation | `cut -f1 values.tsv / sort / uniq -c`. |
| D7.4 | No test tolerance is wider than the spec: 2^-102 for the four operations and sqrt; 2^-102 absolute for unit; 2^-95 for fft and czt; 2^-100 for convolve and deconvolve. | spec range_note fields | read the tolerance constants with grep. |
| D7.5 | No test carries `#[ignore]` without a reason string. | task text D7 | `grep -rn '#\[ignore' tests/` shows a reason in each. |
| D7.6 | Each `test` named in the spec validation lines exists as a test function. | spec/*.yaml validation | `cargo test -- --list` against the names. |
| D7.7 | Every spec validation line of route P is a property that the test checks (the test does not only call the function). | spec validation | read of the named test, one by one. |
| D7.8 | The test files do not use a reference value that the crate computed (no round trip as the only check of a value). | AGENTS.md:2.1 | read of the replay tests. |
| D7.9 | The gate ends with `GATE GREEN` and needs no network. | AGENTS.md:4.4 | `bash tools/gate.sh / tail -1`. |
