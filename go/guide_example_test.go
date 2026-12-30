package xprecfft_test

import (
	"fmt"
	"math"

	xprecfft "ricemath.com/xprec-fft"
)

func ExampleRfftU_guide() {
	x := []xprecfft.DoubleDouble{xprecfft.One(), xprecfft.One(), xprecfft.One(), xprecfft.One()}
	n, _ := xprecfft.FftScratchLen(len(x))
	scratch := make([]xprecfft.ComplexDouble, n)
	out := make([]xprecfft.ComplexDouble, 3)
	_ = xprecfft.Rfft(x, out, scratch)
	fmt.Printf("plain: sum = %g\n", out[0].Re.Hi())
	variance := make([]xprecfft.ComplexVariance, 3)
	_ = xprecfft.RfftU(x, [][2]float64{{0.5, 0}}, out, variance, scratch)
	fmt.Printf("uncertain: sum = %g std_dev = %g\n", out[0].Re.Hi(), math.Sqrt(variance[0].Re))
	_ = xprecfft.RfftU(x, [][2]float64{{0, 0}}, out, variance, scratch)
	fmt.Printf("exact: std_dev = %g\n", math.Sqrt(variance[0].Re))
	err := xprecfft.RfftU(x, [][2]float64{{-1, 0}}, out, variance, scratch)
	fmt.Printf("bad std_dev: %v\n", err)
	// Output:
	// plain: sum = 4
	// uncertain: sum = 4 std_dev = 1
	// exact: std_dev = 0
	// bad std_dev: std_dev: must be finite and not negative
}
