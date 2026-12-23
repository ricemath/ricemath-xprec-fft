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
