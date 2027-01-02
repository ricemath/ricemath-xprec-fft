# Perl library

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

The Perl module `Math::RiceMath::XprecFft` does Fourier transforms, convolutions and deconvolutions with about 32 decimal digits, twice as many as a Perl number gives. It calls the C library with `FFI::Platypus`. It gives the same bits as the Rust library. See [the function pages](pages/functions.md) for plain-word guides.

## Install

```sh
cpanm Math::RiceMath::XprecFft
```

If the registry does not have this version, build it from the source. Use it from a clone.

1. Install Perl 5.20 or newer and the module `FFI::Platypus` 2.00 or newer.
2. Build the C library: `cargo build --release -p ricemath-xprec-fft-capi`. See [the C API](c-api.md).
3. Tell the module where the library is. Set the variable `RICEMATH_XPREC_FFT_LIB` to the path of `libricemath_xprec_fft_capi.so`. When the variable is not set, the module looks in `target/release/` of the clone.
4. Run your script with `perl -I perl/lib script.pl`.

## Quick start

Copy this script. It calls `fft` and then catches an error.

```perl
use strict;
use warnings;
use Math::RiceMath::XprecFft qw(fft);

my $spectrum = fft( [ 1, 2, 3, 4 ], -1 );
print $spectrum->[1]{re}{hi}, "\n";    # -2

my $ok = eval { fft( [ 1, 2, 3, 4 ], -1, 2 ); 1 };
print $@->kind_name, "\n" if !$ok;     # Length
```

## Functions

A double-double is a hash ref `{ hi => $x, lo => $y }`. A complex number is `{ re => $dd, im => $dd }`. Where a function takes such a value, a plain number is also valid. A standard uncertainty of a complex sample is `{ re => $x, im => $y }`. A variance of a complex value is `{ re, im, cov }`. A function returns its outputs in the order of the C function. In scalar context it returns the first output.

The arguments `out`, `variance` and `scratch` are lengths. When you give `undef` or leave them out, each gets its natural length. Only `irfft` needs `out`.

| Function | Result |
| --- | --- |
| `unit` | One unit root as a complex number |
| `fft_scratch_len` | Scratch length for `fft` |
| `fft` | Complex Fourier transform |
| `rfft` | Fourier transform of real samples |
| `irfft` | Inverse of `rfft` |
| `fft_u` | `fft` with variances |
| `rfft_u` | `rfft` with variances |
| `convolve_scratch_len` | Scratch length for `convolve` |
| `czt_scratch_len` | Scratch length for `czt` |
| `convolve` | Linear convolution of two real lists |
| `convolve_u` | `convolve` with variances |
| `czt` | Chirp z-transform |
| `czt_u` | `czt` with variances |
| `deconvolve_scratch_len` | Scratch length for `deconvolve` |
| `deconvolve` | Circular deconvolution |
| `deconvolve_u` | `deconvolve` with variances |

### `unit`

**In plain words:** Gives one point on the unit circle, the root of unity for the index `k` of `n`.

**Call:** `my $z = unit( $k, $n );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | integer | none | Index of the root | 0 or more |
| `n` | integer | none | Number of roots | 1 or more |

**Result:** A complex double-double `exp(-2 pi i k / n)`.

**Errors:** `InvalidInput` when `n` is 0. Give an `n` of 1 or more.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(unit);
my $z = unit( 1, 4 );
printf "%.1f %.1f\n", $z->{re}{hi} + 0, $z->{im}{hi};
```

Printed: `0.0 1.0`

**Method:** The C library computes the root with double-double arithmetic.

### `fft_scratch_len`

**In plain words:** Tells how much work space a transform of `n` samples needs.

**Call:** `my $length = fft_scratch_len($n);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | samples | Transform length | 1 or more |

**Result:** The scratch length in complex items.

**Errors:** `Overflow` when `n` is too large. Use a smaller `n`.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(fft_scratch_len);
print fft_scratch_len(4), "\n";
```

