# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-xprec-fft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-xprec-fft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-xprec-fft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-xprec-fft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-xprec-fft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-xprec-fft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-xprec-fft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-xprec-fft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-xprec-fft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-xprec-fft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic](https://github.com/ricemath/ricemath-xprec-fft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

The Ada crate `ricemath_xprec_fft` does Fourier transforms, convolutions and deconvolutions with about 32 decimal digits. It is a native Ada 2022 port of every function of the Rust library. Use it when a `Long_Float` loses all the digits of your answer. See [the function pages](pages/functions.md) for plain-word guides.

You can:

- Add, subtract, multiply, divide and take the square root of numbers with about 32 digits.
- Get roots of unity: the numbers cos and sin of 2 pi k / n.
- Transform a list of complex samples of any length, and a list of real samples.
- Convolve two lists without rounding noise.
- Compute the spectrum at any chosen frequencies (the chirp z-transform).
- Undo a smearing that a known filter caused.
- Get the variance of each output from the variance of each input.

## Install

Use Alire:

```sh
alr with ricemath_xprec_fft
```

If the registry does not have this version, build it from the source. Use it from a clone. In your own crate, add a pin:

```sh
alr with ricemath_xprec_fft --use=../ricemath-xprec-fft/ada
```

Or add `with "ricemath_xprec_fft.gpr";` to your project file. The crate needs GNAT with Ada 2022 and has no other dependency.

Every package is generic over a floating-point type. Make the packages once, for example with `Long_Float`:

```ada
package D  is new Ricemath_Xprec_Fft.Double_Doubles (Long_Float);
package Tu is new Ricemath_Xprec_Fft.Turn (D);
package Fo is new Ricemath_Xprec_Fft.Fourier (D);
package Pr is new Ricemath_Xprec_Fft.Products (D);
package Un is new Ricemath_Xprec_Fft.Unfold (D, Pr);
```

## Quick start

The example below is the file `ada/examples/example_run.adb`. An AUnit test keeps its code and its output equal to this document.

<!-- code of ada/examples/example_run.adb -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Xprec_Fft;
with Ricemath_Xprec_Fft.Double_Doubles;
with Ricemath_Xprec_Fft.Turn;

package body Example_Run is

   package D is new Ricemath_Xprec_Fft.Double_Doubles (Long_Float);
   package Tu is new Ricemath_Xprec_Fft.Turn (D);

   procedure Show (Name : String; Value : Long_Float);

   procedure Show (Name : String; Value : Long_Float) is
   begin
      Ada.Text_IO.Put (Name & " = ");
      Ada.Long_Float_Text_IO.Put (Value, Fore => 1, Aft => 10, Exp => 0);
      Ada.Text_IO.New_Line;
   end Show;

   procedure Run is
      Good : constant Tu.Unit_Result := Tu.Unit (1, 8);
      Bad  : constant Tu.Unit_Result := Tu.Unit (1, 0);
   begin
      if Good.Failed then
         Ada.Text_IO.Put_Line ("error: " & Ricemath_Xprec_Fft.Message (Good.Err));
      else
         Show ("cos", Good.Value.Re.Hi);
         Show ("sin", Good.Value.Im.Hi);
      end if;
      if Bad.Failed then
         Ada.Text_IO.Put_Line ("error: " & Ricemath_Xprec_Fft.Message (Bad.Err));
      end if;
   end Run;

