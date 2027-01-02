# Performance of the Blood port

This page is for the developers of the library. It holds the measurements taken before any change to the library code.

## How to run

Use a disposable copy of `blood/`, not the repository. Every call uses the settings of the Blood gate step:

```
cd <copy of blood/>
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
nice -n 10 blood bench --samples 5            # twice or more, on the same computer
nice -n 10 blood bench --samples 5 --save before
nice -n 10 blood profile example.main --alloc
```

The gate only compiles `blood/bench/` with `blood check`. It runs no benchmark and compares no time.
Files that `--save` writes stay out of git.

## Environment

- Compiler: `blood 0.0.25`
- Operating system: Linux 7.0 (Ubuntu kernel)
- Processor architecture: x86_64 (Intel, family 6 model 79 as `blood profile` reports it)
- Build mode: `-O3` (the default of `blood bench`)
- The computer was shared with other jobs (load 23 on 48 CPUs), so the noise is high.
- Line samples were not available (the kernel setting `perf_event_paranoid` does not allow them), so `blood profile --lines` was not run. The findings below come from `blood bench` runs, `blood profile --alloc` and reading the code.

## Coverage of `blood/bench/`

`blood/bench/bench.blood` has one `bench_*` function for each public function of the library that computes a result, with 16 or fewer samples or 20 samples. The count (17 functions) is below 40, so none is omitted except those below. The inputs come from the formulas of `samples` and `reals` in `examples/blood_table.rs`. Each result goes to the return value through `black_box`.

Not benchmarked (they compute no result, or they are thin wrappers or getters of one of the listed cases): `DoubleDouble.hi`, `DoubleDouble.lo`, `DoubleDouble.is_finite`, `DoubleDouble.neg`, `DoubleDouble.from`, `DoubleDouble.new`, the comparisons `partial_cmp`, `lt`, `le`, `gt`, `ge`, `Error.message`, `fill_roots`, `fft_scratch_len`, `convolve_scratch_len`, `deconvolve_scratch_len`, `deconvolve_f32` (it calls `deconvolve` and rounds once).

## Baseline values (median ns per iteration)

Three runs of `blood bench` on one computer. When the runs differ by more than 10 %, the range is shown.

| Benchmark | ns / iteration |
|---|---|
| double_add | 14 to 27 |
| double_sub | 16 to 23 |
| double_mul | 8 to 14 |
| double_div | 70 to 145 |
| double_sqrt | 2.5 to 3.2 |
| unit (3, 17) | 3000 to 4200 |
| fft_forward_16 | 19300 to 20200 (within 5 %) |
| fft_inverse_16 | 17700 to 20000 |
| fft_bluestein_17 | 284000 to 524000 |
| rfft_20 | 56000 to 85500 |
| irfft_20 | 56700 to 68100 |
| fft_u_16 | 39200 to 72800 |
| rfft_u_20 | 135800 to 203100 |
| convolve_8x5 | 50200 to 63800 |
| convolve_u_8x5 | 233000 to 309000 |
| deconvolve_16 | 54000 to 101900 |
| deconvolve_u_16 | 127000 to 255000 |

The scalar values (`double_*`, `double_sqrt`) are so small that the loop and the timer add a large part; treat them as order of size only. A later run that needs a tighter range must run on a quiet computer.

## Profile findings

`blood profile example.main --alloc`: 34 allocations, 8.5 KiB, no buffer copies. The main sites:

- `stock_pass` (`xprec_fft/fourier.blood:85`): 9 allocations in the small example, the largest count.
- `transform` (`fourier.blood:125`, `126`) and `fft` (`fourier.blood:209`): a new list of the size of the input on each call.
- `pr_core` (`products.blood:84`, `85`, `88`): new lists for each product.

Time is in the Bluestein path (`fft_bluestein_17` is about 15 times `fft_forward_16`), in the `_u` forms (about 2 to 4 times their plain form) and in `DoubleDouble.div`.

## Replay coverage before the change

- The replay tests: `blood test` gives 52 tests in the copy; 50 pass there. The two that fail in a bare copy need the table `target/blood/table.tsv` from `cargo run --example blood_table`, which the gate step writes. The task that adds `blood/bench/` does not change a test.
- `Not ported` entries in `blood/xprec_fft/products.blood`: `czt`, `czt_scratch_len`, `czt_u`, `czt_f32` (4 entries). This task adds none.

## Attempted changes

### 1. `stock_pass`: hoist the twiddle lookups out of the inner loops

Measured hotspot: `stock_pass` calls `tw_at` (two `%` operations and a list read) for every `(p, q, j, i)` step, although the radix roots depend only on `i * j % r` and the per-`p` factor does not change in the `q` loop. The change computes both once (`rt` before the loops, `wp` per `p`). The values are the same table entries, so the float operations and their order do not change; no fused operation, no overflow mode, no signature change.

Result, two runs of `blood bench --samples 5` (median ns per iteration, before is the baseline table above):

| Benchmark | before | after |
|---|---|---|
| fft_forward_16 | 19300 to 20200 | 16800 to 26600 |
| fft_inverse_16 | 17700 to 20000 | 14000 to 16900 |
| fft_bluestein_17 | 284000 to 524000 | 227600 to 233400 |
| fft_u_16 | 39200 to 72800 | 29000 to 35700 |

The computer was shared, so runs differ by more than 10 %. The gain is visible at the low end in the Bluestein path and in `fft_u_16`; for `fft_forward_16` it is below the noise. The change stays because it removes repeated work in the measured hotspot and costs no clarity.

Replay: with the Rust table from `cargo run --example blood_table` at `target/blood/table.tsv` (the copy sits in `target/blood/<dir>/`, as in the gate step), `blood test` gives 52 run, 52 pass. The two tests that fail in a copy without the table read `../table.tsv`; the failure came from the missing table, not from this change.

### 2. `transform` (`fourier.blood`)

No change. It has no status value made by hand: the `?? 0` and `?? ComplexDouble { }` fallbacks sit on values that `is_smooth` and the size checks already bound, and `fails` with `?` would not say the same for a private function that returns no error. Its buffers (`work`, `tw`, `a`, `b`) are made once per call, outside every loop, so no borrowed parameter or reused buffer removes a copy in a loop.

### 3. `pr_core` (`products.blood`)

No change. It has `fails` with `?` already for the scratch length. The three `try fft(...)` checks turn any error of `fft` into `Overflow` of the named function; `?` would pass the original error kind, so that change would alter the error behavior. The six buffers are made once per call, outside loops; the copy loops fill padded buffers and are needed.

No code changed for these two files, so `blood test` and the replay result are the same as for change 1.

### Not done

All modules of the task are now handled: `stock_pass` changed, `transform` and `pr_core` checked with no change needed. No public signature changed, so no change-log part was written. No compiler fault was found, so `COMPILER-BUGS.md` has no new section.