Printed: `24`

**Method:** The C library adds the size of its work buffers for the length.

### `fft`

**In plain words:** Turns complex samples into their frequencies, or back.

**Call:** `my $out = fft( $x, $direction, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | list ref of complex | sample | Input samples | Any length |
| `direction` | integer | none | -1 forward, +1 inverse | -1 or 1 |
| `out` | integer | items | Output length | `undef` gives the length of `x` |
| `scratch` | integer | items | Scratch length | `undef` gives `fft_scratch_len` |

**Result:** A list ref of complex double-doubles. The inverse scales by `1/n`.

**Errors:** `InvalidInput` when `direction` is not -1 or 1; `Length` when `out` is too short. Fix the argument that the error names.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(fft);
my $out = fft( [ 1, 2, 3, 4 ], -1 );
print join( ' ', map { $_->{re}{hi} . '/' . $_->{im}{hi} } @{$out} ), "\n";
```

Printed: `10/0 -2/2 -2/0 -2/-2`

**Method:** A mixed-radix transform with double-double arithmetic.

### `rfft`

**In plain words:** The frequencies of real samples. It gives only the first half, because the rest repeats.

**Call:** `my $out = rfft( $x, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | list ref of double-double | sample | Real samples | Any length |
| `out` | integer | items | Output length | `undef` gives `n/2+1` |
| `scratch` | integer | items | Scratch length | `undef` gives `fft_scratch_len` |

**Result:** A list ref of `n/2+1` complex double-doubles.

**Errors:** `Length` when `out` is too short.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(rfft);
my $out = rfft( [ 1, 2, 3, 4 ] );
print scalar @{$out}, ' ', $out->[0]{re}{hi}, "\n";
```

Printed: `3 10`

**Method:** The same transform as `fft` for real input.

### `irfft`

**In plain words:** Goes back from the half spectrum to real samples.

**Call:** `my $out = irfft( $x, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | list ref of complex | sample | Half spectrum | `n/2+1` items |
| `out` | integer | items | Real length `n` | Required |
| `scratch` | integer | items | Scratch length | `undef` gives `fft_scratch_len` |

**Result:** A list ref of double-doubles.

**Errors:** The module dies with the text `argument out is required` when you give no `out`. `Length` when the lengths do not fit.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(rfft irfft);
my $back = irfft( rfft( [ 1, 2, 3, 4 ] ), 4 );
print join( ' ', map { $_->{hi} } @{$back} ), "\n";
```

Printed: `1 2 3 4`

**Method:** The inverse of `rfft`, scaled by `1/n`.

### `fft_u`

**In plain words:** As `fft`, and it also tells how uncertain each output is.

**Call:** `my ( $out, $variance ) = fft_u( $x, $direction, $std_dev, $out, $variance, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | list ref of complex | sample | Input samples | Any length |
| `direction` | integer | none | -1 or +1 | -1 or 1 |
| `std_dev` | list ref of `{re, im}` | sample unit | Standard uncertainty of each sample | Same length as `x` |
| `out`, `variance`, `scratch` | integer | items | Lengths | `undef` gives the natural length |

**Result:** The output list and a list ref of `{ re, im, cov }` variances.

**Errors:** As `fft`. `Length` when `std_dev` has another length than `x`.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(fft_u);
my ( $out, $var ) = fft_u( [ 1, 2, 3, 4 ], -1, [ 0.1, 0.1, 0.1, 0.1 ] );
printf "%.2f\n", $var->[0]{re};
```

Printed: `0.04`

**Method:** The variances follow from the linear transform.

### `rfft_u`

**In plain words:** As `rfft`, with the uncertainty of each output.