end Example_Run;
```

The first call succeeds. The second call has `N = 0` and gives an error value. Output of the program `ada/examples/example.adb`:

<!-- expected output of ada/examples/example.adb -->
```text
cos = 0.7071067812
sin = 0.7071067812
error: n: must not be 0
```

## Functions

The Ada procedures and functions take the same steps as the Rust code. Each one returns a result record: `Failed` is `False` when the call worked. When `Failed` is `True`, the field `Err` holds the error. A procedure puts this record in its last `out` argument, `Result`. Your code gives the `Output` and `Scratch` arrays, so the library makes no allocation of its own. Arrays are read from their first index. `U64` is `Interfaces.Unsigned_64`.

In the examples, `Show (X)` prints `X` with `Ada.Long_Float_Text_IO.Put (X, Fore => 1, Aft => 1, Exp => 0)`, and `Img (N)` is `Ricemath_Xprec_Fft.Img`. The examples with `Long_Float` use the packages of the Install section. Each example prints the result shown under it. The outputs were worked out with exact arithmetic.

### `Unit`

**In plain words:** The point on the unit circle at the angle 2 pi k / n. It is the Rust function `unit`. It is in `Tu`.

**Call:** `function Unit (K, N : U64) return Unit_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `K` | `U64` | count | The step number | any |
| `N` | `U64` | count | The number of steps in a turn | not 0 |

**Result:** `Value.Re` is the cosine and `Value.Im` is the sine. The error of each part is at most 2^-102.

**Errors:** `Invalid_Input` named `n` when `N` is 0. Fix: give `N` of 1 or more.

**Example:**

```ada
Show (Tu.Unit (0, 1).Value.Re.Hi);
```

```text
1.0
```

**Method:** The turn K / N is cut to at most one eighth of a turn with integers. A Taylor series then runs in double-double.

### `Sqrt`

**In plain words:** The square root of a number with about 32 digits. It is the Rust function `sqrt`. It is in `Tu`. The package `Floats` has a `Sqrt` for a plain `Real`.

