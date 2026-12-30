package xprecfft

import (
	"math"
	"math/bits"
)

// Direction is the sign of the exponent of a transform.
type Direction int

const (
	// DirectionForward is y_k = sum_j x_j e^(-2 pi i j k / n).
	DirectionForward Direction = iota
	// DirectionInverse has the sign + and the factor 1 / n.
	DirectionInverse
)

// String gives "Forward" or "Inverse".
func (d Direction) String() string {
	if d == DirectionInverse {
		return "Inverse"
	}
	return "Forward"
}

// ComplexVariance is the variance of the real part Re, the variance of the
// imaginary part Im and their covariance Cov, in the unit of the square of the sample.
type ComplexVariance struct {
	Re, Im, Cov float64
}

func cadd(a, b ComplexDouble) ComplexDouble {
	return ComplexDouble{Re: a.Re.Add(b.Re), Im: a.Im.Add(b.Im)}
}

func cmul(a, b ComplexDouble) ComplexDouble {
	return ComplexDouble{
		Re: a.Re.Mul(b.Re).Sub(a.Im.Mul(b.Im)),
		Im: a.Re.Mul(b.Im).Add(a.Im.Mul(b.Re)),
	}
}

func conj(a ComplexDouble) ComplexDouble { return ComplexDouble{Re: a.Re, Im: a.Im.Neg()} }

func realPart(v DoubleDouble) ComplexDouble { return ComplexDouble{Re: v} }

func fromInt(v int) DoubleDouble {
	if v < 0 {
		return fromU64(0)
	}
	return fromU64(uint64(v))
}

func isSmooth(n int) bool {
	for _, r := range [3]int{2, 3, 5} {
		for n%r == 0 {
			n /= r
		}
	}
	return n == 1
}

// mulInt gives a * b, or false when it does not fit.
func mulInt(a, b int) (int, bool) {
	if a <= 0 || b <= 0 {
		return 0, a == 0 || b == 0
	}
	if a > math.MaxInt/b {
		return 0, false
	}
	return a * b, true
}

// bluesteinSize gives the power of 2 that is at least 2 n - 1, or false.
func bluesteinSize(n int) (int, bool) {
	m, ok := mulInt(n, 2)
	if !ok {
		return 0, false
	}
	m--
	if m <= 1 {
		return 1, true
	}
	l := bits.Len(uint(m - 1))
	if l >= bits.UintSize-1 {
		return 0, false
	}
	return 1 << l, true
}

func baseLen(n int) (int, bool) {
	if isSmooth(n) {
		return mulInt(n, 2)
	}
	m, ok := bluesteinSize(n)
	if !ok {
		return 0, false
	}
	return mulInt(m, 4)
}

// FftScratchLen gives the length of the scratch list that the transforms need
// for n samples (the Rust fft_scratch_len), in elements of ComplexDouble.
// Error: OverflowError when the length does not fit.
func FftScratchLen(n int) (int, error) {
	if n == 0 {
		return 0, nil
	}
	overflow := &OverflowError{Function: "fft_scratch_len"}
	base, ok := baseLen(n)
	if !ok {
		return 0, overflow
	}
	twice, ok := mulInt(n, 2)
	if !ok || base > math.MaxInt-twice {
		return 0, overflow
	}
	return base + twice, nil
}

// stockham runs the Stockham transform of data in place with the table tw.
func stockham(data, work, tw []ComplexDouble, inverse bool) {
	big := len(data)
	at := func(k int) ComplexDouble {
		k %= big
		if inverse {
			return tw[k]
		}
		return tw[(big-k)%big]
	}
	n, s, inData := big, 1, true
	for n > 1 {
		r := radix(n)
		src, dst := data, work
		if !inData {
			src, dst = work, data
		}
		stockhamStep(src, dst, at, big, n, s, r)
		n, s, inData = n/r, s*r, !inData
	}
	if !inData {
		copy(data, work)
	}
}

