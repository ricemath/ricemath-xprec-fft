package xprecfft

import (
	"math"
)

// The products of this file port src/products.rs: the convolution and the
// chirp z-transform in double-double. The convolution pads both inputs to a
// power of 2 and multiplies their spectra. The chirp z-transform uses
// Bluestein's identity j k = (j^2 + k^2 - (k - j)^2) / 2, so it is one
// convolution with a chirp.

// tableSize is the size of the table of unit roots for the phase.
const tableSize uint64 = 1 << 30

// sample gives the value of one input position of a convolution.
type sample func(i int) ComplexDouble

func overflowOf(function string) error { return &OverflowError{Function: function} }

func emptyInput(name string) error {
	return &InvalidInputError{Name: name, Reason: "must not be empty"}
}

// padLen gives the smallest power of 2 that is at least n.
func padLen(n int, function string) (int, error) {
	p := 1
	for p < n {
		if p > math.MaxInt/2 {
			return 0, overflowOf(function)
		}
		p *= 2
	}
	return p, nil
}

// coreScratch gives 3 l + FftScratchLen(l) for the padded length l of n.
func coreScratch(n int, function string) (int, error) {
	l, err := padLen(n, function)
	if err != nil {
		return 0, err
	}
	fft, err := FftScratchLen(l)
	if err != nil || l > (math.MaxInt-fft)/3 {
		return 0, overflowOf(function)
	}
	return 3*l + fft, nil
}

// sumLen gives the sum of the parts minus the tail, or false on an overflow.
func sumLen(tail int, parts ...int) (int, bool) {
	total := 0
	for _, p := range parts {
		if p > math.MaxInt-total {
			return 0, false
		}
		total += p
	}
	return total - tail, true
}

// ConvolveScratchLen gives the length of the scratch list of Convolve for
// inputs of n and m samples (the Rust convolve_scratch_len), in elements of
// ComplexDouble: 3 l + FftScratchLen(l), where l is the power of 2 that is at
// least n + m - 1.
// Errors: InvalidInputError "n" or "m" (0); OverflowError when it does not fit.
func ConvolveScratchLen(n, m int) (int, error) {
	if n == 0 {
		return 0, emptyInput("n")
	}
	if m == 0 {
		return 0, emptyInput("m")
	}
	total, ok := sumLen(1, n, m)
	if !ok {
		return 0, overflowOf("convolve_scratch_len")
	}
	return coreScratch(total, "convolve_scratch_len")
}

// CztScratchLen gives the length of the scratch list of Czt for n samples and
// count outputs (the Rust czt_scratch_len), in elements of ComplexDouble:
// 3 l + FftScratchLen(l), where l is the power of 2 that is at least
// 2 n + count - 2.
// Errors: InvalidInputError "n" or "count" (0); OverflowError when it does not fit.
func CztScratchLen(n, count int) (int, error) {
	if n == 0 {
		return 0, emptyInput("n")
	}
	if count == 0 {
		return 0, emptyInput("count")
	}
	total, ok := sumLen(2, n, count, n)
	if !ok {
		return 0, overflowOf("czt_scratch_len")
	}
	return coreScratch(total, "czt_scratch_len")
}

func checkNeed(need int, scratch []ComplexDouble) error {
	if len(scratch) < need {
		return &LengthError{Name: "scratch", Expected: need, Found: len(scratch)}
	}
	return nil
}

func checkStdReal(name string, stdDev []float64, n int) error {
	if len(stdDev) != 1 && len(stdDev) != n {
		return &LengthError{Name: name, Expected: n, Found: len(stdDev)}
	}
	for _, s := range stdDev {
		if math.IsInf(s, 0) || math.IsNaN(s) || s < 0 {
			return &InvalidInputError{Name: name, Reason: "must be finite and not negative"}
		}
	}
	return nil
}

func stdReal(stdDev []float64, j int) float64 {
	if j < len(stdDev) {
		return stdDev[j]
	}
	if len(stdDev) > 0 {
		return stdDev[0]
	}
	return 0
}

