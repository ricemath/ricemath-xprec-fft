package xprecfft

import (
	"math"
	"math/bits"
)

const (
	pi4Hi = math.Pi / 4           // the high part of pi / 4
	pi4Lo = 3.061616997868383e-17 // the low part of pi / 4
	terms = 16                    // the number of terms of the Taylor series
)

// ComplexDouble is a complex number with double-double parts. It is the Rust
// ComplexDouble.
type ComplexDouble struct {
	Re, Im DoubleDouble
}

// fromU64 gives the exact double-double of an integer.
func fromU64(v uint64) DoubleDouble {
	high := FromFloat64(float64(uint32(v >> 32))).Mul(FromFloat64(4294967296.0))
	return high.Add(FromFloat64(float64(uint32(v & 0xffffffff))))
}

// taylor gives the cosine and the sine of x, for x from 0 to pi / 4, by the
// Taylor series.
func taylor(x DoubleDouble) (cos, sin DoubleDouble) {
	x2 := x.Mul(x)
	cos, sin = One(), x
	cosTerm, sinTerm := One(), x
	i := 1.0
	for range terms {
		cosTerm = cosTerm.Mul(x2).Neg().Div(FromFloat64(float64(2.0*i-1.0) * float64(2.0*i)))
		sinTerm = sinTerm.Mul(x2).Neg().Div(FromFloat64(float64(2.0*i) * float64(float64(2.0*i)+1.0)))
		cos = cos.Add(cosTerm)
		sin = sin.Add(sinTerm)
		i++
	}
	return cos, sin
}

// Sqrt gives the square root of a number that is not negative, with a relative
// error of at most 2^-102 (the Rust DoubleDouble::sqrt). It starts from the
// float64 square root and applies two steps of Newton's method.
// Error: InvalidInputError named "self" when the number is negative or not finite;
// OverflowError for a number near the largest float64.
func (a DoubleDouble) Sqrt() (DoubleDouble, error) {
	if !a.IsFinite() {
		return DoubleDouble{}, &InvalidInputError{Name: "self", Reason: "must be finite"}
	}
	if a.hi < 0 {
		return DoubleDouble{}, &InvalidInputError{Name: "self", Reason: "must not be negative"}
	}
	if a.hi == 0 {
		return Zero(), nil
	}
	y := FromFloat64(math.Sqrt(a.hi))
	y = y.Add(a.Sub(y.Mul(y)).Div(y.Add(y)))
	y = y.Add(a.Sub(y.Mul(y)).Div(y.Add(y)))
	if !y.IsFinite() {
		return DoubleDouble{}, &OverflowError{Function: "sqrt"}
	}
	return y, nil
}

// place puts the pair (c, s) of the first eighth in the octant of the circle.
func place(octant uint64, c, s DoubleDouble) ComplexDouble {
	switch (octant / 2) % 4 {
	case 0:
		return ComplexDouble{Re: c, Im: s}
	case 1:
		return ComplexDouble{Re: s.Neg(), Im: c}
	case 2:
		return ComplexDouble{Re: c.Neg(), Im: s.Neg()}
	default:
		return ComplexDouble{Re: s, Im: c.Neg()}
	}
}

// Unit gives the point on the unit circle at the angle 2 pi k / n (the Rust
// unit): its cosine Re and its sine Im, with an absolute error of at most
// 2^-102 for each part. The turn k / n is reduced to at most one eighth of a
// turn with integers; then the Taylor series runs in double-double.
// Error: InvalidInputError named "n" when n is 0.
func Unit(k, n uint64) (ComplexDouble, error) {
	if n == 0 {
		return ComplexDouble{}, &InvalidInputError{Name: "n", Reason: "must not be 0"}
	}
	hi, lo := bits.Mul64(k%n, 8)
	var octant, r uint64
	if hi == 0 {
		octant, r = lo/n, lo%n
	} else {
		octant, r = bits.Div64(hi, lo, n)
	}
	negative := false
	if octant%2 == 1 {
		octant++
		r = n - r
		negative = true
	}
	x := fromU64(r).Div(fromU64(n)).Mul(NewDoubleDouble(pi4Hi, pi4Lo))
	c, s := taylor(x)
	if negative {
		s = s.Neg()
	}
	return place(octant, c, s), nil
}

// fillRoots fills tw with the roots of unity e^(2 pi i k / n) for k from 0 to
// n - 1, with n the length of tw. Each entry has the same bits as Unit. When n
// is a multiple of 8 the series runs only for the first eighth.
func fillRoots(tw []ComplexDouble) {
	n := uint64(len(tw))
	if len(tw)%8 != 0 {
		for k := range tw {
			tw[k], _ = Unit(uint64(k), n)
		}
		return
	}
	e := len(tw) / 8
	pi4 := NewDoubleDouble(pi4Hi, pi4Lo)
	for r := 0; r <= e; r++ {
		c, s := taylor(fromU64(8 * uint64(r)).Div(fromU64(n)).Mul(pi4))
		tw[r] = ComplexDouble{Re: c, Im: s}
	}
	for k := e + 1; k < len(tw); k++ {
		octant, r := k/e, k%e
		b, negative := r, false
		if octant%2 != 0 {
			b, negative = e-r, true
		}
		p := tw[b]
		s := p.Im
		if negative {
			s = s.Neg()
			octant++
		}
		tw[k] = place(uint64(octant), p.Re, s)
	}
	p := tw[e]
	tw[e] = place(2, p.Re, p.Im.Neg())
}
