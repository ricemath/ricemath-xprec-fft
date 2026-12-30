# Numbers with an uncertainty

A plain call takes numbers and gives numbers. It does not change.

```rust
use ricemath_xprec_fft::{fft_scratch_len, rfft, ComplexDouble, DoubleDouble};

let zero = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
let x = [DoubleDouble::ONE; 4];
let mut scratch = vec![zero; fft_scratch_len(4).unwrap()];
let mut out = [zero; 3];
rfft(&x, &mut out, &mut scratch).unwrap();
```

## Without uncertainty nothing changes

`rfft`, `fft`, `convolve`, `czt` and `deconvolve` take no uncertainty. Their inputs, their outputs and their errors are the same as before. A second call with the ending `_u` does the same job and also gives the uncertainty of each output.

## Which form this library has

Each `_u` call takes **one standard deviation for each input**, in a list beside the data. The list has one item for each sample, or one item for all samples. The calls are `fft_u`, `rfft_u`, `czt_u`, `convolve_u` and `deconvolve_u`. A `_u` call also takes a `variance` list to fill. It gives the variance, which is `std_dev` squared. For a complex output it gives the variance of the real part, of the imaginary part and their covariance.

### When to use it

Use a `_u` call when the input values are measurements and you want to know how sure the output is. Use the plain call when the inputs are exact or you do not need the answer.

### What `std_dev` means

`std_dev` is the standard deviation of one input: the typical size of its error, in the unit of the input. It is finite and not negative. A negative or not finite value gives an error.

`std_dev` 0 means an exact number. An input with `std_dev` 0 adds nothing to the variance of any output.

### One example from daily work

Four readings of a sensor are each 1.0. Each reading is known to 0.5. The sum of the readings is the first output of `rfft`.

Rust (`examples/uncertainty_guide.rs`):

```rust
let _ = rfft(&x, &mut out, &mut scratch);                           // plain
let _ = rfft_u(&x, &[[0.5, 0.0]], &mut out, &mut var, &mut scratch); // uncertain
```

Go (`go/guide_example_test.go`):

```go
_ = xprecfft.Rfft(x, out, scratch)                                           // plain
_ = xprecfft.RfftU(x, [][2]float64{{0.5, 0}}, out, variance, scratch)         // uncertain
```

The gate runs both examples. Each prints these lines:

<!-- output:rust -->
```text
plain: sum = 4
uncertain: sum = 4 std_dev = 1
exact: std_dev = 0
bad std_dev: std_dev: must be finite and not negative
```

<!-- output:go -->
```text
plain: sum = 4
uncertain: sum = 4 std_dev = 1
exact: std_dev = 0
bad std_dev: std_dev: must be finite and not negative
```

The sum is 4. Four independent errors of 0.5 give a variance of 4 × 0.25 = 1, so the standard deviation of the sum is 1.

Other language folders also have the call: C (`rm_xprecfft_rfft_u`), Fortran, COBOL, Java, Kotlin, PHP, MATLAB and Octave, and Excel. See the README of each folder for its example. This page does not run them.

## Warnings and unavailable results

The library gives no warning. A call gives a result or an error:

- `std_dev` with a negative or not finite value: `Error::InvalidInput` named `std_dev`.
- `std_dev` with a wrong length (not 1 and not the number of samples): `Error::Length` named `std_dev`.
- A result that does not fit: `Error::Overflow`.

After an error the output lists have no result to use.

## Inputs that depend on each other

The errors of the inputs are independent. The library has no input for a correlation. When your errors depend on each other, the variances are not right. `h` of `deconvolve_u` has no uncertainty.

## The method

The variances are exact for the transform, which is a linear map: they are not a first-order guess. The input errors are small or large; it does not matter. The method is first order only for a non-linear map, and this library has none.

## Which settings are exact and which are measured

- Exact: the direction, the lengths, `start` and `step` of `czt_u`, and the kernel `h` of `deconvolve_u`. They carry no uncertainty.
- Measured: the data and their `std_dev`. You give a measured `std_dev` as a number. The library does not check that it is true.
