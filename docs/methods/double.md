# Methods of `double`

Each section tells what the code of `src/double.rs` does. The register is `docs/bibliography/functions.toml`.

## DoubleDouble new

**What it calculates.** The number `hi + lo` for two `f64` values `a` and `b`, as a pair `(hi, lo)` where `hi` is the rounded sum and `lo` is the rounding error of that sum.

**Equation.** `hi = fl(a + b)` and `lo = (a + b) - hi`, where `fl` is the rounded `f64` sum. The pair holds `a + b` exactly when no step overflows.

**Steps in the code** (the private function `two_sum`):

1. `hi = a + b`.
2. `part = hi - a`.
3. `lo = (a - (hi - part)) + (b - part)`.
4. Return the pair `(hi, lo)`. There is no branch, no loop and no stop rule.

**Range and errors.** Any two `f64` values. The function returns no error. When `a + b` overflows, a part of the result is not finite; `is_finite` tells this.

**Source.** The step is the two-sum of Knuth (see the register: the work was not read). This section does not derive that the pair is exact. The function stays in the gap list.

## DoubleDouble hi and lo

**What they calculate.** `hi` returns the stored high part. `lo` returns the stored low part. The number is `hi + lo`.

**Steps in the code.** Each function returns one field. No branch, no loop.

**Range and errors.** All values. No error.

**Definition.** `hi` and `lo` are defined as the two parts of the stored pair.

## DoubleDouble is_finite

**What it calculates.** True when both parts are finite `f64` values.

**Steps in the code.** `self.hi.is_finite() && self.lo.is_finite()`. No loop.

**Range and errors.** All values. No error.

**Definition.** The number is finite when both parts are finite.
