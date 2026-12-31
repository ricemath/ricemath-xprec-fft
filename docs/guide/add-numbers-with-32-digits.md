# Add numbers with 32 digits

Use `DoubleDouble`. It holds a number as two `f64` values, a high part and a low part, and gives about 32 decimal digits. The operators `+`, `-`, `*` and `/` work on it.

An `f64` loses the number `1e-20` when you add it to 1. A `DoubleDouble` keeps it.

```rust
use ricemath_xprec_fft::DoubleDouble;

fn main() {
    let x = DoubleDouble::from(1.0) + DoubleDouble::from(1e-20);
    let tiny = x - DoubleDouble::ONE;
    println!("{:e}", tiny.hi());
    println!("{:e}", (1.0_f64 + 1e-20) - 1.0);
}
```

<!-- output:rust -->
```text
OUT
```

The same call in Python:

```python
import pyrmathxprecfft as fft

x = fft.add(1.0, 1e-20)
print(x)
print(fft.hi(fft.sub(x, 1.0)))
```

<!-- output:python -->
```text
OUT
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `DoubleDouble::from(f64)` | any | finite `f64` | the result is not finite; `is_finite` says so |
| `sqrt` | any | not negative | an error |

## Errors

- `sqrt` of a negative number gives an error. Check the sign first.
- A result that does not fit is not finite. Test it with `is_finite`.

## Pitfalls

- Write `DoubleDouble::from(1e-20)`, not a longer literal. A literal is an `f64` and has 17 digits at most. Use `DoubleDouble::new(hi, lo)` for more.
- `hi()` is an `f64`. It drops the low part. Use `lo()` to read it.
- There is no `f32` form.
- In Python a value is `[hi, lo]`.

## Related

- [Find the frequencies in real data](find-the-frequencies-in-real-data.md)
- [Convolve two lists](convolve-two-lists.md)
