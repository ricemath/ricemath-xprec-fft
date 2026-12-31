# Find the frequencies in real data

Call `rfft` with your samples. It gives the first half of the spectrum: the outputs `0` to `n / 2`, which is `n / 2 + 1` values. The second half repeats the first, so the call leaves it out.

Four samples of a wave that goes up and down once in four steps:

```rust
use ricemath_xprec_fft::{fft_scratch_len, rfft, ComplexDouble, DoubleDouble};

fn main() {
    let zero = ComplexDouble { re: DoubleDouble::ZERO, im: DoubleDouble::ZERO };
    let x = [1.0, 0.0, -1.0, 0.0].map(DoubleDouble::from);
    let mut out = [zero; 3];
    let mut scratch = vec![zero; fft_scratch_len(x.len()).unwrap()];
    rfft(&x, &mut out, &mut scratch).unwrap();
    for (k, v) in out.iter().enumerate() {
        println!("bin {k}: re = {} im = {}", v.re.hi(), v.im.hi());
    }
}
```

<!-- output:rust -->
```text
bin 0: re = 0 im = 0
bin 1: re = 2 im = 0
bin 2: re = 0 im = 0
```

The same call in Python:

```python
import pyrmathxprecfft as fft

for k, v in enumerate(fft.rfft([1.0, 0.0, -1.0, 0.0])):
    print(f"bin {k}: re = {v[0]} im = {v[2]}")
```

<!-- output:python -->
```text
bin 0: re = 0.0 im = 0.0
bin 1: re = 2.0 im = 0.0
bin 2: re = 0.0 im = 0.0
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `x` | sample unit | finite numbers, any length | `Error::InvalidInput` named `x` |
| `out` | sample unit | `x.len() / 2 + 1` items | `Error::Length` named `out` |
| `scratch` | none | at least `fft_scratch_len(x.len())` items | `Error::Length` named `scratch` |

The output has the unit of the samples. Bin `k` is the frequency `k / n` cycles per sample.

## Errors

- `Error::InvalidInput` named `x`: a sample is not finite. Clean the data.
- `Error::Length`: a buffer has the wrong length. Use the sizes in the table.
- `Error::Overflow`: the length or a result does not fit. Use fewer samples or smaller values.

On an error `out` is unchanged. Python raises `XprecFftError` with the same kind and name.

## Pitfalls

- There is no `f32` form: the call computes in `DoubleDouble`.
- The forward transform does not divide by `n`. The inverse `irfft` does.
- Pass the sample count to `irfft` when you go back: an odd and an even count give the same number of bins.
- A length with only the factors 2, 3 and 5 is fastest. Other lengths work but cost more.

## Related

- [`fft`](https://docs.rs/ricemath-xprec-fft): the same job for complex samples.
- `irfft`: the way back.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): `rfft_u`.
- [Spectrum at chosen frequencies](spectrum-at-chosen-frequencies.md)
