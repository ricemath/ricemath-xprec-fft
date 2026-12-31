# C library

See [the C API page](../docs/c-api.md) for storage, status and build rules.

## Number types

The suffix `_f32` uses `float` for each real scalar input or result.
The calculation uses double precision. A scalar result rounds once to `float`.
A result above the finite range of `float` returns an error.
Sample and scratch buffers keep their existing double-double structures.
This avoids conversion buffers and allocation in the library.

The suffix `_ratio` takes `rm_ratio { int64_t num; int64_t den; }`
for each real scalar input. A zero denominator returns invalid input.
CZT is a rounded ratio form: each nonintegral ratio rounds once to `double`.
Its sample results keep the complex double-double layout.
There is no exact scalar ratio result in the present register.
An integral ratio that `double` cannot represent returns invalid input.

The suffix `_i64` takes `int64_t` for each real scalar input.
It has the same outputs as `_ratio`. C can convert an `int64_t` to `double`
without a message, including above 2^53. This form checks the conversion.
For example, 9007199254740993 returns invalid input instead of rounding.
An `int32_t` fits in `_i64` with no loss.

These calls use initialized, disjoint buffers. Each returns status 0.
For CZT, `x` contains one complex sample with real value 1 and imaginary value 0.
`out` has one complex item. `work` has 68 complex items.
For deconvolution, `y` is [3, 4], `h` is [1, 0], and `result` has two real items.
`factor` is a `float`. The low parts of all input samples are zero.

```c
#include "ricemath_xprec_fft.h"
#include <assert.h>
#include <stdio.h>

int main(void)
{
    const rm_xprecfft_complex x[] = {{{1.0, 0.0}, {0.0, 0.0}}};
    const rm_xprecfft_double y[] = {{3.0, 0.0}, {4.0, 0.0}};
    const rm_xprecfft_double h[] = {{1.0, 0.0}, {0.0, 0.0}};
    rm_xprecfft_complex out[1] = {0};
    rm_xprecfft_complex work[68] = {0};
    rm_xprecfft_double result[2] = {0};
    float factor = 0.0f;
    assert(rm_xprecfft_czt_f32(x, 1, 0.125f, 0.25f, out, 1, work, 68, NULL) == 0);
    printf("%g + %gi\n", out[0].re.hi, out[0].im.hi);
    assert(rm_xprecfft_czt_ratio(x, 1, (rm_ratio){1, 8}, (rm_ratio){1, 4}, out, 1, work, 68, NULL) == 0);
    printf("%g + %gi\n", out[0].re.hi, out[0].im.hi);
    assert(rm_xprecfft_czt_i64(x, 1, INT64_C(0), INT64_C(1), out, 1, work, 68, NULL) == 0);
    printf("%g + %gi\n", out[0].re.hi, out[0].im.hi);
    assert(rm_xprecfft_deconvolve_f32(y, 2, h, 2, result, 2, work, 68, &factor, NULL) == 0);
    printf("[%g, %g], factor = %g\n", result[0].hi, result[1].hi, (double)factor);
    return 0;
}
```

Output:

```text
1 + 0i
1 + 0i
1 + 0i
[3, 4], factor = 1
```

The shared register is `docs/number-forms.tsv`. A `-` means no such form.
`fft`, `rfft`, `irfft`, and `convolve` have no f32, integer or ratio form:
their input buffers use complex or real double-double structures.
`deconvolve` has no integer or ratio form for the same reason.
`unit` and the scratch length helpers take integer counts, so they need no new forms.
Double-double constructors, arithmetic, accessors and uncertainty calls retain
only their existing signatures. They are not scalar forms in this register.