func realAt(s []DoubleDouble, i int) DoubleDouble {
	if i < len(s) {
		return s[i]
	}
	return Zero()
}

// convCore writes the linear convolution of the samples fa (la) and fb (lb)
// to the start of scratch. The padded length l is a power of 2; scratch holds
// the lists pa, tmp and pb of length l, and the rest is for the transforms.
func convCore(la int, fa sample, lb int, fb sample, scratch []ComplexDouble, function string) error {
	l, err := padLen(la+lb-1, function)
	if err != nil || len(scratch) < 3*l {
		return overflowOf(function)
	}
	pa, tmp, pb, rest := scratch[:l], scratch[l:2*l], scratch[2*l:3*l], scratch[3*l:]
	for i := range pa {
		pa[i] = ComplexDouble{}
		if i < la {
			pa[i] = fa(i)
		}
	}
	for i := range pb {
		pb[i] = ComplexDouble{}
		if i < lb {
			pb[i] = fb(i)
		}
	}
	steps := []struct {
		x, out []ComplexDouble
		d      Direction
	}{{pa, tmp, DirectionForward}, {pb, pa, DirectionForward}}
	for _, s := range steps {
		if Fft(s.x, s.d, s.out, rest) != nil {
			return overflowOf(function)
		}
	}
	for i := range pb {
		pb[i] = cmul(tmp[i], pa[i])
	}
	if Fft(pb, DirectionInverse, pa, rest) != nil {
		return overflowOf(function)
	}
	return nil
}

// Convolve writes the linear convolution of a and b to out (the Rust
// convolve): out_k = sum_i a_i b_(k-i), with len(a) + len(b) - 1 values. The
// unit is the product of the units of a and b. The inputs are padded to a
// power of 2 and multiplied in the spectrum. Scratch needs
// ConvolveScratchLen(len(a), len(b)) elements.
// Errors: InvalidInputError "a" or "b" (empty or not finite); LengthError
// "out" (not len(a) + len(b) - 1) or "scratch" (too short); OverflowError.
func Convolve(a, b, out []DoubleDouble, scratch []ComplexDouble) error {
	if err := checkReal("a", a); err != nil {
		return err
	}
	if err := checkReal("b", b); err != nil {
		return err
	}
	need, err := ConvolveScratchLen(len(a), len(b))
	if err != nil {
		return err
	}
	if err := checkLen("out", len(out), len(a)+len(b)-1); err != nil {
		return err
	}
	if err := checkNeed(need, scratch); err != nil {
		return err
	}
	fa := func(i int) ComplexDouble { return realPart(realAt(a, i)) }
	fb := func(i int) ComplexDouble { return realPart(realAt(b, i)) }
	if err := convCore(len(a), fa, len(b), fb, scratch, "convolve"); err != nil {
		return err
	}
	for i := range out {
		out[i] = scratch[i].Re
	}
	return nil
}

func square(v DoubleDouble) DoubleDouble { return v.Mul(v) }

// ConvolveU is Convolve with the variances of the outputs (the Rust
// convolve_u). The errors of the samples are independent, and stdDevA and
// stdDevB are their standard deviations: one value for all samples, or one for
// each. The variance is exact:
// var = conv(sa^2, b^2) + conv(a^2, sb^2) + conv(sa^2, sb^2).
// The unit of variance is the square of the unit of out. The values of out
// have the same bits as those of Convolve.
// Errors: those of Convolve, and LengthError "variance" (not len(out));
// LengthError or InvalidInputError "std_dev_a" or "std_dev_b" (wrong length,
// not finite or negative).
func ConvolveU(a, b []DoubleDouble, stdDevA, stdDevB []float64, out []DoubleDouble, variance []float64, scratch []ComplexDouble) error {
	if err := checkReal("a", a); err != nil {
		return err
	}
	if err := checkReal("b", b); err != nil {
		return err
	}
	need, err := ConvolveScratchLen(len(a), len(b))
	if err != nil {
		return err
	}
	total := len(a) + len(b) - 1
	checks := []error{
		checkLen("out", len(out), total),
		checkLen("variance", len(variance), total),
		checkStdReal("std_dev_a", stdDevA, len(a)),
		checkStdReal("std_dev_b", stdDevB, len(b)),
		checkNeed(need, scratch),
	}
	for _, e := range checks {
		if e != nil {
			return e
		}
	}
	if err := Convolve(a, b, out, scratch); err != nil {
		return err
	}
	sa := func(i int) ComplexDouble { return realPart(square(FromFloat64(stdReal(stdDevA, i)))) }
	sb := func(i int) ComplexDouble { return realPart(square(FromFloat64(stdReal(stdDevB, i)))) }
	b2 := func(i int) ComplexDouble { return realPart(square(realAt(b, i))) }
	a2 := func(i int) ComplexDouble { return realPart(square(realAt(a, i))) }
	for i := range variance {
		variance[i] = 0
	}
	for _, t := range [3][2]sample{{sa, b2}, {a2, sb}, {sa, sb}} {
		if err := convCore(len(a), t[0], len(b), t[1], scratch, "convolve_u"); err != nil {
			return err
		}
		for i := range variance {
			variance[i] += atLeastZero(scratch[i].Re.Hi())
		}
	}
	return nil
}

