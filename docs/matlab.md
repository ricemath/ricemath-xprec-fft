# MATLAB and Octave functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#vb)

The package `ricemath.xprecfft` does Fourier transforms, convolutions, deconvolutions and chirp z-transforms with about 32 decimal digits in Octave and MATLAB. It does no math in MATLAB code. Each call goes through one MEX gateway to the C library. See [the function pages](pages/functions.md) for plain-word guides and drawings of each function.

## Install

The package is not published. Use it from a clone of the repository.

### Build with Octave

Make the C library, then make the MEX file. Run these commands in the root folder of the clone:

```text
cargo build --release -p ricemath-xprec-fft-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_xprec_fft_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_xprecfft_mex.mex
```

Then use the functions from the folder in Octave:

```text
addpath('matlab/src', 'matlab/generated', 'target/matlab')
```

Or build and install an Octave package. `build_pkg` writes `ricemath-xprecfft-<version>.tar.gz`. It writes only into the folder that you give:

```text
addpath('matlab/pkg')
tarball = build_pkg('target/pkg', 'target/matlab/ricemath_xprecfft_mex.mex');
pkg install -local target/pkg/ricemath-xprecfft-0.1.0.tar.gz
pkg load ricemath-xprecfft
```

### Build with MATLAB

Make the C library as above. Then run this `mex` line in MATLAB:

```text
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_xprec_fft_capi.a -output ricemath_xprecfft_mex
```

The test gate does not run this line, because it has no MATLAB licence. The owner runs `checkcode` by hand.

## Quick start

The script below is `matlab/examples/example.m`. A test keeps the script and its output equal to this document. The last call is an error in the two-output form: the call does not stop, and `err` holds the error.

```matlab
% EXAMPLE  Typical calls of ricemath.xprecfft and one error in the two-output form.
%
%   run('matlab/examples/example.m')
%
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.xprecfft.from(0.1);
y = ricemath.xprecfft.add(x, x);
fprintf('add: hi=%.12g lo=%.12g\n', y.hi, y.lo);
r = ricemath.xprecfft.sqrt(ricemath.xprecfft.from(2));
fprintf('sqrt: hi=%.12g\n', r.hi);
n = ricemath.xprecfft.fft_scratch_len(8);
fprintf('fft_scratch_len(8): %.12g\n', n);
f = ricemath.xprecfft.fft([1 2 3 4], -1);
fprintf('fft re: %.12g %.12g %.12g %.12g\n', f.re.hi);
c = ricemath.xprecfft.convolve([1 2 3], [1 1]);
fprintf('convolve: %.12g %.12g %.12g %.12g\n', round(c.hi * 1e9) / 1e9 + 0);
[~, err] = ricemath.xprecfft.sqrt(struct('hi', -1, 'lo', 0));
fprintf('error: %s (%s)\n', err.kind_name, err.reason);
```

<!-- expected output of matlab/examples/example.m -->

```text
add: hi=0.2 lo=0
sqrt: hi=1.41421356237
fft_scratch_len(8): 48
fft re: 10 -2 -2 -2
convolve: 1 3 5 3
error: invalid_input (must not be negative)
```

## Functions

All numbers are `double`. A double-double number is a struct with the fields `hi` and `lo`. A complex signal is a struct with the fields `re` and `im`, or a complex vector. Each function has two output forms. With the plain form, an error raises an exception. With one more output (`err`), the call does not raise: the other outputs are `[]` and `err` is a struct with `status`, `kind_name`, `message` and, when set, `name` and `reason`.