**Call:** `my ( $out, $variance ) = rfft_u( $x, $std_dev, $out, $variance, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | list ref of double-double | sample | Real samples | Any length |
| `std_dev` | list ref of `{re, im}` or number | sample unit | Standard uncertainties | Same length as `x` |
| `out`, `variance`, `scratch` | integer | items | Lengths | `undef` gives the natural length |

**Result:** The half spectrum and its variances.

**Errors:** As `rfft`.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(rfft_u);
my ( $out, $var ) = rfft_u( [ 1, 2, 3, 4 ], [ 0.1, 0.1, 0.1, 0.1 ] );
printf "%d %.2f\n", scalar @{$out}, $var->[0]{re};
```

Printed: `3 0.04`

**Method:** As `fft_u` for real input.

### `convolve_scratch_len`

**In plain words:** Tells how much work space a convolution needs.

**Call:** `my $length = convolve_scratch_len( $n, $m );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | items | Length of the first list | 1 or more |
| `m` | integer | items | Length of the second list | 1 or more |

**Result:** The scratch length in complex items.

**Errors:** `InvalidInput` when a length is 0; `Overflow` when too large.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(convolve_scratch_len);
print convolve_scratch_len( 3, 2 ), "\n";
```

Printed: `36`

**Method:** The C library sizes the transform buffers for the result length.

### `czt_scratch_len`

**In plain words:** Tells how much work space a chirp z-transform needs.

**Call:** `my $length = czt_scratch_len( $n, $count );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | samples | Input length | 1 or more |
| `count` | integer | points | Output length | 1 or more |

**Result:** The scratch length in complex items.

**Errors:** `InvalidInput` when a length is 0; `Overflow` when too large.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(czt_scratch_len);
print czt_scratch_len( 4, 4 ), "\n";
```

Printed: `120`

**Method:** The C library sizes the buffers of the chirp convolution.

### `convolve`

**In plain words:** Mixes two lists of real numbers, as when you smear a signal with a filter.

**Call:** `my $out = convolve( $a, $b, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a`, `b` | list ref of double-double | sample | The two lists | Not empty |
| `out` | integer | items | Output length | `undef` gives `n+m-1` |
| `scratch` | integer | items | Scratch length | `undef` gives `convolve_scratch_len` |

**Result:** A list ref of `n+m-1` double-doubles.

