# Methods of `turn`

Each section tells what the code of `src/turn.rs` does. The register is `docs/bibliography/functions.toml`.

## DoubleDouble sqrt

**What it calculates.** The square root of a `DoubleDouble` that is not negative.

**Equation.** `y_(t+1) = y_t + (x - y_t^2) / (2 y_t)`, started from `y_0 = sqrt(hi)` in `f64`.

**Steps in the code.**

1. Return `Error::InvalidInput` named `self` when the number is not finite, and again when `hi < 0`.
2. Return 0 when `hi = 0`.
3. `y = f64 square root of hi`, as a `DoubleDouble`.
4. Run two steps `y = y + (x - y y) / (y + y)` in double-double. Return `y`.

**Range and errors.** `x >= 0` and finite. The spec states a relative error of at most `2^-102`; the tests check it.

**Derivation.** The root `r = sqrt(x)` is the zero of `f(y) = y^2 - x`. A step of Newton's method is `y - f(y) / f'(y) = y - (y^2 - x) / (2 y) = y + (x - y^2) / (2 y)`, which is the step of the code. Write `y = r (1 + e)`. Then the next value is `(y + x / y) / 2 = r (1 + e^2 / (2 (1 + e)))`, so the relative error is about `e^2 / 2`. The start value has a relative error of about `2^-53`. So the first step gives about `2^-107` and the second about `2^-215`; the method error is far below the rounding error. The rounding error comes from the double-double operations `+`, `-`, `*` and `/`; its bound of `2^-102` is not derived here.

## unit

**What it calculates.** The cosine and the sine of the angle `2 pi k / n`, as a `ComplexDouble`.

**Equation.** `e^(2 pi i k / n) = cos(2 pi k / n) + i sin(2 pi k / n)`.

**Steps in the code.**

1. Return `Error::InvalidInput` named `n` when `n = 0`.
2. `t = 8 (k mod n)` in 128-bit integers. `octant = t / n` (whole division), `r = t mod n`. The angle is `(octant + r / n)` times `pi / 4`.
3. When `octant` is odd: `octant = octant + 1`, `r = n - r`, and the sine will be negated.
4. `x = (r / n) (pi / 4)` in double-double, with `pi / 4` as the stored pair `(FRAC_PI_4, 3.061616997868383e-17)`. Then `0 <= x <= pi / 4`.
5. Sum the Taylor series of the cosine and the sine of `x` with 16 terms, each term from the one before: `cos_term = -cos_term x^2 / ((2 i - 1) (2 i))`, `sin_term = -sin_term x^2 / ((2 i) (2 i + 1))`.
6. Negate the sine when step 3 asked for it. Rotate by whole quarter turns, `(octant / 2) mod 4`: 0 gives `(c, s)`, 1 gives `(-s, c)`, 2 gives `(-c, -s)`, 3 gives `(s, -c)`.

**Range and errors.** All `u64` values; `k` is taken modulo `n`. The spec states an absolute error of at most `2^-102` for each part; the tests check it.

**Source.** The series is the Taylor series of cosine and sine. The low part of `pi / 4` is a stored number; no work that was read gives it. The function stays in the gap list.
