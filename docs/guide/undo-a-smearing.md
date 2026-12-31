# Undo a smearing

Call `deconvolve` with the smeared data `y` and the filter `h` that smeared it. It finds `x` such that `y[k] = sum over i of h[(k - i) mod n] * x[i]`. The smearing is circular.

The call also returns a number: the largest over the smallest spectral size of `h`. A large number means the answer is sensitive to noise in `y`.

```rust
use ricemath_xprec_fft::{deconvolve, deconvolve_scratch_len, ComplexDouble, DoubleDouble};

fn main() {
    let zero = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
    let h = [3.0, 1.0, 0.0, 1.0].map(DoubleDouble::from);
    let y = [4.0, 4.0, 1.0, 1.0].map(DoubleDouble::from);
    let mut out = [DoubleDouble::ZERO; 4];
    let mut scratch = vec![zero; deconvolve_scratch_len(4).unwrap()];
    let factor = deconvolve(&y, &h, &mut out, &mut scratch).unwrap();
    for (k, v) in out.iter().enumerate() {
        println!("x[{k}] = {:.1}", v.hi());
    }
    println!("factor at least 1: {}", factor >= 1.0);
}
```

<!-- output:rust -->
```text
x[0] = 1.0
x[1] = 1.0
x[2] = 0.0
x[3] = 0.0
factor at least 1: true
```

The same call in Python:

```python
import pyrmathxprecfft as fft

x, factor = fft.deconvolve([4.0, 4.0, 1.0, 1.0], [3.0, 1.0, 0.0, 1.0])
for k, v in enumerate(x):
    print(f"x[{k}] = {v[0]:.1f}")
print("factor at least 1:", factor >= 1.0)
```

<!-- output:python -->
```text
x[0] = 1.0
x[1] = 1.0
x[2] = 0.0
x[3] = 0.0
factor at least 1: True
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `y` | unit of `y` | finite, not empty | `Error::InvalidInput` named `y` |
| `h` | unit of `h` | finite, same length as `y`, no exact zero in its spectrum | `Error::InvalidInput` or `Error::Length` named `h` |
| `out` | unit of `y` over unit of `h` | same length as `y` | `Error::Length` named `out` |
| `scratch` | none | at least `deconvolve_scratch_len(n)` items | `Error::Length` named `scratch` |

## Errors

- `Error::InvalidInput` named `h`: the spectrum of `h` has an exact zero. No exact answer exists. Change the filter.
- `Error::Length`: the three lists must have the same length.
- `Error::Overflow`: a huge length or a result that is not finite.

On an error `out` is unchanged.

## Pitfalls

- The error of `out` is below `2^-100` times the returned number times the size of the data.
- The uncertainty of the data grows by about the same number. More digits do not help against it.
- `h` is exact. It carries no uncertainty.
- The smearing must be circular. For a linear one, pad the data first.

## Related

- [Convolve two lists](convolve-two-lists.md)
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `deconvolve_u`.
- `deconvolve_scratch_len`