func radix(n int) int {
	for _, r := range [3]int{5, 3, 2} {
		if n%r == 0 {
			return r
		}
	}
	return min(n, 5)
}

func stockhamStep(src, dst []ComplexDouble, at func(int) ComplexDouble, big, n, s, r int) {
	m := n / r
	for p := range m {
		for q := range s {
			var v [5]ComplexDouble
			for i := range r {
				v[i] = src[q+s*(p+m*i)]
			}
			for j := range r {
				var acc ComplexDouble
				for i := range r {
					acc = cadd(acc, cmul(v[i], at(big/r*(i*j%r))))
				}
				dst[q+s*(r*p+j)] = cmul(acc, at(big/n*p*j))
			}
		}
	}
}

// mulMod gives k * k mod m without overflow.
func mulMod(k, m uint64) uint64 {
	hi, lo := bits.Mul64(k, k)
	_, rem := bits.Div64(hi%m, lo, m)
	return rem
}

// transform writes the transform of x to out. It needs the scratch of FftScratchLen.
func transform(x []ComplexDouble, inverse bool, out, scratch []ComplexDouble) {
	n := len(x)
	if isSmooth(n) {
		copy(out, x)
		work, tw := scratch[:n], scratch[n:2*n]
		fillRoots(tw)
		stockham(out, work, tw, inverse)
		return
	}
	bluestein(x, inverse, out, scratch)
}

func bluestein(x []ComplexDouble, inverse bool, out, scratch []ComplexDouble) {
	n := len(x)
	m, _ := bluesteinSize(n)
	a, b, work, tw := scratch[:m], scratch[m:2*m], scratch[2*m:3*m], scratch[3*m:4*m]
	fillRoots(tw)
	n2 := 2 * uint64(n)
	for k := range out {
		c, _ := Unit(mulMod(uint64(k), n2), n2)
		if inverse {
			out[k] = c
		} else {
			out[k] = conj(c)
		}
	}
	clear(a)
	clear(b)
	for j, xj := range x {
		a[j] = cmul(xj, out[j])
		b[j] = conj(out[j])
		if j > 0 {
			b[m-j] = conj(out[j])
		}
	}
	stockham(a, work, tw, false)
	stockham(b, work, tw, false)
	for i := range a {
		a[i] = cmul(a[i], b[i])
	}
	stockham(a, work, tw, true)
	scale := One().Div(fromInt(m))
	for k := range out {
		v := cmul(a[k], out[k])
		out[k] = ComplexDouble{Re: v.Re.Mul(scale), Im: v.Im.Mul(scale)}
	}
}

func checkLen(name string, found, expected int) error {
	if found == expected {
		return nil
	}
	return &LengthError{Name: name, Expected: expected, Found: found}
}

func checkScratch(n int, scratch []ComplexDouble) error {
	need, err := FftScratchLen(n)
	if err != nil {
		return err
	}
	if len(scratch) < need {
		return &LengthError{Name: "scratch", Expected: need, Found: len(scratch)}
	}
	return nil
}

func checkFinite(name string, x []ComplexDouble) error {
	if len(x) == 0 {
		return &InvalidInputError{Name: name, Reason: "must not be empty"}
	}
	for _, v := range x {
		if !v.Re.IsFinite() || !v.Im.IsFinite() {
			return &InvalidInputError{Name: name, Reason: "must be finite"}
		}
	}
	return nil
}

func checkReal(name string, x []DoubleDouble) error {
	if len(x) == 0 {
		return &InvalidInputError{Name: name, Reason: "must not be empty"}
	}
	for _, v := range x {
		if !v.IsFinite() {
			return &InvalidInputError{Name: name, Reason: "must be finite"}
		}
	}
	return nil
}

func scaleAll(out []ComplexDouble, n int) {
	f := One().Div(fromInt(n))
	for i, v := range out {
		out[i] = ComplexDouble{Re: v.Re.Mul(f), Im: v.Im.Mul(f)}
	}
}

