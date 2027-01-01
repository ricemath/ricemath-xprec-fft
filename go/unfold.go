package xprecfft

import "math"

// The functions of this file port src/unfold.rs: the circular deconvolution in
// double-double. It divides the spectrum of y by the spectrum of h.

func cdiv(a, b ComplexDouble) ComplexDouble {
	d := b.Re.Mul(b.Re).Add(b.Im.Mul(b.Im))
	return ComplexDouble{
		Re: a.Re.Mul(b.Re).Add(a.Im.Mul(b.Im)).Div(d),
		Im: a.Im.Mul(b.Re).Sub(a.Re.Mul(b.Im)).Div(d),
	}
}

func checkDeconvScratch(n int, scratch []ComplexDouble) error {
	need, err := DeconvolveScratchLen(n)
	if err != nil {
		return err
	}
	return checkNeed(need, scratch)
}

// DeconvolveScratchLen gives the length of the scratch list of Deconvolve and
// DeconvolveU for n samples (the Rust deconvolve_scratch_len), in elements of
// ComplexDouble: 4 n + FftScratchLen(n).
// Errors: InvalidInputError "n" (0); OverflowError when it does not fit.
func DeconvolveScratchLen(n int) (int, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "must not be 0"}
	}
	fft, err := FftScratchLen(n)
	if err != nil || n > (math.MaxInt-fft)/4 {
		return 0, overflowOf("deconvolve_scratch_len")
	}
	return 4*n + fft, nil
}

// deconvParts splits the scratch into 4 lists of length n and the rest.
func deconvParts(scratch []ComplexDouble, n int) (a, b, c, d, rest []ComplexDouble, err error) {
	if len(scratch) < 4*n {
		return nil, nil, nil, nil, nil, overflowOf("deconvolve")
	}
	return scratch[:n], scratch[n : 2*n], scratch[2*n : 3*n], scratch[3*n : 4*n], scratch[4*n:], nil
}

// spectrumMagnitude forms the squared norm from exact product pairs. The low
// parts are added before the high parts, in the same order as the Rust norm.
// Power-of-two scaling keeps the products in range without changing their bits.
func spectrumMagnitude(x, y float64) float64 {
	x, y = math.Abs(x), math.Abs(y)
	if x < y {
		x, y = y, x
	}
	if y == 0 || math.IsInf(x, 1) {
		return x
	}
	_, exponent := math.Frexp(x)
	_, smaller := math.Frexp(y)
	if exponent-smaller > 64 {
		return x + y
	}
	x, y = math.Ldexp(x, -exponent), math.Ldexp(y, -exponent)
	xx, yy := twoProduct(x, x), twoProduct(y, y)
	return math.Ldexp(math.Sqrt(((yy.lo+xx.lo)+yy.hi)+xx.hi), exponent)
}

// spectrumSizes gives the largest and the smallest size of the spectrum, or
// an error when a size is exactly 0.
func spectrumSizes(spectrum []ComplexDouble) (big, small float64, err error) {
	big, small = 0, math.Inf(1)
	for _, s := range spectrum {
		size := spectrumMagnitude(s.Re.Hi(), s.Im.Hi())
		if size == 0 {
			return 0, 0, &InvalidInputError{Name: "h", Reason: "has an exact zero in its spectrum"}
		}
		big = math.Max(big, size)
		small = math.Min(small, size)
	}
	return big, small, nil
}

// deconvCore writes x to the start of scratch and the spectrum of h to its
// third list. It gives the condition factor.
func deconvCore(y, h []DoubleDouble, scratch []ComplexDouble) (float64, error) {
	n := len(y)
	a, b, c, _, rest, err := deconvParts(scratch, n)
	if err != nil {
		return 0, err
	}
	for i, v := range y {
		a[i] = realPart(v)
	}
	if Fft(a, DirectionForward, b, rest) != nil {
		return 0, overflowOf("deconvolve")
	}
	for i, v := range h {
		a[i] = realPart(v)
	}
	if Fft(a, DirectionForward, c, rest) != nil {
		return 0, overflowOf("deconvolve")
	}
	big, small, err := spectrumSizes(c)
	if err != nil {
		return 0, err
	}
	for i := range b {
		b[i] = cdiv(b[i], c[i])
	}
	if Fft(b, DirectionInverse, a, rest) != nil {
		return 0, overflowOf("deconvolve")
	}
	for _, v := range a {
		if !v.Re.IsFinite() {
			return 0, overflowOf("deconvolve")
		}
	}
	return big / small, nil
}

