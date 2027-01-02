# Go library

**Languages:** [Rust](../README.md) | [C](c-api.md) | Go | [Blood](https://github.com/ricemath/ricemath-xprec-fft/blob/main/blood/README.md)

The Go package `xprecfft` does Fourier transforms, convolutions and deconvolutions with about 32 decimal digits. It is a pure Go port of every function of the Rust library. See [the function pages](pages/functions.md) for plain-word guides.

## Install

The module path is `ricemath.com/xprec-fft`. The package is `xprecfft`. It needs Go 1.24 or newer and uses the standard library only.

Install with `go get ricemath.com/xprec-fft@v0.1.0`.

If the registry does not have this version, build it from the source. Use it from a clone. Add a `replace` line in your `go.mod`:

```text
require ricemath.com/xprec-fft v0.1.0
replace ricemath.com/xprec-fft => ../ricemath-xprec-fft/go
```

## Quick start

The example below is the code of `go/example_test.go`. A Go test keeps it equal to this document.

### Success

```go
p, err := xprecfft.Unit(0, 1)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("cos = %.10g\n", p.Re.Hi())
fmt.Printf("sin = %.10g\n", p.Im.Hi())
```

### Error

```go
_, err := xprecfft.Unit(1, 0)
fmt.Println(errors.Is(err, xprecfft.ErrInvalidInput))
var bad *xprecfft.InvalidInputError
if errors.As(err, &bad) {
	fmt.Printf("name = %s\n", bad.Name)
	fmt.Printf("reason = %s\n", bad.Reason)
}
```

Output of both parts:

<!-- expected output of go/example_test.go -->
```text
cos = 1
sin = 0
true
name = n
reason = must not be 0
```

## Functions

The Go functions take the same steps as the Rust code, with the same integer and float types. The Go tests replay the same fixture rows as the Rust tests. Each Go name drops the package name and keeps the Rust meaning.

| Rust | Go | Meaning |
|---|---|---|
| `unit` | `Unit` | The point on the unit circle at the angle 2 pi k / n. |
| `fft` | `Fft` | The Fourier transform of a complex list of any length. |
| `fft_scratch_len` | `FftScratchLen` | The number of scratch elements that `Fft` needs for n samples. |
| `fft_u` | `FftU` | `Fft` with the variance of each output. |
| `rfft` | `Rfft` | The forward transform of a real list. It gives the first len(x)/2+1 entries. |
| `rfft_u` | `RfftU` | `Rfft` with the variance of each output. |
| `irfft` | `Irfft` | The real list whose `Rfft` is `x`, with the factor 1 / n. |
| `convolve` | `Convolve` | The linear convolution of two real lists. |
| `convolve_scratch_len` | `ConvolveScratchLen` | The number of scratch elements that `Convolve` needs. |
| `convolve_u` | `ConvolveU` | `Convolve` with the variance of each output. |
| `czt` | `Czt` | The chirp z-transform: the spectrum at chosen frequencies. |
| `czt_scratch_len` | `CztScratchLen` | The number of scratch elements that `Czt` needs. |
| `czt_u` | `CztU` | `Czt` with the variance of each output. |
| `deconvolve` | `Deconvolve` | Undo a circular smearing: find x with h * x = y. |
| `deconvolve_scratch_len` | `DeconvolveScratchLen` | The number of scratch elements that `Deconvolve` needs. |
| `deconvolve_u` | `DeconvolveU` | `Deconvolve` with the variance of each output. |
| `DoubleDouble` | `DoubleDouble` | A number of about 32 digits |
| `Complex` | `ComplexDouble` | A complex number with `Re` and `Im` |
| `Direction` | `Direction` | `DirectionForward` or `DirectionInverse` |
| `Error::InvalidInput` | `InvalidInputError` | A bad value |
| `Error::Length` | `LengthError` | A wrong length |
| `Error::Overflow` | `OverflowError` | A size does not fit |
| `Error::Write` | `WriteError` | The writer failed |

### `Unit`

**In plain words:** The point on the unit circle at the angle 2 pi k / n. It is the Rust function `unit`.

**Call:** `func Unit(k, n uint64) (ComplexDouble, error)`

**Inputs:** `k`, `n` (counts; `n` is not 0).

**Result:** The cosine in `Re` and the sine in `Im`.

**Errors:** `InvalidInputError` named `n` when `n` is 0.

### `Fft`

**In plain words:** The Fourier transform of a complex list of any length. It is the Rust function `fft`.

**Call:** `func Fft(x []ComplexDouble, direction Direction, out, scratch []ComplexDouble) error`

**Inputs:** `x` (any unit, not empty, finite); `out` (same length as `x`); `scratch` (`FftScratchLen(len(x))` elements).

**Result:** `out` holds the transform. The inverse has the factor 1 / n.

**Errors:** `InvalidInputError` for `x`; `LengthError` for `out` or `scratch`; `OverflowError`.

### `FftScratchLen`

**In plain words:** The number of scratch elements that `Fft` needs for n samples. It is the Rust function `fft_scratch_len`.

**Call:** `func FftScratchLen(n int) (int, error)`

**Inputs:** `n` (a count, not 0).

**Result:** The length, in `ComplexDouble` elements.

**Errors:** `InvalidInputError` named `n` when `n` is 0; `OverflowError`.

### `FftU`

**In plain words:** `Fft` with the variance of each output. It is the Rust function `fft_u`.

**Call:** `func FftU(x []ComplexDouble, direction Direction, stdDev [][2]float64, out []ComplexDouble, variance []ComplexVariance, scratch []ComplexDouble) error`

**Inputs:** As `Fft`, plus `stdDev` (one entry, or one for each sample, in the unit of `x`) and `variance` (same length as `x`).

**Result:** `out` and `variance`. The variance unit is the square of the unit of `stdDev`.

**Errors:** The errors of `Fft`; `LengthError` or `InvalidInputError` for `stdDev` or `variance`.

### `Rfft`

**In plain words:** The forward transform of a real list. It gives the first len(x)/2+1 entries. It is the Rust function `rfft`.

**Call:** `func Rfft(x []DoubleDouble, out, scratch []ComplexDouble) error`

**Inputs:** `x` (not empty, finite); `out` (len(x)/2+1 elements); `scratch`.

**Result:** `out` holds the entries.

**Errors:** `InvalidInputError` for `x`; `LengthError` for `out` or `scratch`; `OverflowError`.

### `RfftU`

**In plain words:** `Rfft` with the variance of each output. It is the Rust function `rfft_u`.

**Call:** `func RfftU(x []DoubleDouble, stdDev [][2]float64, out []ComplexDouble, variance []ComplexVariance, scratch []ComplexDouble) error`

**Inputs:** As `Rfft`, plus `stdDev` and `variance`.

**Result:** `out` and `variance`.

**Errors:** The errors of `Rfft`; errors for `stdDev` or `variance`.

### `Irfft`

**In plain words:** The real list whose `Rfft` is `x`, with the factor 1 / n. It is the Rust function `irfft`.

**Call:** `func Irfft(x []ComplexDouble, out []DoubleDouble, scratch []ComplexDouble) error`

**Inputs:** `x` (len(out)/2+1 elements); `out` (not empty); `scratch`.

**Result:** `out` holds the real list.

**Errors:** `InvalidInputError` for `out` or `x`; `LengthError` for `x` or `scratch`; `OverflowError`.

### `Convolve`

**In plain words:** The linear convolution of two real lists. It is the Rust function `convolve`.

**Call:** `func Convolve(a, b, out []DoubleDouble, scratch []ComplexDouble) error`

**Inputs:** `a`, `b` (not empty, finite); `out` (len(a)+len(b)-1 elements); `scratch` (`ConvolveScratchLen(len(a), len(b))` elements).

**Result:** `out` holds the convolution. Its unit is the product of the units.

**Errors:** `InvalidInputError` for `a` or `b`; `LengthError` for `out` or `scratch`; `OverflowError`.

### `ConvolveScratchLen`

**In plain words:** The number of scratch elements that `Convolve` needs. It is the Rust function `convolve_scratch_len`.

**Call:** `func ConvolveScratchLen(n, m int) (int, error)`

**Inputs:** `n`, `m` (counts, not 0).

**Result:** The length, in `ComplexDouble` elements.

**Errors:** `InvalidInputError` named `n` or `m`; `OverflowError`.

### `ConvolveU`

**In plain words:** `Convolve` with the variance of each output. It is the Rust function `convolve_u`.

**Call:** `func ConvolveU(a, b []DoubleDouble, stdDevA, stdDevB []float64, out []DoubleDouble, variance []float64, scratch []ComplexDouble) error`

**Inputs:** As `Convolve`, plus `stdDevA`, `stdDevB` and `variance`.

**Result:** `out` and `variance`.

**Errors:** The errors of `Convolve`; errors for `stdDevA`, `stdDevB` or `variance`.

### `Czt`

**In plain words:** The chirp z-transform: the spectrum at chosen frequencies. It is the Rust function `czt`.

**Call:** `func Czt(x []ComplexDouble, start, step float64, out, scratch []ComplexDouble) error`

**Inputs:** `x` (not empty, finite); `start`, `step` (finite, in cycles); `out` (not empty); `scratch` (`CztScratchLen(len(x), len(out))` elements).

**Result:** `out` holds the values.

**Errors:** `InvalidInputError` for `x`, `start`, `step` or `out`; `LengthError` for `scratch`; `OverflowError`.

### `CztScratchLen`

**In plain words:** The number of scratch elements that `Czt` needs. It is the Rust function `czt_scratch_len`.

**Call:** `func CztScratchLen(n, count int) (int, error)`

**Inputs:** `n`, `count` (counts, not 0).

**Result:** The length, in `ComplexDouble` elements.

**Errors:** `InvalidInputError` named `n` or `count`; `OverflowError`.

### `CztU`

**In plain words:** `Czt` with the variance of each output. It is the Rust function `czt_u`.

**Call:** `func CztU(x []ComplexDouble, start, step float64, stdDev [][2]float64, out []ComplexDouble, variance []ComplexVariance, scratch []ComplexDouble) error`

**Inputs:** As `Czt`, plus `stdDev` and `variance`.

**Result:** `out` and `variance`.

**Errors:** The errors of `Czt`; errors for `stdDev` or `variance`.

### `Deconvolve`

**In plain words:** Undo a circular smearing: find x with h * x = y. It is the Rust function `deconvolve`.

**Call:** `func Deconvolve(y, h, out []DoubleDouble, scratch []ComplexDouble) (float64, error)`

**Inputs:** `y`, `h` (same length, not empty, finite); `out` (same length); `scratch` (`DeconvolveScratchLen(len(y))` elements).

**Result:** `out` holds x. The number is the factor by which the uncertainty grows.

**Errors:** `InvalidInputError` for `y` or `h` (also when the spectrum of `h` has an exact zero); `LengthError`; `OverflowError`.

### `DeconvolveScratchLen`

**In plain words:** The number of scratch elements that `Deconvolve` needs. It is the Rust function `deconvolve_scratch_len`.

**Call:** `func DeconvolveScratchLen(n int) (int, error)`

**Inputs:** `n` (a count, not 0).

**Result:** The length, in `ComplexDouble` elements.

**Errors:** `InvalidInputError` named `n`; `OverflowError`.

### `DeconvolveU`

**In plain words:** `Deconvolve` with the variance of each output. It is the Rust function `deconvolve_u`.

**Call:** `func DeconvolveU(y, h []DoubleDouble, stdDev []float64, out []DoubleDouble, variance []float64, scratch []ComplexDouble) (float64, error)`

**Inputs:** As `Deconvolve`, plus `stdDev` and `variance`.

**Result:** `out`, `variance` and the growth factor.

**Errors:** The errors of `Deconvolve`; errors for `stdDev` or `variance`.

**Example:** see `ExampleConvolveScratchLen` in `go/example_test.go`: `ConvolveScratchLen(1, 1)` gives 7.

## Errors

Each error has a sentinel value and a type. Test the kind with `errors.Is`. Read the fields with `errors.As`.

| Sentinel | Type | Text (as the Rust `Display`) |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `<name>: <reason>` |
| `ErrLength` | `*LengthError` | `<name>: length <found>, expected <expected>` |
| `ErrOverflow` | `*OverflowError` | `<function>: the value does not fit` |
| `ErrWrite` | `*WriteError` | `the writer reported an error` |

## Number types

`DoubleDouble` holds a value as the sum of two `float64` numbers. `ComplexDouble` has two of them: `Re` and `Im`. Lengths are `int`. The arguments `k` and `n` of `Unit` are `uint64`.

## Accuracy

The error bounds are those of the Rust code: 2^-102 for the four operations and 2^-100 for the other functions. The Go tests replay the fixture file `tests/fixtures/values.tsv` with the same limits.

## Release notes

Parts 1 to 5 are done: the numbers, the transforms, the products and unfolding, this document, and the cgo package.

## cgo package

The optional package `xprecfftcgo` calls the Rust code itself through the C library, so a Go user who needs the exact Rust results can have them. It has the names and signatures of the 16 functions of `xprecfft` that have a C function, and it takes the same types.

**Import path:** `ricemath.com/xprec-fft/cgo`

**Build the static library first** (it needs a Rust toolchain and a C compiler, and cgo must be on):

```sh
cargo build --release -p ricemath-xprec-fft-capi
```

The package links `target/release/libricemath_xprec_fft_capi.a`. With `CGO_ENABLED=0` only its package comment is built, so the cross builds of the pure Go package still pass.

**What it gives:** the Rust results through the C library. On the 75 rows of the fixtures the cgo and pure Go results have equal bits. The tests check that both stay within twice the tolerance of the row. Use the `ScratchLen` functions of the cgo package for the scratch lists: the C library needs two more items for each output item. A `LengthError` from this package has the name of the argument and no sizes. The `DoubleDouble` methods and `amplitude_phase_uncertainty` are in the pure Go package only.

**Speed:** one run of `cd go && go test -run '^$' -bench . ./cgo/` on an Intel Xeon E5-2650 v4 gave:

| Benchmark | Go (ns/op) | cgo (ns/op) |
| --- | --- | --- |
| `ConvolveScratchLen` (first good row) | 180.1 | 641.0 |
| `Unit` (first good row) | 2694 | 3930 |

**Which package to choose:** use `xprecfft` by default. It needs no C compiler, no Rust toolchain, and it builds for every target. Each cgo call costs about 400 ns more, and a cgo build does not cross-compile easily. Choose `xprecfftcgo` only when you need the bits of the Rust code.

## Tests

The Go tests replay the fixture file `tests/fixtures/values.tsv`. The Go steps of `tools/gate.sh` run these commands in `go/`:

- `gofumpt -l .` and `goimports -l .` print nothing.
- `go vet ./...`
- `staticcheck ./...`
- `golangci-lint run ./...` with `go/.golangci.yml`
- `go test -race ./...`
- `go build ./...` with `CGO_ENABLED=0` for linux/arm64, darwin/arm64, windows/amd64 and js/wasm
- `go vet ./...` for big-endian linux/s390x

## Help

Read the doc comment of a function: it names the Rust function and its errors. Run `go doc` in `go/` to see it.

## Technical notes

The library makes no allocation of its own: you give the `out` and `scratch` lists. The result is the same on every platform.

---

https://justanyone.com

<!-- user-page -->