| MATLAB call | C export | What it does |
| --- | --- | --- |
| `ricemath.xprecfft.add` | `rm_xprecfft_add` | Adds two numbers. |
| `ricemath.xprecfft.amplitude_phase_uncertainty` | `rm_xprecfft_amplitude_phase_uncertainty` | Gives the uncertainty of the amplitude and of the phase of a complex number. |
| `ricemath.xprecfft.convolve` | `rm_xprecfft_convolve` | Convolves two real signals. |
| `ricemath.xprecfft.convolve_scratch_len` | `rm_xprecfft_convolve_scratch_len` | Tells you how much work space a convolution needs. |
| `ricemath.xprecfft.convolve_u` | `rm_xprecfft_convolve_u` | Convolves two real signals and also gives the variance of each output. |
| `ricemath.xprecfft.czt` | `rm_xprecfft_czt` | Does a chirp z-transform: it samples the spectrum at count points. |
| `ricemath.xprecfft.czt_scratch_len` | `rm_xprecfft_czt_scratch_len` | Tells you how much work space a chirp z-transform needs. |
| `ricemath.xprecfft.czt_u` | `rm_xprecfft_czt_u` | Does a chirp z-transform and also gives the variance of each output. |
| `ricemath.xprecfft.deconvolve` | `rm_xprecfft_deconvolve` | Divides one real signal by another in the frequency domain. |
| `ricemath.xprecfft.deconvolve_scratch_len` | `rm_xprecfft_deconvolve_scratch_len` | Tells you how much work space a deconvolution needs. |
| `ricemath.xprecfft.deconvolve_u` | `rm_xprecfft_deconvolve_u` | Divides one real signal by another and also gives the variance of each output. |
| `ricemath.xprecfft.div` | `rm_xprecfft_div` | Divides the first number by the second. |
| `ricemath.xprecfft.fft` | `rm_xprecfft_fft` | Does a Fourier transform of a complex signal. |
| `ricemath.xprecfft.fft_scratch_len` | `rm_xprecfft_fft_scratch_len` | Tells you how much work space an FFT of size n needs. |
| `ricemath.xprecfft.fft_u` | `rm_xprecfft_fft_u` | Does a Fourier transform and also gives the variance of each output. |
| `ricemath.xprecfft.from` | `rm_xprecfft_from` | Turns an ordinary number into a number with about 32 digits. |
| `ricemath.xprecfft.functions` | `(gateway command)` | Lists the names of the C functions that the gateway binds. |
| `ricemath.xprecfft.hi` | `rm_xprecfft_hi` | Gives the high part of a number. |
| `ricemath.xprecfft.irfft` | `rm_xprecfft_irfft` | Does the inverse of rfft. It gives a real signal. |
| `ricemath.xprecfft.is_finite` | `rm_xprecfft_is_finite` | Tells you if a number is finite (1) or not (0). |
| `ricemath.xprecfft.lo` | `rm_xprecfft_lo` | Gives the low part of a number. |
| `ricemath.xprecfft.mul` | `rm_xprecfft_mul` | Multiplies two numbers. |
| `ricemath.xprecfft.neg` | `rm_xprecfft_neg` | Changes the sign of a number. |
| `ricemath.xprecfft.new` | `rm_xprecfft_new` | Joins a high part and a low part into one number with about 32 digits. |
| `ricemath.xprecfft.rfft` | `rm_xprecfft_rfft` | Does a Fourier transform of a real signal. It gives the first half of the spectrum. |
| `ricemath.xprecfft.rfft_u` | `rm_xprecfft_rfft_u` | Does a real Fourier transform and also gives the variance of each output. |
| `ricemath.xprecfft.sqrt` | `rm_xprecfft_sqrt` | Gives the square root of a number. |
| `ricemath.xprecfft.sub` | `rm_xprecfft_sub` | Subtracts the second number from the first. |
| `ricemath.xprecfft.unit` | `rm_xprecfft_unit` | Gives a point on the unit circle: exp(2*pi*i*k/n). |
| `ricemath.xprecfft.version` | `rm_xprecfft_version` | Gives the version of the library as text. |

### `add`

**In plain words:** Adds two numbers.