// Deconvolve finds x with h * x = y, where * is the circular convolution (the
// Rust deconvolve). It divides the spectrum of y by the spectrum of h and
// writes x to out. The unit of x is the unit of y divided by the unit of h.
// It gives the factor by which the uncertainty of the data grows: the largest
// over the smallest spectral size of h. Scratch needs
// DeconvolveScratchLen(len(y)) elements.
// Errors: InvalidInputError "y" or "h" (empty or not finite; "h" also when its
// spectrum has an exact zero); LengthError "h" (not len(y)), "out" (not
// len(y)) or "scratch" (too short); OverflowError.
func Deconvolve(y, h, out []DoubleDouble, scratch []ComplexDouble) (float64, error) {
	if err := checkReal("y", y); err != nil {
		return 0, err
	}
	if err := checkReal("h", h); err != nil {
		return 0, err
	}
	if err := checkLen("h", len(h), len(y)); err != nil {
		return 0, err
	}
	if err := checkLen("out", len(out), len(y)); err != nil {
		return 0, err
	}
	if err := checkDeconvScratch(len(y), scratch); err != nil {
		return 0, err
	}
	factor, err := deconvCore(y, h, scratch)
	if err != nil {
		return 0, err
	}
	for i := range out {
		out[i] = scratch[i].Re
	}
	return factor, nil
}

func stdVariance(stdDev []float64, j int) ComplexDouble {
	s := FromFloat64(stdReal(stdDev, j))
	return realPart(s.Mul(s))
}

// DeconvolveU is Deconvolve with the variances of x (the Rust deconvolve_u).
// The map from y to x is linear, with the circular kernel g, the inverse
// transform of 1 / H. The errors of the samples are independent, so the
// variance of x is the circular convolution of g^2 with the variances of y.
// stdDev gives the standard deviations of y: one value for all samples, or one
// for each. The data h has no uncertainty. The unit of variance is the square
// of the unit of x. The values of out have the same bits as those of Deconvolve.
// Errors: those of Deconvolve, LengthError "variance" (not len(y)), and
// LengthError or InvalidInputError "std_dev" (wrong length, not finite or negative).
func DeconvolveU(y, h []DoubleDouble, stdDev []float64, out []DoubleDouble, variance []float64, scratch []ComplexDouble) (float64, error) {
	checks := []error{
		checkReal("y", y),
		checkReal("h", h),
		checkLen("h", len(h), len(y)),
		checkLen("out", len(out), len(y)),
		checkLen("variance", len(variance), len(y)),
		checkStdReal("std_dev", stdDev, len(y)),
		checkDeconvScratch(len(y), scratch),
	}
	for _, e := range checks {
		if e != nil {
			return 0, e
		}
	}
	factor, err := Deconvolve(y, h, out, scratch)
	if err != nil {
		return 0, err
	}
	if err := deconvVariance(y, stdDev, variance, scratch); err != nil {
		return 0, err
	}
	return factor, nil
}

// deconvVariance finishes DeconvolveU: the third list of the scratch still
// holds the spectrum of h.
func deconvVariance(y []DoubleDouble, stdDev, variance []float64, scratch []ComplexDouble) error {
	fail := overflowOf("deconvolve_u")
	a, b, c, d, rest, err := deconvParts(scratch, len(y))
	if err != nil {
		return err
	}
	for i, s := range c {
		b[i] = cdiv(realPart(One()), s)
	}
	if Fft(b, DirectionInverse, d, rest) != nil {
		return fail
	}
	for i, g := range d {
		a[i] = realPart(g.Re.Mul(g.Re))
	}
	for j := range b {
		b[j] = stdVariance(stdDev, j)
	}
	if Fft(a, DirectionForward, c, rest) != nil || Fft(b, DirectionForward, d, rest) != nil {
		return fail
	}
	for i := range c {
		c[i] = cmul(c[i], d[i])
	}
	if Fft(c, DirectionInverse, a, rest) != nil {
		return fail
	}
	for i := range variance {
		v := atLeastZero(a[i].Re.Hi())
		if math.IsInf(v, 0) {
			return fail
		}
		variance[i] = v
	}
	return nil
}
