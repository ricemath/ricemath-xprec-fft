//go:build cgo

package xprecfftcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_xprec_fft_capi.a -ldl -lpthread -lm
#include "ricemath_xprec_fft.h"
*/
import "C"

import (
	"fmt"
	"math"
	"unsafe"

	xp "github.com/ricemath/ricemath-xprec-fft/go"
)

type (
	cDouble   = C.rm_xprecfft_double
	cComplex  = C.rm_xprecfft_complex
	cVariance = C.rm_xprecfft_variance
	cStdDev   = C.rm_xprecfft_std_dev
	cDetail   = C.rm_xprecfft_detail
)

// The Go types have the layout of the C types: the lists are passed without a
// copy. A difference in size stops the build (an array with a negative length).
var (
	_ [unsafe.Sizeof(xp.DoubleDouble{}) - unsafe.Sizeof(cDouble{})]struct{}
	_ [unsafe.Sizeof(cDouble{}) - unsafe.Sizeof(xp.DoubleDouble{})]struct{}
	_ [unsafe.Sizeof(xp.ComplexDouble{}) - unsafe.Sizeof(cComplex{})]struct{}
	_ [unsafe.Sizeof(cComplex{}) - unsafe.Sizeof(xp.ComplexDouble{})]struct{}
	_ [unsafe.Sizeof(xp.ComplexVariance{}) - unsafe.Sizeof(cVariance{})]struct{}
	_ [unsafe.Sizeof(cVariance{}) - unsafe.Sizeof(xp.ComplexVariance{})]struct{}
	_ [unsafe.Sizeof([2]float64{}) - unsafe.Sizeof(cStdDev{})]struct{}
	_ [unsafe.Sizeof(cStdDev{}) - unsafe.Sizeof([2]float64{})]struct{}
)

// InternalError is the C status 5: an internal error or a caught Rust panic.
type InternalError struct {
	Name, Reason string
}

// Error gives the name and the reason of the C error record.
func (e *InternalError) Error() string {
	return fmt.Sprintf("internal error: %s: %s", e.Name, e.Reason)
}

// text gives the zero terminated string of a field of the error record.
func text(field []C.uint8_t) string {
	buf := make([]byte, 0, len(field))
	for _, c := range field {
		if c == 0 {
			break
		}
		buf = append(buf, byte(c))
	}
	return string(buf)
}

// statusError maps a C status and its error record to the error of package xprecfft.
func statusError(status C.int32_t, d *cDetail) error {
	name, reason := text(d.name[:]), text(d.reason[:])
	switch status {
	case C.RM_XPRECFFT_SUCCESS:
		return nil
	case C.RM_XPRECFFT_INVALID_INPUT:
		return &xp.InvalidInputError{Name: name, Reason: reason}
	case C.RM_XPRECFFT_LENGTH:
		return &xp.LengthError{Name: name}
	case C.RM_XPRECFFT_OVERFLOW:
		return &xp.OverflowError{Function: name}
	case C.RM_XPRECFFT_NULL_POINTER:
		return &xp.InvalidInputError{Name: name, Reason: "null pointer"}
	}
	return &InternalError{Name: name, Reason: reason}
}

// call runs one C function with a fresh error record and maps its status.
func call(f func(d *cDetail) C.int32_t) error {
	var d cDetail
	return statusError(f(&d), &d)
}

// cp gives the C pointer of a list, or nil for an empty list (C allows nil only for length 0).
func cp[T any, C any](s []T) *C {
	if len(s) == 0 {
		return nil
	}
	return (*C)(unsafe.Pointer(&s[0])) //nolint:gosec // the Go and C layouts are equal (checked at build time)
}

// cn gives the length of a list as a C size.
func cn[T any](s []T) C.size_t { return C.size_t(len(s)) }

// size gives a Go size as a C size; a negative size becomes 0, which C rejects.
func size(n int) C.size_t {
	if n < 0 {
		return 0
	}
	return C.size_t(n)
}

// dir gives the C direction: -1 forward, +1 inverse.
func dir(d xp.Direction) C.int32_t {
	if d == xp.DirectionInverse {
		return 1
	}
	return -1
}

// length runs a scratch length function of C and gives the result as an int.
func length(f func(out *C.size_t, d *cDetail) C.int32_t, function string) (int, error) {
	var out C.size_t
	if err := call(func(d *cDetail) C.int32_t { return f(&out, d) }); err != nil {
		return 0, err
	}
	if uint64(out) > math.MaxInt {
		return 0, &xp.OverflowError{Function: function}
	}
	return int(out), nil
}

// Unit gives cos and sin of 2 pi k / n (the Rust unit).
func Unit(k, n uint64) (xp.ComplexDouble, error) {
	var out cComplex
	err := call(func(d *cDetail) C.int32_t { return C.rm_xprecfft_unit(C.uint64_t(k), C.uint64_t(n), &out, d) })
	return *(*xp.ComplexDouble)(unsafe.Pointer(&out)), err //nolint:gosec // equal layouts
}

// FftScratchLen gives the scratch length of Fft, Rfft and Irfft for n samples (the Rust fft_scratch_len, with the C items).
func FftScratchLen(n int) (int, error) {
	return length(func(o *C.size_t, d *cDetail) C.int32_t { return C.rm_xprecfft_fft_scratch_len(size(n), o, d) }, "fft_scratch_len")
}

// ConvolveScratchLen gives the scratch length of Convolve (the Rust convolve_scratch_len, with the C items).
func ConvolveScratchLen(n, m int) (int, error) {
	return length(func(o *C.size_t, d *cDetail) C.int32_t {
		return C.rm_xprecfft_convolve_scratch_len(size(n), size(m), o, d)
	}, "convolve_scratch_len")
}

