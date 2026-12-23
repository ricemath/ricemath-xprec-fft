package xprecfft

import "math"

// DoubleDouble is the unevaluated sum hi + lo of two float64 values, where lo
// is at most half a unit in the last place of hi. It has about 32 decimal
// digits. This is the Rust DoubleDouble.
//
// Sum, difference, product and quotient have a relative error of at most
// 2^-102 when no part overflows or underflows. A result outside the range of
// float64 has a part that is not finite. Products below about 1e-290 lose digits.
type DoubleDouble struct {
	hi, lo float64
}

// twoSum gives the exact sum of a and b (Knuth).
func twoSum(a, b float64) DoubleDouble {
	hi := a + b
	part := hi - a
	return DoubleDouble{hi: hi, lo: (a - (hi - part)) + (b - part)}
}

// quickTwoSum gives the exact sum when a is not smaller in size than b (Dekker).
func quickTwoSum(a, b float64) DoubleDouble {
	hi := a + b
	return DoubleDouble{hi: hi, lo: b - (hi - a)}
}

// twoProduct gives the exact product.
func twoProduct(a, b float64) DoubleDouble {
	hi := a * b
	return DoubleDouble{hi: hi, lo: math.FMA(a, b, -hi)}
}

// NewDoubleDouble builds the number hi + lo from any two float64 values. It is
// the Rust DoubleDouble::new. The sum is exact (two-sum). It has no error.
func NewDoubleDouble(hi, lo float64) DoubleDouble { return twoSum(hi, lo) }

// FromFloat64 gives the number v + 0. It is the Rust From<f64>.
func FromFloat64(v float64) DoubleDouble { return DoubleDouble{hi: v} }

// Zero gives 0 (the Rust DoubleDouble::ZERO).
func Zero() DoubleDouble { return DoubleDouble{} }

// One gives 1 (the Rust DoubleDouble::ONE).
func One() DoubleDouble { return DoubleDouble{hi: 1} }

// Hi gives the part with the larger size: the float64 nearest to the number.
func (a DoubleDouble) Hi() float64 { return a.hi }

// Lo gives the rest: the digits that the float64 Hi cannot hold.
func (a DoubleDouble) Lo() float64 { return a.lo }

// IsFinite is true when both parts are finite. It finds an overflow in a result.
func (a DoubleDouble) IsFinite() bool {
	return !math.IsInf(a.hi, 0) && !math.IsNaN(a.hi) && !math.IsInf(a.lo, 0) && !math.IsNaN(a.lo)
}

// Neg gives -a (the Rust Neg). It is exact.
func (a DoubleDouble) Neg() DoubleDouble { return DoubleDouble{hi: -a.hi, lo: -a.lo} }

// Add gives a + b (the Rust Add) with a relative error of at most 2^-102.
func (a DoubleDouble) Add(b DoubleDouble) DoubleDouble {
	s := twoSum(a.hi, b.hi)
	t := twoSum(a.lo, b.lo)
	s = quickTwoSum(s.hi, s.lo+t.hi)
	return quickTwoSum(s.hi, s.lo+t.lo)
}

// Sub gives a - b (the Rust Sub) with a relative error of at most 2^-102.
func (a DoubleDouble) Sub(b DoubleDouble) DoubleDouble { return a.Add(b.Neg()) }

// Mul gives a * b (the Rust Mul) with a relative error of at most 2^-102.
func (a DoubleDouble) Mul(b DoubleDouble) DoubleDouble {
	p := twoProduct(a.hi, b.hi)
	cross := float64(a.hi*b.lo) + float64(a.lo*b.hi)
	return quickTwoSum(p.hi, p.lo+cross)
}

// Div gives a / b (the Rust Div) with a relative error of at most 2^-102.
func (a DoubleDouble) Div(b DoubleDouble) DoubleDouble {
	first := a.hi / b.hi
	rest := a.Sub(b.Mul(FromFloat64(first)))
	second := rest.hi / b.hi
	rest = rest.Sub(b.Mul(FromFloat64(second)))
	sum := quickTwoSum(first, second)
	return sum.Add(FromFloat64(rest.hi / b.hi))
}
