# Benchmarks

## Forward transform of 4,096 points

Method: run `cargo test --release --test bench_roots -- --ignored --nocapture`. The program makes
one forward `fft` of 4,096 samples 50 times and prints the mean time of one call. Run it on a quiet
machine. The samples are the same in both runs.

The two rows were measured in the same session, one after the other, with the same program.

| Code | Time per call |
| --- | --- |
| Before: one series per root of unity | 18.5 to 22.5 ms |
| After: one eighth of the roots by series, the rest by exchange and sign | 12.9 to 15.0 ms |

The gain is about 1.4 times (1.3 times or more in every pair of runs). The gain depends on load, so
read it as a ratio of two runs made close in time. Every output bit is the same before and after: the tests in
`src/turn.rs` compare each root with the old code for every length up to 512 and for some larger
lengths. The ignored test `fill_roots_bits_for_every_length_up_to_4096` (run with
`cargo test --release --lib fill_roots_bits_for_every_length_up_to_4096 -- --ignored --nocapture`)
compares every length from 1 to 4,096 (4,096 lengths in all). No length differed, so no length
keeps the direct value.

## Table batches and SIMD candidates

No functions are selected for table batch calls. This library computes with
`DoubleDouble` and `ComplexDouble` samples. Its main calls already take whole
arrays and use output and scratch buffers from the caller. It has no plain `f64`
formula for one independent table row. Thus no Rust, C or Python batch calls are
added, and no batch bit or length tests apply.

In particular, `czt` takes `f64` values for `start` and `step`, but each call
transforms a whole array. `deconvolve` returns an `f64` condition estimate, but
that estimate depends on whole arrays. Neither is an element formula.
The `_f32`, `_ratio` and `_u` forms do not change this choice.

The table below reviews the existing operations for possible future SIMD work.
A candidate is a place to investigate, not a claim of a measured speed gain.

| Operation | Table batch choice | SIMD decision and reason |
| --- | --- | --- |
| `DoubleDouble::new`, addition and subtraction | Excluded: double-double arithmetic. | Candidate: fixed sequences of additions and subtractions. |
| Double-double multiplication and division | Excluded: double-double arithmetic. | Candidate for arithmetic lanes, subject to exact product residuals. The scalar product uses explicit `libm::fma`; a replacement must preserve its bits. Division uses fixed correction steps. |
| `DoubleDouble::sqrt` | Excluded: double-double input and output. | Candidate: one square root and two fixed correction steps. Input checks and zero handling need separate treatment. |
| `DoubleDouble::hi`, `lo`, `is_finite`, conversions and negation | Excluded: type access and support operations. | No arithmetic kernel is selected: these read parts, check them, convert them or change signs. |
| `unit` | Excluded: integer inputs and a double-double complex output. | Excluded as a whole: it computes sine and cosine, with integer angle reduction and a series. |
| `fft`, `rfft`, `irfft` | Excluded: whole-array transforms. | Candidate inside the butterfly and scaling loops. Their arithmetic can run across independent outputs. Root generation and data movement need separate review. |
| `convolve` | Excluded: whole-array convolution. | Candidate inside transforms and products of spectral elements. The full call also needs roots, scratch buffers and data movement. |
| `czt` | Excluded: whole-array transform. | Candidate inside transforms and products of spectral elements. The full call also computes trigonometric chirp factors. |
| `deconvolve` | Excluded: whole-array deconvolution. | Candidate inside transforms, spectral division and magnitude calculations. The condition estimate needs reductions; their scalar order must stay fixed. |
| `fft_u`, `rfft_u`, `convolve_u`, `czt_u`, `deconvolve_u` | Excluded: whole-array uncertainty propagation. | Candidate inside arithmetic loops and variance sums. Each output sum must keep its scalar order. These calls also use transforms. |
| `fft_scratch_len`, `convolve_scratch_len`, `czt_scratch_len`, `deconvolve_scratch_len` | Excluded: integer buffer-size queries. | Excluded: these check lengths and compute integer sizes, not sample arithmetic. |

Any future SIMD work must keep the bits of the scalar operations. It must not
contract separate operations into fused multiply-add or reorder a sum. Explicit
`libm::fma` in the scalar double-double product must retain its defined role.
No SIMD kernel or new timing measurement is part of this change. The timing
figures above describe the earlier root-generation change, not a SIMD result.