**Call:** `function Sqrt (X : D.Double_Double) return Sqrt_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `D.Double_Double` | any | The number | finite, not negative |

**Result:** `Value`, with a relative error of at most 2^-102.

**Errors:** `Invalid_Input` named `self` when `X` is not finite or is negative. Fix: give a finite value of 0 or more.

**Example:**

```ada
Show (Tu.Sqrt (D.From (4.0)).Value.Hi);
```

```text
2.0
```

**Method:** Start with the `Real` square root of `X.Hi`. Then do two Newton steps.

### `Fill_Roots`

**In plain words:** Fill an array with the roots of unity exp (2 pi i k / n). It is a helper of the Rust code that the Ada crate shows.

**Call:** `procedure Fill_Roots (Tw : in out D.Complex_Array)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Tw` | `D.Complex_Array` | none | The array to fill. Its length is n. | any length |

**Result:** `Tw (k)` is exp (2 pi i k / n). Each entry has the same bits as `Unit (k, n)`.

**Errors:** None. An empty array stays empty.

**Example:**

```ada
Tw : D.Complex_Array (0 .. 0);
...
Tu.Fill_Roots (Tw);
Show (Tw (0).Re.Hi);
```

```text
1.0
```

**Method:** When n is a multiple of 8, the series runs only for the first eighth.

### `Fft`

**In plain words:** The Fourier transform of a complex list of any length. It is the Rust function `fft`. It is in `Fo`.

**Call:** `procedure Fft (X : D.Complex_Array; Dir : Direction; Output, Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `D.Complex_Array` | any | The samples | not empty, finite |
| `Dir` | `Direction` | none | `Forward` or `Inverse` | none |
| `Output` | `D.Complex_Array` | same as `X` | The transform | same length as `X` |
| `Scratch` | `D.Complex_Array` | none | Working space | `Fft_Scratch_Len (X'Length)` items or more |

**Result:** `Output` holds the transform. The inverse has the sign + and the factor 1 / n.

**Errors:** `Invalid_Input` named `x` (cause: empty or not finite); `Length` named `out`; `Length` named `scratch`; `Overflow`. Fix: give the right lengths and finite values.

**Example:**

```ada
X   : D.Complex_Array (0 .. 3) := [others => (others => D.Ty.Zero)];
Out : D.Complex_Array (0 .. 3);
Sc  : D.Complex_Array (0 .. Natural (Fo.Fft_Scratch_Len (4).Length) - 1);
R   : Fo.Status;
...
X (0).Re := D.Ty.One;
Fo.Fft (X, Fo.Forward, Out, Sc, R);
for V of Out loop Show (V.Re.Hi); end loop;
```

```text
1.0
1.0
1.0
1.0
```

**Method:** A length with only the factors 2, 3 and 5 runs a Stockham transform. Any other length runs Bluestein's method.

### `Fft_Scratch_Len`

**In plain words:** The number of scratch items that `Fft`, `Rfft`, `Irfft`, `Fft_U` and `Rfft_U` need for n samples. It is the Rust function `fft_scratch_len`.

**Call:** `function Fft_Scratch_Len (N : U64) return Length_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `N` | `U64` | count | The number of samples | any |

**Result:** `Length`, in `D.Complex_Double` items. It is 0 for `N = 0`.

**Errors:** `Overflow` named `fft_scratch_len` when the length does not fit in `U64`. Fix: use a shorter list.

**Example:**

```ada
Put_Line (Img (Natural (Fo.Fft_Scratch_Len (0).Length)));
```

```text
0
```

**Method:** The length depends only on whether n has other prime factors than 2, 3 and 5.

### `Rfft`

**In plain words:** The forward transform of a real list. It gives the first n / 2 + 1 entries. It is the Rust function `rfft`.

**Call:** `procedure Rfft (X : D.Double_Array; Output, Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `D.Double_Array` | any | The real samples, n of them | not empty, finite |
| `Output` | `D.Complex_Array` | same as `X` | The entries | n / 2 + 1 items |
| `Scratch` | `D.Complex_Array` | none | Working space | `Fft_Scratch_Len (n)` items or more |

**Result:** `Output` holds the first n / 2 + 1 outputs of the forward transform.

**Errors:** `Invalid_Input` named `x`; `Length` named `out` or `scratch`; `Overflow`. Fix: give the right lengths and finite values.

**Example:**

```ada
X   : D.Double_Array (0 .. 3) := [others => D.Ty.Zero];
Out : D.Complex_Array (0 .. 2);
Sc  : D.Complex_Array (0 .. Natural (Fo.Fft_Scratch_Len (4).Length) - 1);
R   : Fo.Status;
...
X (0) := D.Ty.One;
Fo.Rfft (X, Out, Sc, R);
for V of Out loop Show (V.Re.Hi); end loop;
```

```text
1.0
1.0
1.0
```

**Method:** The real list goes through the complex transform. Only the half that carries information stays.

### `Rfft_U`

**In plain words:** `Rfft` with the variance of each output. It is the Rust function `rfft_u`.

**Call:** `procedure Rfft_U (X : D.Double_Array; Std_Dev : D.Pair_Array; Output : in out D.Complex_Array; Variance : in out D.Variance_Array; Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `D.Double_Array` | any | The real samples | not empty, finite |
| `Std_Dev` | `D.Pair_Array` | unit of `X` | Standard deviations (real, imaginary): one pair, or one for each sample | finite; only the real part is used |
| `Output` | `D.Complex_Array` | unit of `X` | The entries | n / 2 + 1 items |
| `Variance` | `D.Variance_Array` | unit of `X` squared | `Re`, `Im` and `Cov` of each entry | n / 2 + 1 items |
| `Scratch` | `D.Complex_Array` | none | Working space | `Fft_Scratch_Len (n)` items or more |

**Result:** `Output` and `Variance`.

**Errors:** The errors of `Rfft`; `Length` or `Invalid_Input` named `variance` or `std_dev`. Fix: give one pair or n pairs, and the right lengths.

**Example:** Call it as `Rfft`, with `Std_Dev` of `[(1.0, 1.0)]` and a `Variance` array of the same length as `Output`. After the call, `Variance (k)` holds the variance of `Output (k)`.

**Method:** The variance of the real and imaginary part follows from the transform of the variance list. The samples are independent.

### `Irfft`

**In plain words:** The real list whose `Rfft` is `X`, with the factor 1 / n. It is the Rust function `irfft`.

**Call:** `procedure Irfft (X : D.Complex_Array; Output : in out D.Double_Array; Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `D.Complex_Array` | any | The entries | n / 2 + 1 items, finite |
| `Output` | `D.Double_Array` | same as `X` | The real list, n items | not empty |
| `Scratch` | `D.Complex_Array` | none | Working space | `Fft_Scratch_Len (n)` items or more |

**Result:** `Output` holds the real list. The imaginary parts of the first entry and of the entry at n / 2 are not used.

**Errors:** `Invalid_Input` named `out` (empty) or `x` (not finite); `Length` named `x` or `scratch`. Fix: give the right lengths and finite values.

**Example:**

```ada
X   : D.Complex_Array (0 .. 2) := [others => (Re => D.Ty.One, Im => D.Ty.Zero)];
Out : D.Double_Array (0 .. 3);
Sc  : D.Complex_Array (0 .. Natural (Fo.Fft_Scratch_Len (4).Length) - 1);
R   : Fo.Status;
...
Fo.Irfft (X, Out, Sc, R);
Show (Out (0).Hi);
```

```text
1.0
```

**Method:** The entries are completed with their conjugates. The inverse complex transform then runs.

### `Fft_U`

**In plain words:** `Fft` with the variance of each output. It is the Rust function `fft_u`.

**Call:** `procedure Fft_U (X : D.Complex_Array; Dir : Direction; Std_Dev : D.Pair_Array; Output : in out D.Complex_Array; Variance : in out D.Variance_Array; Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X`, `Dir`, `Output`, `Scratch` | as `Fft` | as `Fft` | as `Fft` | as `Fft` |
| `Std_Dev` | `D.Pair_Array` | unit of `X` | Standard deviations (real, imaginary): one pair, or one for each sample | finite |
| `Variance` | `D.Variance_Array` | unit of `X` squared | `Re`, `Im` and `Cov` of each output | same length as `X` |

**Result:** `Output` and `Variance`.

**Errors:** The errors of `Fft`; `Length` named `variance`; `Length` or `Invalid_Input` named `std_dev`. Fix: give one pair or n pairs, and the right lengths.

**Example:** Call it as `Fft`, with `Std_Dev` of `[(1.0, 1.0)]` and a `Variance` array of the same length as `X`. For one sample, `Variance (0).Re` and `Variance (0).Im` are 1.0 and `Variance (0).Cov` is 0.0.

**Method:** With p and q the variances of the real and the imaginary part, the variance of the real output is sum (p + q) / 2 plus a term from the transform of p - q.

### `Convolve`

**In plain words:** The linear convolution of two real lists. It is the Rust function `convolve`. It is in `Pr`.

**Call:** `procedure Convolve (A, B : D.Double_Array; Output : in out D.Double_Array; Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A`, `B` | `D.Double_Array` | any | The two lists | not empty, finite |
| `Output` | `D.Double_Array` | unit of `A` times unit of `B` | The convolution | `A'Length + B'Length - 1` items |
| `Scratch` | `D.Complex_Array` | none | Working space | `Convolve_Scratch_Len` items or more |

**Result:** `Output (k)` is the sum of `A (i) * B (k - i)`. `Output` does not change on an error.

**Errors:** `Invalid_Input` named `a` or `b`; `Length` named `out` or `scratch`; `Overflow`. Fix: give the right lengths and finite values.

**Example:**

```ada
A   : constant D.Double_Array := [D.From (1.0), D.From (2.0)];
B   : constant D.Double_Array := [D.From (3.0), D.From (4.0)];
Out : D.Double_Array (0 .. 2);
Sc  : D.Complex_Array (0 .. Natural (Pr.Convolve_Scratch_Len (2, 2).Length) - 1);
R   : Pr.Status;
...
Pr.Convolve (A, B, Out, Sc, R);
for V of Out loop Show (V.Hi); end loop;
```

```text
3.0
10.0
8.0
```

**Method:** Both lists are padded to a power of 2. The spectra are multiplied. The error is below 2^-100 of the product of the sums of the sizes.

### `Convolve_Scratch_Len`

**In plain words:** The number of scratch items that `Convolve` and `Convolve_U` need. It is the Rust function `convolve_scratch_len`.

**Call:** `function Convolve_Scratch_Len (N, M : U64) return Length_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `N`, `M` | `U64` | count | The lengths of the two lists | not 0 |

**Result:** `Length`, in `D.Complex_Double` items.

**Errors:** `Invalid_Input` named `n` or `m` when 0; `Overflow` named `convolve_scratch_len`. Fix: give lengths of 1 or more.

**Example:**

```ada
Put_Line (Img (Natural (Pr.Convolve_Scratch_Len (1, 1).Length)));
```

```text
7
```

**Method:** The length is 3 L plus `Fft_Scratch_Len (L)`, with L the power of 2 above N + M - 1.

### `Convolve_U`

**In plain words:** `Convolve` with the variance of each output. It is the Rust function `convolve_u`.

**Call:** `procedure Convolve_U (A, B : D.Double_Array; Std_Dev_A, Std_Dev_B : Real_Array; Output : in out D.Double_Array; Variance : in out Real_Array; Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A`, `B`, `Output`, `Scratch` | as `Convolve` | as `Convolve` | as `Convolve` | as `Convolve` |
| `Std_Dev_A`, `Std_Dev_B` | `Real_Array` | unit of `A`, `B` | Standard uncertainty: one for all, or one for each sample | finite |
| `Variance` | `Real_Array` | unit of `Output` squared | The variance of each output | same length as `Output` |

**Result:** `Output` and `Variance`.

**Errors:** The errors of `Convolve`; `Length` named `variance`; `Length` or `Invalid_Input` named `std_dev_a` or `std_dev_b`. Fix: give one value or one for each sample.

**Example:**

```ada
A   : constant D.Double_Array := [D.From (1.0)];
Sd  : constant Pr.Real_Array := [1.0];
Out : D.Double_Array (0 .. 0);
Var : Pr.Real_Array (0 .. 0);
Sc  : D.Complex_Array (0 .. Natural (Pr.Convolve_Scratch_Len (1, 1).Length) - 1);
R   : Pr.Status;
...
Pr.Convolve_U (A, A, Sd, Sd, Out, Var, Sc, R);
Show (Out (0).Hi);
Show (Var (0));
```

```text
1.0
3.0
```

**Method:** The variance is conv (sa^2, b^2) + conv (a^2, sb^2) + conv (sa^2, sb^2). The samples are independent.

### `Czt`

**In plain words:** The chirp z-transform: the spectrum at chosen frequencies. It is the Rust function `czt`.

**Call:** `procedure Czt (X : D.Complex_Array; Start, Step : Real; Output, Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `D.Complex_Array` | any | The samples | not empty, finite |
| `Start` | `Real` | cycles per sample | The first frequency | finite |
| `Step` | `Real` | cycles per sample | The distance between frequencies | finite |
| `Output` | `D.Complex_Array` | unit of `X` | One item for each wanted frequency | not empty |
| `Scratch` | `D.Complex_Array` | none | Working space | `Czt_Scratch_Len` items or more |

**Result:** `Output (k)` is the sum of `X (j) * e^(-2 pi i j (Start + k Step))`. `Output` does not change on an error. With `Start` 0 and `Step` 1 / n it is the forward transform.

**Errors:** `Invalid_Input` named `x`, `start`, `step` or `out`; `Length` named `scratch`; `Overflow`. Fix: give finite values and an `Output` that is not empty.

**Example:**

```ada
X   : D.Complex_Array (0 .. 1) := [others => (others => D.Ty.Zero)];
Out : D.Complex_Array (0 .. 1);
Sc  : D.Complex_Array (0 .. Natural (Pr.Czt_Scratch_Len (2, 2).Length) - 1);
R   : Pr.Status;
...
X (0).Re := D.Ty.One;
Pr.Czt (X, 0.0, 0.5, Out, Sc, R);
for V of Out loop Show (V.Re.Hi); end loop;
```

```text
1.0
1.0
```

**Method:** Bluestein's identity j k = (j^2 + k^2 - (k - j)^2) / 2 turns the sum into a convolution. The error is about 2^-95 of the sum of the sizes.

### `Czt_Scratch_Len`

**In plain words:** The number of scratch items that `Czt` and `Czt_U` need. It is the Rust function `czt_scratch_len`.

**Call:** `function Czt_Scratch_Len (N, Count : U64) return Length_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `N` | `U64` | count | The number of samples | not 0 |
| `Count` | `U64` | count | The number of outputs | not 0 |

**Result:** `Length`, in `D.Complex_Double` items.

**Errors:** `Invalid_Input` named `n` or `count` when 0; `Overflow` named `czt_scratch_len`. Fix: give counts of 1 or more.

**Example:**

```ada
R : constant Pr.Length_Result := Pr.Czt_Scratch_Len (0, 1);
...
Put_Line (Message (R.Err));
```

```text
n: must not be 0
```

**Method:** The length is 3 L plus `Fft_Scratch_Len (L)`, with L the power of 2 above N + Count + N - 2.

### `Czt_U`

**In plain words:** `Czt` with the variance of each output. It is the Rust function `czt_u`.

**Call:** `procedure Czt_U (X : D.Complex_Array; Start, Step : Real; Std_Dev : D.Pair_Array; Output : in out D.Complex_Array; Variance : in out D.Variance_Array; Scratch : in out D.Complex_Array; Result : out Status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X`, `Start`, `Step`, `Output`, `Scratch` | as `Czt` | as `Czt` | as `Czt` | as `Czt` |
| `Std_Dev` | `D.Pair_Array` | unit of `X` | Standard deviations (real, imaginary): one pair, or one for each sample | finite |
| `Variance` | `D.Variance_Array` | unit of `X` squared | `Re`, `Im` and `Cov` of each output | same length as `Output` |

**Result:** `Output` and `Variance`.

**Errors:** The errors of `Czt`; `Length` named `variance`; `Length` or `Invalid_Input` named `std_dev`. Fix: give one pair or n pairs.

**Example:** Call it as `Czt`, with `Std_Dev` of `[(1.0, 1.0)]` and a `Variance` array of the same length as `Output`.

**Method:** The variance comes from the transform of p - q at twice `Start` and twice `Step`.

### `Deconvolve`

**In plain words:** Undo a circular smearing: find x with h * x = y. It is the Rust function `deconvolve`. It is in `Un`.

**Call:** `procedure Deconvolve (Y, H : D.Double_Array; Output : in out D.Double_Array; Scratch : in out D.Complex_Array; Result : out Factor_Result)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `D.Double_Array` | any | The smeared data | not empty, finite |
| `H` | `D.Double_Array` | none | The filter | same length as `Y`, finite, no exact zero in its spectrum |
| `Output` | `D.Double_Array` | unit of `Y` | The answer x | same length as `Y` |
| `Scratch` | `D.Complex_Array` | none | Working space | `Deconvolve_Scratch_Len` items or more |

**Result:** `Output` holds x. `Factor` is the largest size of the spectrum of `H` over the smallest. The uncertainty of the data grows by about this factor.

**Errors:** `Invalid_Input` named `y` or `h` (also when the spectrum of `H` has an exact zero); `Length` named `h`, `out` or `scratch`. Fix: use a filter whose spectrum has no zero.

**Example:**

```ada
Y   : constant D.Double_Array := [D.From (2.0), D.From (4.0)];
H   : constant D.Double_Array := [D.From (1.0), D.From (0.0)];
Out : D.Double_Array (0 .. 1);
Sc  : D.Complex_Array (0 .. Natural (Un.Deconvolve_Scratch_Len (2).Length) - 1);
R   : Un.Factor_Result;
...
Un.Deconvolve (Y, H, Out, Sc, R);
for V of Out loop Show (V.Hi); end loop;
Show (R.Factor);
```

```text
2.0
4.0
1.0
```

**Method:** Divide the spectrum of `Y` by the spectrum of `H`, then transform back.

### `Deconvolve_Scratch_Len`

**In plain words:** The number of scratch items that `Deconvolve` and `Deconvolve_U` need. It is the Rust function `deconvolve_scratch_len`.

**Call:** `function Deconvolve_Scratch_Len (N : P.U64) return P.Length_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `N` | `U64` | count | The number of samples | not 0 |

**Result:** `Length`, in `D.Complex_Double` items.

**Errors:** `Invalid_Input` named `n` when 0; `Overflow` named `deconvolve_scratch_len`. Fix: give `N` of 1 or more.

**Example:**

```ada
R : constant Pr.Length_Result := Un.Deconvolve_Scratch_Len (0);
...
Put_Line (Message (R.Err));
```

```text
n: must not be 0
```

**Method:** The length is 4 N plus `Fft_Scratch_Len (N)`.

### `Deconvolve_U`

**In plain words:** `Deconvolve` with the variance of each output. It is the Rust function `deconvolve_u`.

**Call:** `procedure Deconvolve_U (Y, H : D.Double_Array; Std_Dev : P.Real_Array; Output : in out D.Double_Array; Variance : in out P.Real_Array; Scratch : in out D.Complex_Array; Result : out Factor_Result)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y`, `H`, `Output`, `Scratch` | as `Deconvolve` | as `Deconvolve` | as `Deconvolve` | as `Deconvolve` |
| `Std_Dev` | `P.Real_Array` | unit of `Y` | Standard uncertainty: one for all, or one for each sample | finite |
| `Variance` | `P.Real_Array` | unit of `Y` squared | The variance of each output | same length as `Y` |

**Result:** `Output`, `Variance` and `Factor`.

**Errors:** The errors of `Deconvolve`; `Length` or `Invalid_Input` named `std_dev` or `variance`. Fix: give one value or one for each sample.

**Example:** Call it as `Deconvolve`, with `Std_Dev` of `[1.0]` and a `Variance` array of the same length as `Y`.

**Method:** The variance of each output is the sum of the variances of the data, divided by the spectrum of `H` (1 / H).

### `Message`

**In plain words:** The text of an error. It is the Rust `Display` of the same error. It is in `Ricemath_Xprec_Fft`.

**Call:** `function Message (E : Error) return String`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `E` | `Error` | none | The error from `Err` | none |

**Result:** `<name>: <reason>`, `<name>: length <found>, expected <expected>`, `<function>: the value does not fit` or `the writer reported an error`.

**Errors:** None.

**Example:**

```ada
Put_Line (Message ((Kind => Length, Length_Name => To_Text ("re"), Expected => 8, Found => 3)));
```

```text
re: length 3, expected 8
```

**Method:** A case on the kind of the error.

### `New_Double`

**In plain words:** Make a `Double_Double` from two parts. It is in `D`.

**Call:** `function New_Double (Hi, Lo : Real) return Double_Double`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Hi` | `Real` | any | The large part | none |
| `Lo` | `Real` | same as `Hi` | The small part, below one unit of the last place of `Hi` | none |

**Result:** The number `Hi + Lo`, with the parts in normal form.

**Errors:** None. A value that is not finite stays not finite: test it with `Is_Finite`.

**Example:**

```ada
Show (D.New_Double (1.0, 0.0).Hi);
```

```text
1.0
```

**Method:** An error-free sum of the two parts.

### `From`

**In plain words:** Make a `Double_Double` from one `Real`. It is in `D`.

**Call:** `function From (V : Real) return Double_Double`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `V` | `Real` | any | The value | none |

**Result:** `Hi` is `V` and `Lo` is 0.0.

**Errors:** None.

**Example:**

```ada
Show (D.From (2.5).Hi);
```

```text
2.5
```

**Method:** The two fields are set directly.

### `Is_Finite`

**In plain words:** Test that a number is not infinite and not a NaN. It is in `D`. It takes a `Double_Double` or a `Real`.

**Call:** `function Is_Finite (X : Double_Double) return Boolean` and `function Is_Finite (X : Real) return Boolean`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Double_Double` or `Real` | any | The value | none |

**Result:** `True` when every part is finite.

**Errors:** None.

**Example:**

```ada
Put_Line (Boolean'Image (D.Is_Finite (D.From (1.0))));
```

```text
TRUE
```

**Method:** A range test on each part.

### `"+"`, `"-"`, `"*"` and `"/"`

**In plain words:** Add, subtract, multiply and divide numbers with about 32 digits. Unary `"-"` also exists. They are in `D`.

**Call:** `function "+" (A, B : Double_Double) return Double_Double` (and the same for `"-"`, `"*"` and `"/"`)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A`, `B` | `Double_Double` | any | The two operands | for `"/"`, `B` is not 0 |

**Result:** The sum, difference, product or quotient. The relative error is at most 2^-102.

**Errors:** None. A division by 0 gives a value that is not finite: test it with `Is_Finite`.

**Example:**

```ada
Show (((D.From (1.0) + D.From (2.0)) * D.From (4.0) / D.From (8.0)).Hi);
```

```text
1.5
```

**Method:** Error-free sums and products of the two parts.

### `Fma`

**In plain words:** `A * B + C` with one rounding. It is in the generic package `Floats`.

**Call:** `function Fma (A, B, C : Real) return Real`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A`, `B`, `C` | `Real` | any | The operands | none |

**Result:** `A * B + C`, rounded once.

**Errors:** None.

**Example:**

```ada
Show (F.Fma (2.0, 3.0, 1.0));
```

```text
7.0
```

**Method:** Exact product, then one rounding.

### `Floor`

**In plain words:** The largest whole number that is not above `X`. It is in `Floats`.

**Call:** `function Floor (X : Real) return Real`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | any | The value | none |

**Result:** The whole number, as a `Real`.

**Errors:** None.

**Example:**

```ada
Show (F.Floor (-1.5));
```

```text
-2.0
```

**Method:** Round down.

### `Hypot`

**In plain words:** The length of the vector (X, Y), that is the square root of X^2 + Y^2, with no early overflow. It is in `Floats`.

**Call:** `function Hypot (X, Y : Real) return Real`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X`, `Y` | `Real` | any, the same for both | The two parts | none |

**Result:** The length, in the unit of `X`.

**Errors:** None.

**Example:**

```ada
Show (F.Hypot (3.0, 4.0));
```

```text
5.0
```

**Method:** A scaled square root.

## Errors

An error is a value. Read `Err.Kind`, then the fields of that kind. Use `Message (Err)` for a text.

| Kind | Fields | Text (as the Rust `Display`) |
|---|---|---|
| `Invalid_Input` | `Input_Name`, `Input_Reason` | `<name>: <reason>` |
| `Length` | `Length_Name`, `Expected`, `Found` | `<name>: length <found>, expected <expected>` |
| `Overflow` | `Function_Name` | `<function>: the value does not fit` |
| `Write` | none | `the writer reported an error` |

## Number types

`Double_Double` holds a value as the sum of two `Real` numbers, `Hi` and `Lo`. `Complex_Double` has two of them: `Re` and `Im`. Lengths are `Natural` for arrays and `U64` for the scratch-length functions. `Real` is any floating-point type: `Long_Float` gives about 32 digits, and `Float` gives about 14.

## Accuracy

The error bounds are those of the Rust code: 2^-102 for the four operations and 2^-100 for the other functions. The AUnit tests replay the fixture file `tests/fixtures/values.tsv` with the same limits for `Long_Float`, and with wider limits for `Float`.

## Release notes

Parts 1 to 5 are done: the numbers, the transforms, the products and unfolding, and this document with its example.

## Help

Read the comment under a subprogram in `ada/src/`: it names the Rust function and its errors. See the [function pages](pages/functions.md) for the Rust names.

## Technical notes

The library makes no allocation of its own: you give the `Output` and `Scratch` arrays. Errors are values, not exceptions. The crate builds with warnings as errors, and the gate runs GNATcheck, GNATprove and the AUnit tests.



See [language coverage](language-coverage.md) for the functions that this language has under another name or has not.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-xprec-fft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
