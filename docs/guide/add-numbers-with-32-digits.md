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
1e-20
0e0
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
[1.0, 1e-20]
1e-20
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `from(x)` | any | an `f64` | none: the low part is 0 |
| `new(hi, lo)` | any | `hi` and `lo` are `f64` values | read the doc comment of `new` |
| `sqrt` | any | not negative | `Error::InvalidInput` |

## Errors

- `sqrt` of a negative number gives `Error::InvalidInput`. Check the sign first.
- A result that does not fit is not finite. Test it with `is_finite`.

## Pitfalls

- A literal in Rust code is an `f64`. It has 17 digits at most. Use `DoubleDouble::new(hi, lo)` for more.
- `hi()` is an `f64`. It drops the low part. Use `lo()` to read it.
- There is no `f32` form.
- In Python a value is `[hi, lo]`.

## Related

- [Find the frequencies in real data](find-the-frequencies-in-real-data.md)
- [Convolve two lists](convolve-two-lists.md)