// CztScratchLen gives the scratch length of Czt (the Rust czt_scratch_len, with the C items).
func CztScratchLen(n, count int) (int, error) {
	return length(func(o *C.size_t, d *cDetail) C.int32_t {
		return C.rm_xprecfft_czt_scratch_len(size(n), size(count), o, d)
	}, "czt_scratch_len")
}

// DeconvolveScratchLen gives the scratch length of Deconvolve (the Rust deconvolve_scratch_len, with the C items).
func DeconvolveScratchLen(n int) (int, error) {
	return length(func(o *C.size_t, d *cDetail) C.int32_t { return C.rm_xprecfft_deconvolve_scratch_len(size(n), o, d) }, "deconvolve_scratch_len")
}

// Fft is the Rust fft.
func Fft(x []xp.ComplexDouble, direction xp.Direction, out, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_fft(cp[xp.ComplexDouble, cComplex](x), cn(x), dir(direction),
			cp[xp.ComplexDouble, cComplex](out), cn(out), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// Rfft is the Rust rfft.
func Rfft(x []xp.DoubleDouble, out, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_rfft(cp[xp.DoubleDouble, cDouble](x), cn(x),
			cp[xp.ComplexDouble, cComplex](out), cn(out), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// Irfft is the Rust irfft.
func Irfft(x []xp.ComplexDouble, out []xp.DoubleDouble, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_irfft(cp[xp.ComplexDouble, cComplex](x), cn(x),
			cp[xp.DoubleDouble, cDouble](out), cn(out), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// FftU is the Rust fft_u.
func FftU(x []xp.ComplexDouble, direction xp.Direction, stdDev [][2]float64, out []xp.ComplexDouble, variance []xp.ComplexVariance, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_fft_u(cp[xp.ComplexDouble, cComplex](x), cn(x), dir(direction),
			cp[[2]float64, cStdDev](stdDev), cn(stdDev), cp[xp.ComplexDouble, cComplex](out), cn(out),
			cp[xp.ComplexVariance, cVariance](variance), cn(variance), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// RfftU is the Rust rfft_u.
func RfftU(x []xp.DoubleDouble, stdDev [][2]float64, out []xp.ComplexDouble, variance []xp.ComplexVariance, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_rfft_u(cp[xp.DoubleDouble, cDouble](x), cn(x),
			cp[[2]float64, cStdDev](stdDev), cn(stdDev), cp[xp.ComplexDouble, cComplex](out), cn(out),
			cp[xp.ComplexVariance, cVariance](variance), cn(variance), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// Convolve is the Rust convolve.
func Convolve(a, b, out []xp.DoubleDouble, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_convolve(cp[xp.DoubleDouble, cDouble](a), cn(a), cp[xp.DoubleDouble, cDouble](b), cn(b),
			cp[xp.DoubleDouble, cDouble](out), cn(out), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// ConvolveU is the Rust convolve_u.
func ConvolveU(a, b []xp.DoubleDouble, stdDevA, stdDevB []float64, out []xp.DoubleDouble, variance []float64, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_convolve_u(cp[xp.DoubleDouble, cDouble](a), cn(a), cp[xp.DoubleDouble, cDouble](b), cn(b),
			cp[float64, C.double](stdDevA), cn(stdDevA), cp[float64, C.double](stdDevB), cn(stdDevB),
			cp[xp.DoubleDouble, cDouble](out), cn(out), cp[float64, C.double](variance), cn(variance),
			cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// Czt is the Rust czt.
func Czt(x []xp.ComplexDouble, start, step float64, out, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_czt(cp[xp.ComplexDouble, cComplex](x), cn(x), C.double(start), C.double(step),
			cp[xp.ComplexDouble, cComplex](out), cn(out), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// CztU is the Rust czt_u.
func CztU(x []xp.ComplexDouble, start, step float64, stdDev [][2]float64, out []xp.ComplexDouble, variance []xp.ComplexVariance, scratch []xp.ComplexDouble) error {
	return call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_czt_u(cp[xp.ComplexDouble, cComplex](x), cn(x), C.double(start), C.double(step),
			cp[[2]float64, cStdDev](stdDev), cn(stdDev), cp[xp.ComplexDouble, cComplex](out), cn(out),
			cp[xp.ComplexVariance, cVariance](variance), cn(variance), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), d)
	})
}

// Deconvolve is the Rust deconvolve. It gives the factor: the largest over the smallest spectral magnitude of h.
func Deconvolve(y, h, out []xp.DoubleDouble, scratch []xp.ComplexDouble) (float64, error) {
	var factor C.double
	err := call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_deconvolve(cp[xp.DoubleDouble, cDouble](y), cn(y), cp[xp.DoubleDouble, cDouble](h), cn(h),
			cp[xp.DoubleDouble, cDouble](out), cn(out), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), &factor, d)
	})
	return float64(factor), err
}

// DeconvolveU is the Rust deconvolve_u.
func DeconvolveU(y, h []xp.DoubleDouble, stdDev []float64, out []xp.DoubleDouble, variance []float64, scratch []xp.ComplexDouble) (float64, error) {
	var factor C.double
	err := call(func(d *cDetail) C.int32_t {
		return C.rm_xprecfft_deconvolve_u(cp[xp.DoubleDouble, cDouble](y), cn(y), cp[xp.DoubleDouble, cDouble](h), cn(h),
			cp[float64, C.double](stdDev), cn(stdDev), cp[xp.DoubleDouble, cDouble](out), cn(out),
			cp[float64, C.double](variance), cn(variance), cp[xp.ComplexDouble, cComplex](scratch), cn(scratch), &factor, d)
	})
	return float64(factor), err
}