func twoPi() DoubleDouble {
	return NewDoubleDouble(2*math.Pi, 2.449_293_598_294_706_4e-16)
}

// phaseIndex gives the first 30 bits of r (0 <= r < 1), read exactly.
func phaseIndex(r float64) uint64 {
	var index uint64
	for range 30 {
		r *= 2
		index <<= 1
		if r >= 1 {
			index |= 1
			r--
		}
	}
	return index
}

// expSmall gives e^(i z) for a small z by the Taylor series.
func expSmall(z DoubleDouble) ComplexDouble {
	z2 := z.Mul(z)
	cos, sin := One(), z
	cosTerm, sinTerm := One(), z
	for i := 1; i <= 8; i++ {
		c := float64((2*i - 1) * (2 * i))
		s := float64((2 * i) * (2*i + 1))
		cosTerm = cosTerm.Mul(z2).Neg().Div(FromFloat64(c))
		sinTerm = sinTerm.Mul(z2).Neg().Div(FromFloat64(s))
		cos = cos.Add(cosTerm)
		sin = sin.Add(sinTerm)
	}
	return ComplexDouble{Re: cos, Im: sin}
}

// expi gives e^(2 pi i t), with t reduced modulo 1 cycle in double-double.
func expi(t DoubleDouble) ComplexDouble {
	r := t.Sub(FromFloat64(math.Floor(t.Hi())))
	if r.Hi() < 0 {
		r = r.Add(One())
	}
	if r.Hi() >= 1 {
		r = r.Sub(One())
	}
	index := phaseIndex(r.Hi())
	rest := r.Sub(fromU64(index).Div(fromU64(tableSize)))
	base, err := Unit(index, tableSize)
	if err != nil {
		base = ComplexDouble{}
	}
	return cmul(base, expSmall(rest.Mul(twoPi())))
}

// chirp gives e^(-2 pi i step m^2 / 2).
func chirp(step float64, m int) ComplexDouble {
	d := fromInt(m)
	t := d.Mul(d).Mul(FromFloat64(step * 0.5))
	return expi(t.Neg())
}

// shift gives e^(-2 pi i start j).
func shift(start float64, j int) ComplexDouble {
	return expi(fromInt(j).Mul(FromFloat64(start)).Neg())
}

func absDiff(a, b int) int {
	if a > b {
		return a - b
	}
	return b - a
}

// cztCore writes the transform of the samples fx (n) at count points to the
// start of scratch.
func cztCore(n int, fx sample, start, step float64, count int, scratch []ComplexDouble, function string) error {
	a := func(j int) ComplexDouble { return cmul(fx(j), cmul(shift(start, j), chirp(step, j))) }
	b := func(t int) ComplexDouble { return conj(chirp(step, absDiff(t, n-1))) }
	if err := convCore(n, a, n+count-1, b, scratch, function); err != nil {
		return err
	}
	for k := range count {
		scratch[k] = cmul(chirp(step, k), scratch[k+n-1])
	}
	return nil
}

