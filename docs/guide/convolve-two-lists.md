# Convolve two lists

Call `convolve` with the two lists. The result has `a.len() + b.len() - 1` items. Item `k` is the sum of `a[i] * b[k - i]`. This is the product of two polynomials, or the smearing of a signal by a filter.

```rust
use ricemath_xprec_fft::{convolve, convolve_scratch_len, ComplexDouble, DoubleDouble};

fn main() {
    let zero = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
    let a = [1.0, 2.0].map(DoubleDouble::from);
    let b = [3.0, 4.0, 5.0].map(DoubleDouble::from);
    let mut out = [DoubleDouble::ZERO; 4];
    let mut scratch = vec![zero; convolve_scratch_len(2, 3).unwrap()];
    convolve(&a, &b, &mut out, &mut scratch).unwrap();
    for (k, v) in out.iter().enumerate() {
        println!("out[{k}] = {}", v.hi());
    }
}
```

<!-- output:rust -->
```text
out[0] = 3
out[1] = 10
out[2] = 13
out[3] = 10
```

The same call in Python:

```python
import pyrmathxprecfft as fft

for k, v in enumerate(fft.convolve([1.0, 2.0], [3.0, 4.0, 5.0])):
    print(f"out[{k}] = {v[0]}")
```

<!-- output:python -->
```text
out[0] = 3.0
out[1] = 10.0
out[2] = 13.0
out[3] = 10.0
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `a` | unit of `a` | finite, not empty | `Error::InvalidInput` named `a` |
| `b` | unit of `b` | finite, not empty | `Error::InvalidInput` named `b` |
| `out` | unit of `a` times unit of `b` | `a.len() + b.len() - 1` items | `Error::Length` named `out` |
| `scratch` | none | at least `convolve_scratch_len(a.len(), b.len())` items | `Error::Length` named `scratch` |

## Errors

- `Error::InvalidInput`: a list is empty or has a value that is not finite.
- `Error::Length`: `out` or `scratch` has the wrong length.
- `Error::Overflow`: the lengths or an intermediate value do not fit.

On an error `out` is unchanged.

## Pitfalls

- The output unit is the product of the two input units.
- The output is longer than each input. Size `out` first.
- The result is linear. `deconvolve` undoes a circular convolution, not this one.
- There is no `f32` form.

## Related

- [Undo a smearing](undo-a-smearing.md)
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `convolve_u`.
- `convolve_scratch_len`
