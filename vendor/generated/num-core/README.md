# ricemath-core

This crate gives the ricemath crates shared number traits for `f32` and `f64`. It also gives a dual
number, which works out a value and its exact slopes (first derivatives) in one pass.

What you can do with it:

- Write one function that works for plain `f32`, plain `f64` and dual numbers (`Scalar`, `Real`).
- Get the exact slope of a formula without a finite-difference step (`Dual::variable`, `Dual::parts`).
- Get the slopes for many inputs at once with `Dual<f64, N>`.
- Add a function that this crate does not have, from its value and derivative (`Dual::chain`, `Dual::chain2`).
- Round, compare and test plain floats in generic code (`BaseFloat`).
- Read the bits of a float or step to the next float (`Float`).

See the [page of this library](https://github.com/ricemath/ricemath-num-core/blob/main/docs/pages/functions.md)
for words to know, a map of the parts, and more detail on each item.

This crate is for Rust only. The other ricemath libraries have packages for other languages.

- `no_std`, always.
- No allocation.
- One dependency: `libm`.
- `f32` and `f64`, and the dual number `Dual<T, N>` over them.
- Each float result has the bits of a direct `libm` call or a stated expression.
- Same bits on every platform with the same `libm` version. See the
  [compatibility notes](https://github.com/ricemath/ricemath-num-core/blob/main/docs/compatibility.md)
  for NaNs.

## In plain words

This crate is a small helper for the other ricemath crates. It holds the number types that they share.

- A *trait* is a Rust name for a set of abilities. A number type that has the trait can do those things.
- A *dual number* holds a value and its slopes (first derivatives). When you do maths with it, the
  slopes follow the value, and you get both answers at once.
- A *sealed* trait is a trait that only this crate can implement. Your own types cannot join it.

Who needs this crate:

- You write numeric code that must work with plain floats and with derivatives.
- You use another ricemath crate, and it asks for this crate.

Who does not need it:

- You only want maths functions on plain `f32` or `f64`. Use the `f32` and `f64` methods of Rust.
- You work in a language other than Rust. Use the package of that language.

Example: a function that works for `f64` and for `Dual<f64, 1>`.

```rust
use ricemath_core::{Dual, Scalar};

fn double_sin<T: Scalar>(x: T) -> T {
    x.sin() * T::TWO
}

let plain = double_sin(0.0_f64);
assert_eq!(plain, 0.0);

let x = Dual::new(0.0_f64, [1.0]);
let y = double_sin(x);
assert_eq!(y.value(), 0.0);
assert_eq!(y.parts(), &[2.0]); // 2 * cos(0) = 2
```

## Install

```sh
cargo add ricemath-core
```

Or add this line to the `[dependencies]` table of your `Cargo.toml`:

```toml
ricemath-core = "0.1"
```

## Quick start

```rust
use ricemath_core::{Dual, Scalar};
fn dual_derivative_example() {
    let x = Dual::new(3.0_f32, [1.0]);
    let square = x * x;
    assert_eq!(square.value(), 9.0);
    assert_eq!(square.parts(), &[6.0]);
}
dual_derivative_example();
```

The seed part `[1.0]` means differentiation with respect to `x`. The result holds the value of
`x * x` and its first derivative.

## Public items

The crate has four traits (`Scalar`, `BaseFloat`, `Real`, `Float`) and one type (`Dual`).
All traits are sealed. The table shows which type has which trait.

| Trait | `f32` | `f64` | `Dual<f32, N>` | `Dual<f64, N>` |
|---|---|---|---|---|
| `Scalar` | yes | yes | yes | yes |
| `BaseFloat` | yes | yes | no | no |
| `Real` | yes | yes | yes | yes |
| `Float` | yes | yes | no | no |

### `Scalar`

In plain words: the set of abilities of every number type of this crate. It gives arithmetic
(`+ - * /` and negation), constants and the maths functions.

Signature: `pub trait Scalar: Copy + Debug + Add + Sub + Mul + Div + Neg` (sealed).

Inputs and limits:

- Constants: `ZERO`, `ONE`, `TWO`, `HALF`, `PI`.
- Functions of one number: `abs`, `sqrt`, `cbrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `log2`, `log10`,
  `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`,
  `erf`, `erfc`.
- Functions of two numbers: `atan2` (`self` is the ordinate), `hypot`, `powf`.
- Conversions: `from_f64`, `from_base`, `value`, `to_work`, `from_work`.
- Chain rules: `chain` and `chain2` (see `Dual` below).
- Types: `Base` is the plain float inside. `Work` is the type for inner work.

Result: a value of the same type. A function outside its domain gives NaN, as `libm` does.
For a dual number, an undefined slope is NaN, and an inactive slope stays zero.

Errors or panics: none.

```rust
use ricemath_core::Scalar;

fn hypotenuse<T: Scalar>(a: T, b: T) -> T {
    a.hypot(b)
}
assert_eq!(hypotenuse(3.0_f64, 4.0), 5.0);
assert_eq!(hypotenuse(6.0_f32, 8.0), 10.0);
```

### `BaseFloat`

In plain words: the extra abilities of a plain float: order, constants, rounding and tests.
A dual number does not have it.

Signature: `pub trait BaseFloat: Scalar<Base = Self> + Display + Default + PartialOrd + From<u16> + ...` (sealed).

Inputs and limits:

- Constants: `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`, `NAN`, `INFINITY`,
  `NEG_INFINITY`, `TAU`, `FRAC_PI_2`, `LN_10`.
- Tests: `is_nan`, `is_finite`, `is_sign_negative`.
- Rounding: `floor`, `ceil`, `round`.
- Other: `from_u32`, `copysign`, `min`, `max`.
- `min(a, b)` gives `a` if `a < b`, and `b` in all other cases, also for NaN. `max` is the same with `>`.

Result: a value of the same type, or a `bool` for the tests.

Errors or panics: none.

```rust
use ricemath_core::BaseFloat;

fn clamp01<T: BaseFloat>(x: T) -> T {
    x.max(T::ZERO).min(T::ONE)
}
assert_eq!(clamp01(1.5_f64), 1.0);
assert_eq!(clamp01(-2.0_f32), 0.0);
assert!(f64::NAN.is_nan());
```

### `Real`

In plain words: a marker for number types that are never more precise than `f64`. Write a function
with this bound when it must accept `f32`, `f64` and dual numbers.

Signature: `pub trait Real: Scalar` (sealed, no methods).

Inputs and limits: `f32`, `f64`, `Dual<f32, N>` and `Dual<f64, N>` have it. A `BaseFloat` alone does
not promise it.

Result: no value. It is a bound only.

Errors or panics: none.

```rust
use ricemath_core::{Dual, Real};

fn square<T: Real>(x: T) -> T {
    x * x
}
assert_eq!(square(3.0_f64), 9.0);
assert_eq!(square(Dual::new(3.0_f64, [1.0])).parts(), &[6.0]);
```

### `Float`

In plain words: a marker for `f32` and `f64` only. This set never grows. Use it when a function
cannot work with dual numbers.

Signature: `pub trait Float: BaseFloat + Real` (sealed).

Inputs and limits:

- It adds `to_f64`, `from_usize`, `mul_add`, `ln_gamma`, `frexp`, `ldexp`, `next_up`, `next_down`,
  `to_bits_u64` and `from_bits_u64`.
- `from_usize` rounds to the precision of the target type.
- A `Dual` is never a `Float`. The compiler rejects it.

Result: a value of the same type, or the type named by the method.

Errors or panics: none.

```rust
use ricemath_core::Float;

fn bits<T: Float>(x: T) -> u64 {
    x.to_bits_u64()
}
assert_eq!(bits(1.0_f64), 1.0_f64.to_bits());
assert_eq!(<f32 as Float>::from_usize(3), 3.0);
assert_eq!(2.0_f32.to_f64(), 2.0_f64);
```

### `Dual<T, N>`

In plain words: a value and `N` first derivatives (slopes) in one `Copy` type. `T` is `f32` or `f64`.
`N` is the number of independent variables.

Signature: `pub struct Dual<T, const N: usize>`.

Inputs and limits: it has `+ - * /` and negation, and all `Scalar` functions. It has no order. It
does not allocate.

Result: each operation gives a new `Dual` with the value and the slopes of the answer.

Errors or panics: none.

```rust
use ricemath_core::{Dual, Scalar};

// f(x, y) = x * y, at x = 2 and y = 5.
let x = Dual::<f64, 2>::variable(2.0, 0).unwrap();
let y = Dual::<f64, 2>::variable(5.0, 1).unwrap();
let f = x * y;
assert_eq!(f.value(), 10.0);
assert_eq!(f.parts(), &[5.0, 2.0]); // df/dx = y, df/dy = x
```

### `Dual::new`

In plain words: build a dual number from a value and its slopes.

Signature: `pub const fn new(value: T, parts: [T; N]) -> Self`.

Inputs and limits: give one part for each variable.

Result: the dual number.

Errors or panics: none.

```rust
use ricemath_core::Dual;
let d = Dual::new(2.0_f64, [3.0]);
assert_eq!(d.value(), 2.0);
assert_eq!(d.parts(), &[3.0]);
```

### `Dual::constant`

In plain words: lift a plain number into a dual calculation. All slopes are zero.

Signature: `pub fn constant(value: T) -> Self`.

Inputs and limits: any value of `T`.

Result: a dual number with zero slopes.

Errors or panics: none.

```rust
use ricemath_core::Dual;
assert_eq!(Dual::<f32, 2>::constant(2.0).parts(), &[0.0, 0.0]);
```

### `Dual::variable`

In plain words: make a variable. One slope is one, and the other slopes are zero.

Signature: `pub fn variable(value: T, index: usize) -> Option<Self>`.

Inputs and limits: `index` must be in `0..N`. When `N` is zero, no index is valid.

Result: `Some(dual)`, or `None` for a bad index.

Errors or panics: no panic. A bad index gives `None`.

```rust
use ricemath_core::Dual;
assert_eq!(Dual::<f64, 1>::variable(2.0, 0), Some(Dual::new(2.0, [1.0])));
assert_eq!(Dual::<f64, 1>::variable(2.0, 1), None);
```

### `Dual::parts`

In plain words: read the slopes.

Signature: `pub const fn parts(&self) -> &[T; N]`.

Inputs and limits: none. The order is the order of the seeds.

Result: a borrowed array of `N` slopes.

Errors or panics: none.

```rust
use ricemath_core::Dual;
assert_eq!(Dual::new(1.0_f64, [2.0]).parts(), &[2.0]);
```

### `Dual::value`

In plain words: read the plain value, without the slopes.

Signature: `pub const fn value(self) -> T`.

Inputs and limits: none.

Result: the value.

Errors or panics: none.

```rust
use ricemath_core::Dual;
assert_eq!(Dual::<f64, 0>::constant(2.0).value(), 2.0);
```

### `Dual::chain`

In plain words: apply the chain rule for a function of one number. You give the value of the
function and its derivative. Use it to add a function that this crate does not have.

Signature: `pub fn chain(self, value: T, derivative: T) -> Self`.

Inputs and limits: `derivative` is the derivative of the function at the old value. Each slope is
multiplied by it. Inactive slopes stay zero.

Result: a dual number with the new value.

Errors or panics: none.

```rust
use ricemath_core::Dual;
// f(x) = x * x at x = 2: value 4, derivative 4.
let d = Dual::new(2.0_f64, [1.0]).chain(4.0, 4.0);
assert_eq!(d.value(), 4.0);
assert_eq!(d.parts(), &[4.0]);
```

### `Dual::chain2`

In plain words: the same for a function of two numbers.

Signature: `pub fn chain2(self, other: Self, value: T, left: T, right: T) -> Self`.

Inputs and limits: `left` and `right` are the partial derivatives for `self` and `other`. Both
numbers must have the same `N`.

Result: a dual number with the new value.

Errors or panics: none.

```rust
use ricemath_core::Dual;
// f(a, b) = a + b, with a = b = 2 and both seeded.
let a = Dual::new(2.0_f64, [1.0]);
let d = a.chain2(a, 4.0, 1.0, 1.0);
assert_eq!(d.value(), 4.0);
assert_eq!(d.parts(), &[2.0]);
```

### `Measured`

A number with its standard deviation (the size of its uncertainty). Use `Measured::new(value, std_dev)` for `f32` or `f64`. It returns an error when `std_dev` is negative, infinite or NaN. The value is not checked here: the function that receives it checks the range. `Measured::exact(value)` sets the deviation to 0. In Rust, `Measured::<f64>::constant(value, std_dev)` (and `f32`) makes a value with a deviation in a `const` item; a bad deviation panics, which is a build error there. Read the parts with `value()` and `std_dev()`. `Measured::from_fraction(f)` takes an exact `Fraction` and returns `None` when `to_float` gives `None`; its deviation is 0. A deviation of 0 means "no measurement uncertainty", not an exact match: the value can differ from the fraction by one rounding, for example 1/3.

The module `ricemath_core::measured` also holds `Uncertain` (an output with a deviation and an optional warning), `Unavailable` (why an output is missing), `Field` (one output of a function with more outputs) and `UncertainError`. There is no plain-error variant: a library keeps its own plain error type. A library may re-export these types later in place of its local type. `Measured` has the C layout of `rm_measured`: value first, then deviation. `WarningKind` has `NearLimit` (text `near_limit: <input>`) and `OutsideCalibration` (an input is outside the range of the data behind a formula; text `outside_calibration: <input>`). `Measured::exact`, `value` and `std_dev` are `const fn`. `Measured::new`, `exact` and `from_fraction` are bounded by the sealed trait `measured::MeasuredFloat` (f32 and f64; method names start with `measured_`), which `Float` has as a supertrait, so a library trait can add it as a supertrait with no ambiguous name. The error is `UncertainError`; a library makes its own error from it with `From` (see the rustdoc of `UncertainError`).

```rust
use ricemath_core::measured::Measured;
let m = Measured::new(1.5_f64, 0.25).unwrap();
assert_eq!(m.value(), 1.5);
assert_eq!(m.std_dev(), 0.25);
assert!(Measured::new(1.0_f64, -1.0).is_err());
```

### `Fraction`

An exact fraction of two integers, for example `3/2`. It is always reduced (`6/-4` is stored as `-3/2`), the denominator is above 0 and zero is `0/1`. Use `Fraction::new(num, den)`; read the parts with `numer()` and `denom()`. The numerator and the denominator are `i128` values, so a library can hand a fraction to another library without a copy of the type.

There are no `+` and `*` operators, because an overflow must stay visible. `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `checked_neg`, `recip` and `checked_powi` give an exact result, or `None`. `None` means that the reduced result does not fit in the integers, or that you divide by 0 (`new` also gives `None` for a denominator of 0). It never means a rounded or a wrapped value. Common factors are cancelled first, so a product such as `(MAX/3) * (3/MAX)` works. The order of two fractions is always correct.

`to_float::<f32>()` and `to_float::<f64>()` round one time, to the nearest float, and give `None` below the smallest normal number or above the largest finite number. `from_float_exact(x)` gives the exact value of a finite float when it fits, else `None`. A function such as `sqrt` or `ln` has no exact fraction result in general, so it has no function for `Fraction`: convert with `to_float`, call the function, and keep the float.

```rust
use ricemath_core::Fraction;
let x = Fraction::new(6, -4).unwrap();
assert_eq!((x.numer(), x.denom()), (-3, 2));
let y = x.checked_mul(Fraction::new(2, 3).unwrap()).unwrap();
assert_eq!(y, Fraction::from_int(-1));
assert!(Fraction::new(1, 0).is_none());
assert_eq!(x.to_float::<f64>(), Some(-1.5));
```

### `RunningSummary`

The summary of a bulk call, in module `ricemath_core::bulk`. `push(row, value)` adds one value; `push_f32(row, value)` widens an `f32` first (exact); `push_failed()` counts a row with no value. A value that is not finite counts as failed and changes nothing else. Read `count()`, `failed()`, `mean()`, `variance()` (sample variance, divisor `n - 1`), `std_dev()`, `min()` and `max()`. `min()` and `max()` give `(row, value)`; the first row wins a tie. `merge(&other)` joins two parts and `reset()` empties the summary. The mean and the variance are `None` when there is no value, and the variance is `None` for one value.

Rows pushed in order give the same bits whatever the size of the chunks. After a `merge` the count, the failed count, the smallest and the largest value are equal to one pass, but the last bits of the mean and the variance can differ.

Sources: Welford (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022 (update of one value); Chan, Golub and LeVeque (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115 (merge of two parts). Locator: missing; read: none. The formulas are derived in the source comment of `RunningSummary`.

```rust
use ricemath_core::bulk::RunningSummary;
let mut s = RunningSummary::new();
s.push(0, 1.0);
s.push(1, 2.0);
s.push_failed();
s.push(2, 3.0);
assert_eq!((s.count(), s.failed()), (3, 1));
assert_eq!(s.mean(), Some(2.0));
assert_eq!(s.std_dev(), Some(1.0));
assert_eq!(s.max(), Some((2, 3.0)));
```

### `LimitCount`

The rows on each side of a limit: `below` (value below the limit) and `at_or_above`. `LimitCount::new(limit)`, `push(value)` and `merge(&other)`. A value that is not finite is not counted. `merge` returns `LimitMismatch` when the limits are different.

Sources: plain counting; no cited method.

```rust
use ricemath_core::bulk::LimitCount;
let mut c = LimitCount::new(1.0);
c.push(0.5);
c.push(1.0);
assert_eq!((c.below, c.at_or_above), (1, 1));
```

### `Histogram`

Equal bins from `low` (included) to `high` (excluded), with the counts in a slice of the caller, plus `below()` and `above()`. `Histogram::new(low, high, &mut counts)`, `push(value)`, `merge(&other)` (it refuses other edges or another bin count), `counts()` and `bins()`. `quantile_bounds(q)` gives the two edges of the bin that holds the quantile (the value of rank `max(1, ceil(q * total))`), not one number that looks exact. It gives `None` when `q` is outside 0 to 1, when there is no row, or when the quantile is below or above the bins.

Sources: plain counting; no cited method.

```rust
use ricemath_core::bulk::Histogram;
let mut bins = [0_u64; 4];
let mut h = Histogram::new(0.0, 4.0, &mut bins).unwrap();
for x in [0.5, 1.5, 2.5] {
    h.push(x);
}
assert_eq!(h.quantile_bounds(0.5), Some((1.0, 2.0)));
```

### `BulkStatistics`

The options of one bulk call. Every part is optional and `BulkStatistics::default()` has none: `summary` (one `RunningSummary`), `limits` (a slice of `LimitCount`), `histogram` and `groups` (`Groups`: a group number for each row, and one `RunningSummary` for each group). `check()` finds a group number outside the slice before the calculation starts. `record(row, Option<f64>)` fills every part that is present; `None` and a value that is not finite are failed rows. With no part, `record` stores nothing and never fails. It returns `RowOutOfRange` or `GroupOutOfRange` for a bad group lookup, and then records nothing. `BulkError` is the error type of this module.

Sources: no cited method; the parts are described above.

```rust
use ricemath_core::bulk::{BulkStatistics, RunningSummary};
let mut s = RunningSummary::new();
let mut stats = BulkStatistics { summary: Some(&mut s), ..Default::default() };
stats.record(0, Some(2.0)).unwrap();
stats.record(1, None).unwrap();
assert_eq!((s.count(), s.failed()), (1, 1));
```

## Accuracy

- Each `f32` and `f64` result has the bits of its direct `libm` call or a stated expression.
- The base value of a dual number has the same bits as the plain float result.
- The slopes of a dual number are checked against independent fixtures.
- The result is the same on every platform with the same `libm` version and features.
- Functions that consume these traits state their class. Class 1 works in `f64` and rounds once.
  Class 2 works in the type of the caller.

See the
[compatibility notes](https://github.com/ricemath/ricemath-num-core/blob/main/docs/compatibility.md)
for more detail. The sources of the code and of the test data are in
[PROVENANCE.md](https://github.com/ricemath/ricemath-num-core/blob/main/PROVENANCE.md).

<!-- bibliography:start -->
Sources: 54 public functions, 28 with a complete source or derivation, 26 in the gap list, 0 cited works. See [the bibliography](https://github.com/ricemath/ricemath-num-core/blob/main/docs/pages/bibliography.md).
<!-- bibliography:end -->

## Release notes

- 0.1.3: new module `bulk` with small statistics types that a bulk call fills (`RunningSummary`, `LimitCount`, `Histogram`, `BulkStatistics`). New type `Fraction`, one exact fraction that the libraries share. No change to the functions or their results.
- 0.1.2 (2026-12-14): New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- 0.1.1 (2026-12-08): package and release fixes. No result bits changed.
- 0.1.0 (2026-12-07): first release.

The full list is in the
[CHANGELOG](https://github.com/ricemath/ricemath-num-core/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the
[issues page](https://github.com/ricemath/ricemath-num-core/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-num-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-num-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