func finiteArg(name string, v float64) error {
	if math.IsInf(v, 0) || math.IsNaN(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkCzt(xLen int, start, step float64, outLen int, scratch []ComplexDouble) error {
	if err := finiteArg("start", start); err != nil {
		return err
	}
	if err := finiteArg("step", step); err != nil {
		return err
	}
	if outLen == 0 {
		return emptyInput("out")
	}
	need, err := CztScratchLen(xLen, outLen)
	if err != nil {
		return err
	}
	return checkNeed(need, scratch)
}

// Czt writes the chirp z-transform of x to out (the Rust czt):
// out_k = sum_j x_j e^(-2 pi i (start j + step j k)), for k from 0 to
// len(out) - 1. The unit is that of x. The phase step k^2 / 2 is reduced
// modulo 1 cycle in double-double before the cosine and sine. Scratch needs
// CztScratchLen(len(x), len(out)) elements.
// Errors: InvalidInputError "x" (empty or not finite), "start" or "step" (not
// finite), "out" (empty); LengthError "scratch" (too short); OverflowError.
func Czt(x []ComplexDouble, start, step float64, out, scratch []ComplexDouble) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if err := checkCzt(len(x), start, step, len(out), scratch); err != nil {
		return err
	}
	fx := func(j int) ComplexDouble {
		if j < len(x) {
			return x[j]
		}
		return ComplexDouble{}
	}
	if err := cztCore(len(x), fx, start, step, len(out), scratch, "czt"); err != nil {
		return err
	}
	copy(out, scratch)
	return nil
}

// cztVariance gives the sum of the variances of all parts of the samples.
func cztVariance(stdDev [][2]float64, n int) DoubleDouble {
	sum := Zero()
	for j := range n {
		s := stdAt(stdDev, j)
		sum = sum.Add(FromFloat64(s[0]).Mul(FromFloat64(s[0])))
		sum = sum.Add(FromFloat64(s[1]).Mul(FromFloat64(s[1])))
	}
	return sum
}

// CztU is Czt with the variances of the outputs (the Rust czt_u). The errors
// of the samples are independent; stdDev gives the standard deviations of the
// real and the imaginary part: one pair for all samples, or one for each. The
// squares of the kernel are the kernel at twice start and twice step, so the
// variances come from one more chirp z-transform of p - q, where p and q are
// the variances of the real and the imaginary parts. The unit of the variances
// is the square of the unit of out; Cov is the covariance of the real and the
// imaginary part. The values of out have the same bits as those of Czt.
// Errors: those of Czt, LengthError "variance" (not len(out)), and
// LengthError or InvalidInputError "std_dev" (wrong length, not finite or negative).
func CztU(x []ComplexDouble, start, step float64, stdDev [][2]float64, out []ComplexDouble, variance []ComplexVariance, scratch []ComplexDouble) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if err := checkCzt(len(x), start, step, len(out), scratch); err != nil {
		return err
	}
	if err := checkLen("variance", len(variance), len(out)); err != nil {
		return err
	}
	if err := checkStd(stdDev, len(x)); err != nil {
		return err
	}
	if err := Czt(x, start, step, out, scratch); err != nil {
		return err
	}
	n := len(x)
	sum := cztVariance(stdDev, n)
	diff := func(j int) ComplexDouble {
		s := stdAt(stdDev, j)
		return realPart(FromFloat64(s[0]).Mul(FromFloat64(s[0])).Sub(FromFloat64(s[1]).Mul(FromFloat64(s[1]))))
	}
	if err := cztCore(n, diff, 2*start, 2*step, len(out), scratch, "czt_u"); err != nil {
		return err
	}
	half := FromFloat64(0.5)
	for k := range variance {
		p := scratch[k]
		variance[k] = ComplexVariance{
			Re:  atLeastZero(sum.Add(p.Re).Mul(half).Hi()),
			Im:  atLeastZero(sum.Sub(p.Re).Mul(half).Hi()),
			Cov: p.Im.Mul(half).Hi(),
		}
	}
	return nil
}
