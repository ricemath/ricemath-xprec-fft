# Get the spectrum at chosen frequencies

Call `czt` with a start frequency, a step and a count. It gives `out[k] = sum_j x[j] e^(-2 pi i j (start + k step))`. Use it to zoom in on a narrow band. This is the chirp z-transform.

`start` and `step` are in cycles per sample. With `start` 0 and `step` `1 / n` the result is the forward Fourier transform.

```rust
use ricemath_xprec_fft::{czt, czt_scratch_len, ComplexDouble, DoubleDouble};

fn main() {
    let zero = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
    let one = ComplexDouble { re: DoubleDouble::ONE, im: DoubleDouble::ZERO };
    let x = [one; 4];
    let mut out = [zero; 4];
    let mut scratch = vec![zero; czt_scratch_len(4, 4).unwrap()];
    czt(&x, 0.0, 0.25, &mut out, &mut scratch).unwrap();
    for (k, v) in out.iter().enumerate() {
        println!("out[{k}]: re = {} im = {}", v.re.hi().round() + 0.0, v.im.hi().round() + 0.0);
    }
}
```

<!-- output:rust -->
```text
out[0]: re = 4 im = 0
out[1]: re = 0 im = 0
out[2]: re = 0 im = 0
out[3]: re = 0 im = 0
```

The output is rounded to whole numbers, so that rounding noise of the size `1e-32` does not show. The same call in Python:

```python
import pyrmathxprecfft as fft

for k, v in enumerate(fft.czt([1 + 0j] * 4, 0.0, 0.25, 4)):
    print(f"out[{k}]: re = {round(v[0]) + 0.0} im = {round(v[2]) + 0.0}")
```

<!-- output:python -->
```text
out[0]: re = 4.0 im = 0.0
out[1]: re = 0.0 im = 0.0
out[2]: re = 0.0 im = 0.0
out[3]: re = 0.0 im = 0.0
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `x` | sample unit | finite, not empty | `Error::InvalidInput` named `x` |
| `start` | cycles per sample | finite | `Error::InvalidInput` named `start` |
| `step` | cycles per sample | finite | `Error::InvalidInput` named `step` |
| `out` | sample unit | not empty; its length is the count | `Error::InvalidInput` named `out` |
| `scratch` | none | at least `czt_scratch_len(x.len(), out.len())` items | `Error::Length` named `scratch` |

## Errors

- `Error::InvalidInput`: see the table.
- `Error::Length`: `scratch` is short.
- `Error::Overflow`: a huge length.

On an error `out` is unchanged.

## Pitfalls

- Frequencies are in cycles per sample, not in radians and not in hertz. Divide a frequency in hertz by the sample rate.
- The error is about `2^-95` of the sum of the sizes of `x`.
- There is no `f32` form.

## Related

- [Find the frequencies in real data](find-the-frequencies-in-real-data.md)
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `czt_u`.
- `czt_scratch_len`