// Fft writes the transform of x to out (the Rust fft). The forward transform is
// y_k = sum_j x_j e^(-2 pi i j k / n). The inverse has the sign + and the
// factor 1 / n. The unit is that of x. Scratch needs FftScratchLen(len(x)) elements.
// Errors: InvalidInputError "x" (empty or not finite); LengthError "out" (not
// len(x)) or "scratch" (too short); OverflowError.
func Fft(x []ComplexDouble, direction Direction, out, scratch []ComplexDouble) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if err := checkLen("out", len(out), len(x)); err != nil {
		return err
	}
	if err := checkScratch(len(x), scratch); err != nil {
		return err
	}
	inverse := direction == DirectionInverse
	transform(x, inverse, out, scratch)
	if inverse {
		scaleAll(out, len(x))
	}
	return nil
}

func realSpectrum(x []DoubleDouble, out, scratch []ComplexDouble) error {
	n := len(x)
	input, full, rest := scratch[:n], scratch[n:2*n], scratch[2*n:]
	for i, v := range x {
		input[i] = realPart(v)
	}
	transform(input, false, full, rest)
	for _, v := range full {
		if !v.Re.IsFinite() || !v.Im.IsFinite() {
			return overflowOf("rfft")
		}
	}
	copy(out, full)
	return nil
}

// Rfft writes the first len(x)/2+1 entries of the forward transform of the real
// list x to out (the Rust rfft). The unit is that of x.
// Errors: InvalidInputError "x" (empty or not finite); LengthError "out" (not
// len(x)/2+1) or "scratch" (too short); OverflowError.
func Rfft(x []DoubleDouble, out, scratch []ComplexDouble) error {
	if err := checkReal("x", x); err != nil {
		return err
	}
	n := len(x)
	if err := checkLen("out", len(out), n/2+1); err != nil {
		return err
	}
	if err := checkScratch(n, scratch); err != nil {
		return err
	}
	return realSpectrum(x, out, scratch)
}

// Irfft writes the real list of length len(out) whose Rfft is x (the Rust
// irfft), with the factor 1 / n. The unit is that of x.
// Errors: InvalidInputError "out" (empty) or "x" (not finite); LengthError "x"
// (not len(out)/2+1) or "scratch" (too short); OverflowError.
func Irfft(x []ComplexDouble, out []DoubleDouble, scratch []ComplexDouble) error {
	n := len(out)
	if n == 0 {
		return &InvalidInputError{Name: "out", Reason: "must not be empty"}
	}
	if err := checkLen("x", len(x), n/2+1); err != nil {
		return err
	}
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if err := checkScratch(n, scratch); err != nil {
		return err
	}
	input, full, rest := scratch[:n], scratch[n:2*n], scratch[2*n:]
	for k := range n {
		var v ComplexDouble
		if k <= n/2 {
			v = x[k]
		} else {
			v = conj(x[n-k])
		}
		if k == 0 || 2*k == n {
			v = realPart(v.Re)
		}
		input[k] = v
	}
	transform(input, true, full, rest)
	f := One().Div(fromInt(n))
	for i := range out {
		out[i] = full[i].Re.Mul(f)
		if !out[i].IsFinite() {
			return overflowOf("irfft")
		}
	}
	return nil
}

func checkStd(stdDev [][2]float64, n int) error {
	if len(stdDev) != 1 && len(stdDev) != n {
		return &LengthError{Name: "std_dev", Expected: n, Found: len(stdDev)}
	}
	for _, p := range stdDev {
		for _, s := range p {
			if math.IsInf(s, 0) || math.IsNaN(s) || s < 0 {
				return &InvalidInputError{Name: "std_dev", Reason: "must be finite and not negative"}
			}
		}
	}
	return nil
}

func stdAt(stdDev [][2]float64, j int) [2]float64 {
	if j < len(stdDev) {
		return stdDev[j]
	}
	return stdDev[0]
}