**Errors:** `InvalidInput` for an empty list; `Length` when `out` is too short.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(convolve);
my $out = convolve( [ 1, 2, 3 ], [ 4, 5 ] );
print join( ' ', map { $_->{hi} } @{$out} ), "\n";
```

Printed: `4 13 22 15`

**Method:** Transform both lists, multiply the spectra, transform back.

### `convolve_u`

**In plain words:** As `convolve`, with the variance of each output.

**Call:** `my ( $out, $variance ) = convolve_u( $a, $b, $std_dev_a, $std_dev_b, $out, $variance, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a`, `b` | list ref of double-double | sample | The two lists | Not empty |
| `std_dev_a`, `std_dev_b` | list ref of numbers | sample unit | Standard uncertainties | Same lengths as `a`, `b` |
| `out`, `variance`, `scratch` | integer | items | Lengths | `undef` gives the natural length |

**Result:** The output list and a list ref of real variances.

**Errors:** As `convolve`.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(convolve_u);
my ( $out, $var ) = convolve_u( [ 1, 2, 3 ], [ 4, 5 ], [ 0.1, 0.1, 0.1 ], [ 0.1, 0.1 ] );
printf "%.2f\n", $var->[0];
```

Printed: `0.17`

**Method:** The variances follow from the linear transform.

### `czt`

**In plain words:** The spectrum at the frequencies that you choose, not only the usual ones.

**Call:** `my $out = czt( $x, $start, $step, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | list ref of complex | sample | Input samples | Not empty |
| `start` | number | cycles per sample | First frequency | Finite |
| `step` | number | cycles per sample | Step between frequencies | Finite |
| `out` | integer | points | Output length | `undef` gives the length of `x` |
| `scratch` | integer | items | Scratch length | `undef` gives `czt_scratch_len` |

**Result:** A list ref of complex double-doubles for `exp(-2 pi i j (start + k step))`.

**Errors:** `InvalidInput` for an empty list or a value that is not finite.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(czt);
my $out = czt( [ 1, 2, 3, 4 ], 0, 0.25 );
print $out->[1]{re}{hi}, '/', $out->[1]{im}{hi}, "\n";
```

Printed: `-2/2`

**Method:** The chirp identity turns the sum into a convolution.

### `czt_u`

**In plain words:** As `czt`, with the variance of each output.

**Call:** `my ( $out, $variance ) = czt_u( $x, $start, $step, $std_dev, $out, $variance, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | list ref of complex | sample | Input samples | Not empty |
| `start`, `step` | number | cycles per sample | Frequencies | Finite |
| `std_dev` | list ref of `{re, im}` | sample unit | Standard uncertainties | Same length as `x` |
| `out`, `variance`, `scratch` | integer | items | Lengths | `undef` gives the natural length |

**Result:** The output list and a list ref of `{ re, im, cov }` variances.

**Errors:** As `czt`.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(czt_u);
my ( $out, $var ) = czt_u( [ 1, 2, 3, 4 ], 0, 0.25, [ 0.1, 0.1, 0.1, 0.1 ] );
printf "%.2f\n", $var->[0]{re};
```

Printed: `0.04`

**Method:** The variances follow from the linear transform.

### `deconvolve_scratch_len`

**In plain words:** Tells how much work space a deconvolution needs.

**Call:** `my $length = deconvolve_scratch_len($n);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | samples | Length | 1 or more |

**Result:** The scratch length in complex items.

**Errors:** `InvalidInput` when `n` is 0; `Overflow` when too large.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(deconvolve_scratch_len);
print deconvolve_scratch_len(4), "\n";
```

Printed: `40`

**Method:** The C library sizes the transform buffers.

### `deconvolve`

**In plain words:** Undoes a smearing that a known kernel caused.

**Call:** `my ( $out, $factor ) = deconvolve( $y, $h, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | list ref of double-double | sample | Smeared signal | Not empty |
| `h` | list ref of double-double | sample | Kernel | Same length as `y` |
| `out` | integer | items | Output length | `undef` gives the length of `y` |
| `scratch` | integer | items | Scratch length | `undef` gives `deconvolve_scratch_len` |

**Result:** The signal and the factor: the largest over the smallest spectral magnitude of `h`. A large factor means a poor answer.

**Errors:** `InvalidInput` when a spectral value of `h` is 0; `Length` when the lists differ in length.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(deconvolve);
my ( $out, $factor ) = deconvolve( [ 1, 2, 3, 4 ], [ 1, 0, 0, 0 ] );
print join( ' ', map { $_->{hi} } @{$out} ), " $factor\n";
```

Printed: `1 2 3 4 1`

**Method:** Divide the spectrum of `y` by the spectrum of `h`, and transform back.

### `deconvolve_u`

**In plain words:** As `deconvolve`, with the variance of each output.

**Call:** `my ( $out, $variance, $factor ) = deconvolve_u( $y, $h, $std_dev, $out, $variance, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y`, `h` | list ref of double-double | sample | Signal and kernel | Same length |
| `std_dev` | list ref of numbers | sample unit | Standard uncertainties of `y` | Same length as `y` |
| `out`, `variance`, `scratch` | integer | items | Lengths | `undef` gives the natural length |

**Result:** The signal, the real variances and the factor.

**Errors:** As `deconvolve`.

**Example:**

```perl
use Math::RiceMath::XprecFft qw(deconvolve_u);
my ( $out, $var, $factor ) = deconvolve_u( [ 1, 2, 3, 4 ], [ 1, 0, 0, 0 ], [ 0.1, 0.1, 0.1, 0.1 ] );
printf "%.2f %s\n", $var->[0], $factor;
```

Printed: `0.01 1`

**Method:** As `deconvolve`, with the variances of the linear steps.

## Errors

A C status that is not 0 throws an object of a class under `Math::RiceMath::XprecFft::Error`. Each object has the methods `status`, `kind`, `kind_name`, `field` and `reason`. It prints as a message.

| Class | Cause | Fix |
| --- | --- | --- |
| `InvalidInput` | A value is not valid | Read the field name in the message |
| `Length` | A length is wrong | Give the right length |
| `Overflow` | A size is too large | Use a smaller input |
| `NullPointer` | A pointer is null | Report this as a fault |
| `Internal` | An internal fault | Report this as a fault |
| `LibraryNotFound` | The C library is missing | Set `RICEMATH_XPREC_FFT_LIB` |

Test a caught error with `->isa('Math::RiceMath::XprecFft::Error')`.

## Number types

A real number is a Perl number or a hash `{ hi, lo }`. The sum `hi + lo` is the value, and `hi` holds the leading 53 bits. A Perl number is read as `{ hi => $x, lo => 0 }`.

## Accuracy

A result has about 32 decimal digits. Each output equals the Rust library output bit for bit. The test `perl/t/10-replay.t` replays every fixture row to prove this.

## Release notes

Version 0.1.0.

## Help

Read the module help with `perldoc perl/lib/Math/RiceMath/XprecFft.pm`. Report a fault in the project issue list.

## Technical notes

**Lint and tests.** The gate runs `perl -c`, `podchecker`, `perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc`, and `prove -I perl/lib -r perl/t`. To switch off one rule for one line, write `## no critic (Policy::Name) -- reason` on that line. The policy name and the reason are required.

**Example.** The script `perl/examples/example.pl` is below. The test `perl/t/20-docs.t` runs it and compares its output with the text block after the marker.

```perl
package main;

use strict;
use warnings;

use Math::RiceMath::XprecFft qw(unit fft rfft convolve deconvolve fft_scratch_len);

# Print the real part of each complex item with one decimal.
sub show_complex {
    my ( $label, $list ) = @_;
    my @text = map { sprintf '%.1f%+.1fi', $_->{re}{hi}, $_->{im}{hi} } @{$list};
    print "$label: @text\n";
    return;
}

# Print the high part of each double-double item with one decimal.
sub show_real {
    my ( $label, $list ) = @_;
    my @text = map { sprintf '%.1f', $_->{hi} } @{$list};
    print "$label: @text\n";
    return;
}

my $root = unit( 1, 8 );
printf "unit(1, 8): %.4f%+.4fi\n", $root->{re}{hi}, $root->{im}{hi};
print 'fft_scratch_len(8): ', fft_scratch_len(8), "\n";
show_complex( 'fft',  fft( [ 1, 2, 3, 4 ], -1 ) );
show_complex( 'rfft', rfft( [ 1, 2, 3, 4 ] ) );
show_real( 'convolve', convolve( [ 1, 2, 3 ], [ 4, 5 ] ) );
my ( $x, $factor ) = deconvolve( [ 1, 2, 3, 4 ], [ 1, 0, 0, 0 ] );
show_real( 'deconvolve', $x );
printf "factor: %.1f\n", $factor;

# An out length of 2 is too short for 4 samples: the C library reports a length error.
my $ok = eval { fft( [ 1, 2, 3, 4 ], -1, 2 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::XprecFft::Error') ) {
    print 'error: ', $@->kind_name, ' in ', $@->field, "\n";
}
else {
    print "no error\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
unit(1, 8): 0.7071+0.7071i
fft_scratch_len(8): 48
fft: 10.0+0.0i -2.0+2.0i -2.0+0.0i -2.0-2.0i
rfft: 10.0+0.0i -2.0+2.0i -2.0+0.0i
convolve: 4.0 13.0 22.0 15.0
deconvolve: 1.0 2.0 3.0 4.0
factor: 1.0
error: Length in out
```



See [language coverage](language-coverage.md) for the functions that this language has under another name or has not.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
