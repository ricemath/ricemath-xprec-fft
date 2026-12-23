# Benchmarks

## Forward transform of 4,096 points

Method: run `cargo test --release --test bench_roots -- --ignored --nocapture`. The program makes
one forward `fft` of 4,096 samples 50 times and prints the mean time of one call. Run it on a quiet
machine. The samples are the same in both runs.

| Code | Time per call |
| --- | --- |
| Before: one series per root of unity | 13.8 ms |
| After: one eighth of the roots by series, the rest by exchange and sign | 7.1 to 8.0 ms |

The gain is about 1.8 times. Every output bit is the same before and after: the tests in
`src/turn.rs` compare each root with the old code for every length up to 512 and for some larger
lengths.