// atLeastZero is the Rust f64::max(v, 0.0): a NaN gives 0.
func atLeastZero(v float64) float64 {
	if v > 0 {
		return v
	}
	return 0
}

// variances writes the variances of the outputs of a transform of length n.
func variances(stdDev [][2]float64, n int, realOnly, inverse bool, out []ComplexVariance, scratch []ComplexDouble) error {
	diff, spec, rest := scratch[:n], scratch[n:2*n], scratch[2*n:]
	sum := Zero()
	for j := range diff {
		sd := stdAt(stdDev, j)
		p := FromFloat64(sd[0]).Mul(FromFloat64(sd[0]))
		q := Zero()
		if !realOnly {
			q = FromFloat64(sd[1]).Mul(FromFloat64(sd[1]))
		}
		sum = sum.Add(p).Add(q)
		diff[j] = realPart(p.Sub(q))
	}
	transform(diff, inverse, spec, rest)
	half := FromFloat64(0.5)
	norm := One()
	if inverse {
		norm = One().Div(fromInt(n).Mul(fromInt(n)))
	}
	f := func(v DoubleDouble) float64 { return atLeastZero(v.Mul(half).Mul(norm).Hi()) }
	for k := range out {
		pk := spec[2*k%n]
		out[k] = ComplexVariance{
			Re:  f(sum.Add(pk.Re)),
			Im:  f(sum.Sub(pk.Re)),
			Cov: pk.Im.Mul(half).Mul(norm).Hi(),
		}
		v := out[k]
		if math.IsInf(v.Re, 0) || math.IsNaN(v.Re) || math.IsInf(v.Im, 0) || math.IsNaN(v.Im) || math.IsInf(v.Cov, 0) || math.IsNaN(v.Cov) {
			return overflowOf("variances")
		}
	}
	return nil
}

// FftU is Fft with the variances of the outputs (the Rust fft_u). The errors of
// the samples are independent; stdDev has one entry [re, im] for all samples or
// one for each sample, in the unit of x. The variance unit is the square of that.
// Errors: those of Fft, plus LengthError "variance" (not len(x)) and
// LengthError or InvalidInputError "std_dev" (wrong length, negative or not finite).
func FftU(x []ComplexDouble, direction Direction, stdDev [][2]float64, out []ComplexDouble, variance []ComplexVariance, scratch []ComplexDouble) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if err := checkLen("out", len(out), len(x)); err != nil {
		return err
	}
	if err := checkLen("variance", len(variance), len(x)); err != nil {
		return err
	}
	if err := checkStd(stdDev, len(x)); err != nil {
		return err
	}
	if err := checkScratch(len(x), scratch); err != nil {
		return err
	}
	if err := Fft(x, direction, out, scratch); err != nil {
		return err
	}
	return variances(stdDev, len(x), false, direction == DirectionInverse, variance, scratch)
}

// RfftU is Rfft with the variances of the outputs (the Rust rfft_u). The
// samples are real, so only stdDev[j][0] is used; the units are those of FftU.
// Errors: those of Rfft, plus LengthError "variance" (not len(x)/2+1) and
// LengthError or InvalidInputError "std_dev".
func RfftU(x []DoubleDouble, stdDev [][2]float64, out []ComplexDouble, variance []ComplexVariance, scratch []ComplexDouble) error {
	if err := checkReal("x", x); err != nil {
		return err
	}
	n := len(x)
	if err := checkLen("out", len(out), n/2+1); err != nil {
		return err
	}
	if err := checkLen("variance", len(variance), n/2+1); err != nil {
		return err
	}
	if err := checkStd(stdDev, n); err != nil {
		return err
	}
	if err := checkScratch(n, scratch); err != nil {
		return err
	}
	if err := realSpectrum(x, out, scratch); err != nil {
		return err
	}
	return variances(stdDev, n, true, false, variance, scratch)
}