**Call:** `out = ricemath.xprecfft.add(a, b)`; with the error output: `[out, err] = ricemath.xprecfft.add(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | struct with fields hi, lo | unitless | the first operand | - |
| `b` | struct with fields hi, lo | unitless | the second operand | - |

**Result:** Struct with fields hi, lo; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
a = ricemath.xprecfft.from(0.5);
b = ricemath.xprecfft.from(0.25);
out = ricemath.xprecfft.add(a, b);
fprintf('%.12g\n', out.hi);
```

```text
0.75
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `amplitude_phase_uncertainty`

**In plain words:** Gives the uncertainty of the amplitude and of the phase of a complex number.

**Call:** `out = ricemath.xprecfft.amplitude_phase_uncertainty(value, variance)`; with the error output: `[out, err] = ricemath.xprecfft.amplitude_phase_uncertainty(value, variance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | struct with fields re, im | unitless | the number to work on | - |
| `variance` | struct with fields re, im, cov | unitless | the variance of the value | - |

**Result:** Struct with fields amplitude, phase; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
value = struct('re', ricemath.xprecfft.from(3), 'im', ricemath.xprecfft.from(4));
variance = struct('re', 0.01, 'im', 0.01, 'cov', 0);
out = ricemath.xprecfft.amplitude_phase_uncertainty(value, variance);
fprintf('%.12g %.12g\n', out.amplitude, out.phase);
```

```text
0.1 0.02
```

**Method:** The C library propagates the variance to the amplitude and the phase.

### `convolve`

**In plain words:** Convolves two real signals.

**Call:** `out = ricemath.xprecfft.convolve(a, b)`; with the error output: `[out, err] = ricemath.xprecfft.convolve(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | real vector, or struct with fields hi, lo (vectors) | unitless | the first operand | - |
| `b` | real vector, or struct with fields hi, lo (vectors) | unitless | the second operand | - |

**Result:** Struct with column vectors hi, lo.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
out = ricemath.xprecfft.convolve([1 2 3], [1 1]);
fprintf('%s\n', mat2str(round(out.hi' * 1e9) / 1e9 + 0));
```

```text
[1 3 5 3]
```

**Method:** The C library does the transform in double-double arithmetic.

### `convolve_scratch_len`

**In plain words:** Tells you how much work space a convolution needs.

**Call:** `out = ricemath.xprecfft.convolve_scratch_len(n, m)`; with the error output: `[out, err] = ricemath.xprecfft.convolve_scratch_len(n, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | non-negative integer array | count | a size | 0 or more, at most 2^53 |
| `m` | non-negative integer array | count | a size | 0 or more, at most 2^53 |

**Result:** Real array with the shape of the inputs.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.convolve_scratch_len(4, 3);
fprintf('%.12g\n', out);
```

```text
68
```

**Method:** The C library computes the size from the rule of the transform.

### `convolve_u`

**In plain words:** Convolves two real signals and also gives the variance of each output.

**Call:** `[out, variance] = ricemath.xprecfft.convolve_u(a, b, std_dev_a, std_dev_b)`; with the error output: `[out, variance, err] = ricemath.xprecfft.convolve_u(a, b, std_dev_a, std_dev_b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | real vector, or struct with fields hi, lo (vectors) | unitless | the first operand | - |
| `b` | real vector, or struct with fields hi, lo (vectors) | unitless | the second operand | - |
| `std_dev_a` | real vector | unitless | the standard deviation of each element of a | - |
| `std_dev_b` | real vector | unitless | the standard deviation of each element of b | - |

**Result:** Struct with column vectors hi, lo. The next outputs are the variance.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
[out, variance] = ricemath.xprecfft.convolve_u([1 2 3], [1 1], [0.1 0.1 0.1], [0.1 0.1]);
fprintf('%s\n', mat2str(round(out.hi' * 1e9) / 1e9 + 0));
if isstruct(variance), fprintf('%s\n', strjoin(fieldnames(variance)', ' ')); else, fprintf('%s\n', mat2str(variance', 4)); end
```

```text
[1 3 5 3]
[0.0201 0.0702 0.1502 0.1001]
```

**Method:** The C library does the transform in double-double arithmetic and propagates the variance of each input.

### `czt`

**In plain words:** Does a chirp z-transform: it samples the spectrum at count points.

**Call:** `out = ricemath.xprecfft.czt(x, start, step, count)`; with the error output: `[out, err] = ricemath.xprecfft.czt(x, start, step, count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector, or struct with fields re, im, each a real vector or a hi/lo struct | unitless | the input signal | - |
| `start` | real scalar | cycles per sample | the first frequency | - |
| `step` | real scalar | cycles per sample | the frequency step | - |
| `count` | non-negative integer, the length of the result | count | a length | 0 or more |

**Result:** Struct with fields re, im, each a struct of column vectors hi, lo.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
out = ricemath.xprecfft.czt([1 2 3 4], 0, 0.25, 4);
fprintf('%.12g ', round(out.re.hi * 1e9) / 1e9 + 0); fprintf('\n');
```

```text
10 -2 -2 -2 
```

**Method:** The C library does the transform in double-double arithmetic.

### `czt_scratch_len`

**In plain words:** Tells you how much work space a chirp z-transform needs.

**Call:** `out = ricemath.xprecfft.czt_scratch_len(n, count)`; with the error output: `[out, err] = ricemath.xprecfft.czt_scratch_len(n, count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | non-negative integer array | count | a size | 0 or more, at most 2^53 |
| `count` | non-negative integer array | count | a length | 0 or more, at most 2^53 |

**Result:** Real array with the shape of the inputs.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.czt_scratch_len(4, 4);
fprintf('%.12g\n', out);
```

```text
120
```

**Method:** The C library computes the size from the rule of the transform.

### `czt_u`

**In plain words:** Does a chirp z-transform and also gives the variance of each output.

**Call:** `[out, variance] = ricemath.xprecfft.czt_u(x, start, step, std_dev, count)`; with the error output: `[out, variance, err] = ricemath.xprecfft.czt_u(x, start, step, std_dev, count)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector, or struct with fields re, im, each a real vector or a hi/lo struct | unitless | the input signal | - |
| `start` | real scalar | cycles per sample | the first frequency | - |
| `step` | real scalar | cycles per sample | the frequency step | - |
| `std_dev` | complex vector, or struct with fields re, im (real vectors) | unitless | the standard deviation of each input | - |
| `count` | non-negative integer, the length of the result | count | a length | 0 or more |

**Result:** Struct with fields re, im, each a struct of column vectors hi, lo. The next outputs are the variance.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
std = struct('re', [0.01 0.01 0.01 0.01], 'im', [0 0 0 0]);
[out, variance] = ricemath.xprecfft.czt_u([1 2 3 4], 0, 0.25, std, 4);
fprintf('%.12g ', round(out.re.hi * 1e9) / 1e9 + 0); fprintf('\n');
if isstruct(variance), fprintf('%s\n', strjoin(fieldnames(variance)', ' ')); else, fprintf('%s\n', mat2str(variance', 4)); end
```

```text
10 -2 -2 -2 
re im cov
```

**Method:** The C library does the transform in double-double arithmetic and propagates the variance of each input.

### `deconvolve`

**In plain words:** Divides one real signal by another in the frequency domain.

**Call:** `[out, factor] = ricemath.xprecfft.deconvolve(y, h)`; with the error output: `[out, factor, err] = ricemath.xprecfft.deconvolve(y, h)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | real vector, or struct with fields hi, lo (vectors) | unitless | the signal to divide | - |
| `h` | real vector, or struct with fields hi, lo (vectors) | unitless | the filter | - |

**Result:** Struct with column vectors hi, lo. The next outputs are the variance and the factor.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
out = ricemath.xprecfft.deconvolve([1 2 3 4], [2 1 0 0]);
fprintf('%s\n', mat2str(round(out.hi' * 1e9) / 1e9 + 0));
```

```text
[-0.266666667 1.133333333 0.933333333 1.533333333]
```

**Method:** The C library does the transform in double-double arithmetic.

### `deconvolve_scratch_len`

**In plain words:** Tells you how much work space a deconvolution needs.

**Call:** `out = ricemath.xprecfft.deconvolve_scratch_len(n)`; with the error output: `[out, err] = ricemath.xprecfft.deconvolve_scratch_len(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | non-negative integer array | count | a size | 0 or more, at most 2^53 |

**Result:** Real array with the shape of the inputs.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.deconvolve_scratch_len(4);
fprintf('%.12g\n', out);
```

```text
40
```

**Method:** The C library computes the size from the rule of the transform.

### `deconvolve_u`

**In plain words:** Divides one real signal by another and also gives the variance of each output.

**Call:** `[out, variance, factor] = ricemath.xprecfft.deconvolve_u(y, h, std_dev)`; with the error output: `[out, variance, factor, err] = ricemath.xprecfft.deconvolve_u(y, h, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | real vector, or struct with fields hi, lo (vectors) | unitless | the signal to divide | - |
| `h` | real vector, or struct with fields hi, lo (vectors) | unitless | the filter | - |
| `std_dev` | real vector | unitless | the standard deviation of each input | - |

**Result:** Struct with column vectors hi, lo. The next outputs are the variance and the factor.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
[out, variance] = ricemath.xprecfft.deconvolve_u([1 2 3 4], [2 1 0 0], [0.1 0.1 0.1 0.1]);
fprintf('%s\n', mat2str(round(out.hi' * 1e9) / 1e9 + 0));
if isstruct(variance), fprintf('%s\n', strjoin(fieldnames(variance)', ' ')); else, fprintf('%s\n', mat2str(variance', 4)); end
```

```text
[-0.266666667 1.133333333 0.933333333 1.533333333]
[0.003778 0.003778 0.003778 0.003778]
```

**Method:** The C library does the transform in double-double arithmetic and propagates the variance of each input.

### `div`

**In plain words:** Divides the first number by the second.

**Call:** `out = ricemath.xprecfft.div(a, b)`; with the error output: `[out, err] = ricemath.xprecfft.div(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | struct with fields hi, lo | unitless | the first operand | - |
| `b` | struct with fields hi, lo | unitless | the second operand | - |

**Result:** Struct with fields hi, lo; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
a = ricemath.xprecfft.from(0.5);
b = ricemath.xprecfft.from(0.25);
out = ricemath.xprecfft.div(a, b);
fprintf('%.12g\n', out.hi);
```

```text
2
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `fft`

**In plain words:** Does a Fourier transform of a complex signal.

**Call:** `out = ricemath.xprecfft.fft(x, direction)`; with the error output: `[out, err] = ricemath.xprecfft.fft(x, direction)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector, or struct with fields re, im, each a real vector or a hi/lo struct | unitless | the input signal | - |
| `direction` | integer, -1 or +1 | unitless | the sign of the transform | -1 or +1 |

**Result:** Struct with fields re, im, each a struct of column vectors hi, lo.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
out = ricemath.xprecfft.fft([1 2 3 4], -1);
fprintf('%.12g ', out.re.hi); fprintf('\n');
```

```text
10 -2 -2 -2 
```

**Method:** The C library does the transform in double-double arithmetic.

### `fft_scratch_len`

**In plain words:** Tells you how much work space an FFT of size n needs.

**Call:** `out = ricemath.xprecfft.fft_scratch_len(n)`; with the error output: `[out, err] = ricemath.xprecfft.fft_scratch_len(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | non-negative integer array | count | a size | 0 or more, at most 2^53 |

**Result:** Real array with the shape of the inputs.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.fft_scratch_len(8);
fprintf('%.12g\n', out);
```

```text
48
```

**Method:** The C library computes the size from the rule of the transform.

### `fft_u`

**In plain words:** Does a Fourier transform and also gives the variance of each output.

**Call:** `[out, variance] = ricemath.xprecfft.fft_u(x, direction, std_dev)`; with the error output: `[out, variance, err] = ricemath.xprecfft.fft_u(x, direction, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector, or struct with fields re, im, each a real vector or a hi/lo struct | unitless | the input signal | - |
| `direction` | integer, -1 or +1 | unitless | the sign of the transform | -1 or +1 |
| `std_dev` | complex vector, or struct with fields re, im (real vectors) | unitless | the standard deviation of each input | - |

**Result:** Struct with fields re, im, each a struct of column vectors hi, lo. The next outputs are the variance.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
std = struct('re', [0.01 0.01 0.01 0.01], 'im', [0 0 0 0]);
[out, variance] = ricemath.xprecfft.fft_u([1 2 3 4], -1, std);
fprintf('%.12g ', out.re.hi); fprintf('\n');
if isstruct(variance), fprintf('%s\n', strjoin(fieldnames(variance)', ' ')); else, fprintf('%s\n', mat2str(variance', 4)); end
```

```text
10 -2 -2 -2 
re im cov
```

**Method:** The C library does the transform in double-double arithmetic and propagates the variance of each input.

### `from`

**In plain words:** Turns an ordinary number into a number with about 32 digits.

**Call:** `out = ricemath.xprecfft.from(value)`; with the error output: `[out, err] = ricemath.xprecfft.from(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | real array | unitless | the number to work on | - |

**Result:** Struct with fields hi, lo; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.from(0.1);
fprintf('%.12g %.12g\n', out.hi, out.lo);
```

```text
0.1 0
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `functions`

**In plain words:** Lists the names of the C functions that the gateway binds.

**Call:** `out = ricemath.xprecfft.functions()`

**Inputs:**

This function has no inputs.

**Result:** The gateway answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| none | The function has no failure case. | - |

**Example:**

```matlab
names = ricemath.xprecfft.functions();
fprintf('%d functions, first: %s\n', numel(names), names{1});
```

```text
28 functions, first: new
```

**Method:** The gateway answers the command itself.

### `hi`

**In plain words:** Gives the high part of a number.

**Call:** `out = ricemath.xprecfft.hi(value)`; with the error output: `[out, err] = ricemath.xprecfft.hi(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | struct with fields hi, lo | unitless | the number to work on | - |

**Result:** Real array with the shape of the inputs.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.hi(ricemath.xprecfft.from(0.1));
fprintf('%.12g\n', out);
```

```text
0.1
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `irfft`

**In plain words:** Does the inverse of rfft. It gives a real signal.

**Call:** `out = ricemath.xprecfft.irfft(x, n)`; with the error output: `[out, err] = ricemath.xprecfft.irfft(x, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector, or struct with fields re, im, each a real vector or a hi/lo struct | unitless | the input signal | - |
| `n` | non-negative integer, the length of the result | count | a size | 0 or more |

**Result:** Struct with column vectors hi, lo.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
spectrum = ricemath.xprecfft.rfft([1 2 3 4]);
out = ricemath.xprecfft.irfft(spectrum, 4);
fprintf('%s\n', mat2str(round(out.hi' * 1e9) / 1e9 + 0));
```

```text
[1 2 3 4]
```

**Method:** The C library does the transform in double-double arithmetic.

### `is_finite`

**In plain words:** Tells you if a number is finite (1) or not (0).

**Call:** `out = ricemath.xprecfft.is_finite(value)`; with the error output: `[out, err] = ricemath.xprecfft.is_finite(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | struct with fields hi, lo | unitless | the number to work on | - |

**Result:** Real array with the shape of the inputs.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.is_finite(ricemath.xprecfft.from(1));
fprintf('%d\n', out);
```

```text
1
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `lo`

**In plain words:** Gives the low part of a number.

**Call:** `out = ricemath.xprecfft.lo(value)`; with the error output: `[out, err] = ricemath.xprecfft.lo(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | struct with fields hi, lo | unitless | the number to work on | - |

**Result:** Real array with the shape of the inputs.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.lo(ricemath.xprecfft.new(1, 1e-20));
fprintf('%.12g\n', out);
```

```text
1e-20
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `mul`

**In plain words:** Multiplies two numbers.

**Call:** `out = ricemath.xprecfft.mul(a, b)`; with the error output: `[out, err] = ricemath.xprecfft.mul(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | struct with fields hi, lo | unitless | the first operand | - |
| `b` | struct with fields hi, lo | unitless | the second operand | - |

**Result:** Struct with fields hi, lo; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
a = ricemath.xprecfft.from(0.5);
b = ricemath.xprecfft.from(0.25);
out = ricemath.xprecfft.mul(a, b);
fprintf('%.12g\n', out.hi);
```

```text
0.125
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `neg`

**In plain words:** Changes the sign of a number.

**Call:** `out = ricemath.xprecfft.neg(value)`; with the error output: `[out, err] = ricemath.xprecfft.neg(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | struct with fields hi, lo | unitless | the number to work on | - |

**Result:** Struct with fields hi, lo; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.neg(ricemath.xprecfft.from(0.5));
fprintf('%.12g\n', out.hi);
```

```text
-0.5
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `new`

**In plain words:** Joins a high part and a low part into one number with about 32 digits.

**Call:** `out = ricemath.xprecfft.new(hi, lo)`; with the error output: `[out, err] = ricemath.xprecfft.new(hi, lo)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `hi` | real array | unitless | the high part | - |
| `lo` | real array | unitless | the low part | - |

**Result:** Struct with fields hi, lo; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.new(1, 1e-20);
fprintf('%.12g %.12g\n', out.hi, out.lo);
```

```text
1 1e-20
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `rfft`

**In plain words:** Does a Fourier transform of a real signal. It gives the first half of the spectrum.

**Call:** `out = ricemath.xprecfft.rfft(x)`; with the error output: `[out, err] = ricemath.xprecfft.rfft(x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector, or struct with fields hi, lo (vectors) | unitless | the input signal | - |

**Result:** Struct with fields re, im, each a struct of column vectors hi, lo.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
out = ricemath.xprecfft.rfft([1 2 3 4]);
fprintf('%.12g ', out.re.hi); fprintf('\n');
```

```text
10 -2 -2 
```

**Method:** The C library does the transform in double-double arithmetic.

### `rfft_u`

**In plain words:** Does a real Fourier transform and also gives the variance of each output.

**Call:** `[out, variance] = ricemath.xprecfft.rfft_u(x, std_dev)`; with the error output: `[out, variance, err] = ricemath.xprecfft.rfft_u(x, std_dev)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector, or struct with fields hi, lo (vectors) | unitless | the input signal | - |
| `std_dev` | complex vector, or struct with fields re, im (real vectors) | unitless | the standard deviation of each input | - |

**Result:** Struct with fields re, im, each a struct of column vectors hi, lo. The next outputs are the variance.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |
| `ricemath:xprecfft:length` | A vector has a length that the function cannot use. | Give vectors of the length that the function needs. |

**Example:**

```matlab
std = struct('re', [0.01 0.01 0.01 0.01], 'im', [0 0 0 0]);
[out, variance] = ricemath.xprecfft.rfft_u([1 2 3 4], std);
fprintf('%.12g ', out.re.hi); fprintf('\n');
if isstruct(variance), fprintf('%s\n', strjoin(fieldnames(variance)', ' ')); else, fprintf('%s\n', mat2str(variance', 4)); end
```

```text
10 -2 -2 
re im cov
```

**Method:** The C library does the transform in double-double arithmetic and propagates the variance of each input.

### `sqrt`

**In plain words:** Gives the square root of a number.

**Call:** `out = ricemath.xprecfft.sqrt(value)`; with the error output: `[out, err] = ricemath.xprecfft.sqrt(value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | struct with fields hi, lo | unitless | the number to work on | - |

**Result:** Struct with fields hi, lo; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.sqrt(ricemath.xprecfft.from(2));
fprintf('%.12g\n', out.hi);
```

```text
1.41421356237
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `sub`

**In plain words:** Subtracts the second number from the first.

**Call:** `out = ricemath.xprecfft.sub(a, b)`; with the error output: `[out, err] = ricemath.xprecfft.sub(a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | struct with fields hi, lo | unitless | the first operand | - |
| `b` | struct with fields hi, lo | unitless | the second operand | - |

**Result:** Struct with fields hi, lo; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
a = ricemath.xprecfft.from(0.5);
b = ricemath.xprecfft.from(0.25);
out = ricemath.xprecfft.sub(a, b);
fprintf('%.12g\n', out.hi);
```

```text
0.25
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `unit`

**In plain words:** Gives a point on the unit circle: exp(2*pi*i*k/n).

**Call:** `out = ricemath.xprecfft.unit(k, n)`; with the error output: `[out, err] = ricemath.xprecfft.unit(k, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | non-negative integer array | index | the index of the root | 0 or more, at most 2^53 |
| `n` | non-negative integer array | count | a size | 0 or more, at most 2^53 |

**Result:** Struct with fields re, im; each field has the input shape.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:xprecfft:invalid_input` | An input has a wrong type, a wrong shape or a value that is not allowed. | Read the table of inputs and give a value in the limits. |

**Example:**

```matlab
out = ricemath.xprecfft.unit(1, 4);
fprintf('%.12g %.12g\n', round(out.re.hi * 1e12) / 1e12 + 0, out.im.hi);
```

```text
0 1
```

**Method:** The C library does the work in double-double arithmetic. The wrapper only passes the arrays.

### `version`

**In plain words:** Gives the version of the library as text.

**Call:** `out = ricemath.xprecfft.version()`

**Inputs:**

This function has no inputs.

**Result:** The gateway answer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| none | The function has no failure case. | - |

**Example:**

```matlab
fprintf('%s\n', ricemath.xprecfft.version());
```

```text
0.1.0
```

**Method:** The gateway answers the command itself.

## Errors

The C library gives a status code. The gateway turns it into the identifier `ricemath:xprecfft:<kind>`. In the two-output form, `err.status` holds the code and `err.kind_name` holds the kind.

| Status | Kind | Meaning |
| --- | --- | --- |
| 1 | `invalid_input` | An argument is not allowed. |
| 2 | `length` | A length does not fit the function. |
| 3 | `overflow` | A size is too large. |
| 4 | `null_pointer` | The gateway passed no data (a bug; report it). |
| 5 | `internal` | An internal fault (a bug; report it). |

The detail fields `name` and `reason` give the argument and the cause. A call with an argument that is not numeric raises `ricemath:xprecfft:invalid_input` in both forms.

## Number types

Every input and output is a `double` array. The gateway converts integer and logical inputs to `double`. Integer inputs (sizes, indexes) must be at most 2^53; a bigger value is not exact. Scalars broadcast in the functions on single numbers.

## Accuracy

A double-double number holds about 32 decimal digits. The result has the same bits as the Rust library: a test replays every fixture row and compares the bits, the status codes and the detail fields. The `hi` part is the nearest `double` of the result; the `lo` part holds the next digits.

## Release notes

Version 0.1.0. It binds every function of the C library.

## Help

Type `help ricemath.xprecfft.<name>` in Octave or MATLAB for the help text of a function. Type `ricemath.xprecfft.functions()` for the list of the bound functions.

## Technical notes

- **Lint and tests.** `tools/gate.sh` runs `miss_hit` (style, lint and metrics) on `matlab/`, the C lint of the gateway, the check that `matlab/generated/` equals the output of `tools/matlab/gen_mex.py`, and the Octave tests of `matlab/tests/` (including the replay of the fixtures). A lint exception is written `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
- **Generated code.** Do not edit `matlab/generated/` by hand. Run `python3 tools/matlab/gen_mex.py` to write it again.
- **Bits.** The tests compare the bits of each result with the Rust results, not a tolerance.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
