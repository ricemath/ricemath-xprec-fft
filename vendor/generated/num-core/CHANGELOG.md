# Changelog

All notable changes to this crate are recorded here. The format follows Keep a Changelog, and the
crate follows Semantic Versioning.

## Unreleased

- Rust: `Measured::<f32>::constant` and `Measured::<f64>::constant` make a measured value in a `const` item. A bad `std_dev` panics (a build error in a `const` item).
- `UncertainError`, `Unavailable` and `BulkError` implement `core::error::Error`, so `?` on `Measured::new` works in a `Box<dyn Error>` function. No change to a function or a result.
- Doc comments of `Dual`, `Fraction` and `Measured` functions get a `# References` part that names the method section. No result changes.
- The GitHub `gate` workflow runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests; task branches are gated on the owner's machines. No code change.

## 0.1.3 - unreleased

- New type `Fraction`: one exact fraction of two `i128` integers, always reduced, with checked arithmetic, an exact order, `to_float` (one rounding, ties to even) and `from_float_exact`. No operator traits. No change to existing functions or their results.
- New module `measured`: `Measured`, `Uncertain`, `Unavailable`, `Field` and `UncertainError` for numbers with a standard deviation.
- `Measured::from_fraction` makes an input with deviation 0 from a `Fraction`, rounded once to nearest; it returns `None` when the value cannot be a float.
- `WarningKind::OutsideCalibration` (text `outside_calibration: <input>`). `Measured::exact`, `value` and `std_dev` are `const fn`. New sealed trait `measured::MeasuredFloat` (f32, f64), a supertrait of `Float`, bounds `Measured::new`, `exact` and `from_fraction`; its method names start with `measured_`. No change to a float bit.
- New module `bulk` (no allocation): `RunningSummary` (count, failed, mean, variance, smallest and largest with their rows; Welford update, pairwise merge), `LimitCount`, `Histogram` with `quantile_bounds`, `Groups`, `BulkStatistics` and `BulkError`. Rows pushed in order give equal bits for any chunk size; after a `merge` the last bits of the mean and the variance can differ. No change to a float bit.

## 0.1.2 - 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## 0.1.1 - 2026-12-08

- Package and release fixes. No result bits changed.

## 0.1.0 - 2026-12-07

- Sealed `Scalar`, `BaseFloat`, `Real` and `Float` bounds for f32 and f64.
- Fixed-size dual numbers with arithmetic and elementary functions, checked against independent
  value and derivative fixtures.
- Always `no_std`, no allocation, MSRV 1.85 and only libm with its default features.
- Offline package validation, both libm feature choices and compatibility guidance.
