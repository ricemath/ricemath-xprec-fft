package xprecfft

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func reals(n int, seed uint64) []DoubleDouble {
	s := seed
	out := make([]DoubleDouble, n)
	for i := range out {
		hi := random(&s)
		out[i] = NewDoubleDouble(hi, random(&s)*1e-17)
	}
	return out
}

func positive(n int, seed uint64) []float64 {
	s := seed
	out := make([]float64, n)
	for i := range out {
		out[i] = math.Abs(random(&s)) + 0.01
	}
	return out
}

func complexes(n int, seed uint64) []ComplexDouble {
	r := reals(2*n, seed)
	out := make([]ComplexDouble, n)
	for i := range out {
		out[i] = ComplexDouble{Re: r[2*i], Im: r[2*i+1]}
	}
	return out
}

func ddList(v []float64) []DoubleDouble {
	out := make([]DoubleDouble, 0, len(v)/2)
	for i := 0; i+1 < len(v); i += 2 {
		out = append(out, NewDoubleDouble(v[i], v[i+1]))
	}
	return out
}

func directSum(a, b []DoubleDouble) []DoubleDouble {
	out := make([]DoubleDouble, len(a)+len(b)-1)
	for i, u := range a {
		for j, v := range b {
			out[i+j] = out[i+j].Add(u.Mul(v))
		}
	}
	return out
}

// root gives e^(2 pi i p / q) for the exact fraction p / q.
func root(t *testing.T, p, q uint64) ComplexDouble {
	t.Helper()
	w, err := Unit(p%q, q)
	if err != nil {
		t.Fatal(err)
	}
	return w
}

// directCzt gives the sum with the kernel e^(-2 pi i j k / 64) (start 0, step 1/64).
func directCzt(t *testing.T, x []ComplexDouble, k uint64) ComplexDouble {
	t.Helper()
	acc := ComplexDouble{}
	for j, v := range x {
		w := root(t, 64*64-(uint64(j)*k)%64, 64)
		acc = ComplexDouble{
			Re: acc.Re.Add(v.Re.Mul(w.Re)).Sub(v.Im.Mul(w.Im)),
			Im: acc.Im.Add(v.Re.Mul(w.Im)).Add(v.Im.Mul(w.Re)),
		}
	}
	return acc
}

func convScratch(t *testing.T, n, m int) []ComplexDouble {
	t.Helper()
	l, err := ConvolveScratchLen(n, m)
	if err != nil {
		t.Fatal(err)
	}
	return make([]ComplexDouble, l)
}

func cztScratch(t *testing.T, n, count int) []ComplexDouble {
	t.Helper()
	l, err := CztScratchLen(n, count)
	if err != nil {
		t.Fatal(err)
	}
	return make([]ComplexDouble, l)
}

func sameBits(a, b DoubleDouble) bool {
	return math.Float64bits(a.Hi()) == math.Float64bits(b.Hi()) && math.Float64bits(a.Lo()) == math.Float64bits(b.Lo())
}

func TestConvolveReplaysTheFixtures(t *testing.T) {
	rep := replay(t, "convolve", func(r row) outcome {
		a, b := ddList(list(r.Args[0])), ddList(list(r.Args[1]))
		e := list(r.Value)
		scale, _ := strconv.ParseFloat(r.Scale, 64)
		out := make([]DoubleDouble, len(a)+len(b)-1)
		sc := make([]ComplexDouble, 0)
		if l, err := ConvolveScratchLen(len(a), len(b)); err == nil {
			sc = make([]ComplexDouble, l)
		}
		if err := Convolve(a, b, out, sc); err != nil || len(e) != 2*len(out) {
			return outcome{err: err, gap: math.Inf(1)}
		}
		worst := 0.0
		for k, y := range out {
			worst = math.Max(worst, gapOf(y, e[2*k], e[2*k+1]))
		}
		return outcome{gap: worst, limit: scale * math.Ldexp(1, -100)}
	})
	if rep.Rows != 4 {
		t.Errorf("convolve rows %d, want 4", rep.Rows)
	}
}

func TestCztReplaysTheFixtures(t *testing.T) {
	rep := replay(t, "czt", func(r row) outcome {
		start, _ := strconv.ParseFloat(r.Args[0], 64)
		step, _ := strconv.ParseFloat(r.Args[1], 64)
		count, _ := strconv.Atoi(r.Args[2])
		x := complexList(list(r.Args[3]))
		want := complexList(list(r.Value))
		scale, _ := strconv.ParseFloat(r.Scale, 64)
		out := make([]ComplexDouble, count)
		sc := make([]ComplexDouble, 0)
		if l, err := CztScratchLen(len(x), count); err == nil {
			sc = make([]ComplexDouble, l)
		}
		err := Czt(x, start, step, out, sc)
		return outcome{gap: compareComplex(out, want), limit: scale * math.Ldexp(1, -100), err: err}
	})
	if rep.Rows != 2 {
		t.Errorf("czt rows %d, want 2", rep.Rows)
	}
}

func TestConvolveAgreesWithTheDirectSumForLengths1To40(t *testing.T) {
	for n := 1; n <= 40; n++ {
		for m := 1; m <= 40; m++ {
			a, b := reals(n, 1000+u64(n)), reals(m, 2000+u64(m))
			out := make([]DoubleDouble, n+m-1)
			if err := Convolve(a, b, out, convScratch(t, n, m)); err != nil {
				t.Fatal(err)
			}
			sa, sb := 0.0, 0.0
			for _, v := range a {
				sa += math.Abs(v.Hi())
			}
			for _, v := range b {
				sb += math.Abs(v.Hi())
			}
			size := sa * sb
			for k, w := range directSum(a, b) {
				if g := gapOf(out[k], w.Hi(), w.Lo()); g > size*math.Ldexp(1, -100) {
					t.Fatalf("%d %d %d: error %g", n, m, k, g)
				}
			}
		}
	}
}

func TestCztWithTheFourierKernelAgreesWithTheDirectSum(t *testing.T) {
	for _, c := range [][2]int{{1, 1}, {5, 9}, {30, 64}, {37, 64}, {64, 20}, {100, 70}} {
		n, count := c[0], c[1]
		x := complexes(n, 7+u64(n))
		out := make([]ComplexDouble, count)
		if err := Czt(x, 0, 1.0/64.0, out, cztScratch(t, n, count)); err != nil {
			t.Fatal(err)
		}
		size := 0.0
		for _, v := range x {
			size += math.Abs(v.Re.Hi()) + math.Abs(v.Im.Hi())
		}
		for k, y := range out {
			w := directCzt(t, x, u64(k))
			lim := size * math.Ldexp(1, -98)
			if gapOf(y.Re, w.Re.Hi(), w.Re.Lo()) > lim || gapOf(y.Im, w.Im.Hi(), w.Im.Lo()) > lim {
				t.Fatalf("n %d k %d", n, k)
			}
		}
	}
}

// nameOf gives the input name of an InvalidInputError or a LengthError.
func nameOf(t *testing.T, err error) string {
	t.Helper()
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &ln):
		return ln.Name
	}
	t.Fatalf("unexpected error %v", err)
	return ""
}

type named struct {
	name string
	err  error
}

func checkNames(t *testing.T, kind string, cases []named) {
	t.Helper()
	for i, c := range cases {
		if c.err == nil {
			t.Errorf("%s case %d: no error, want %q", kind, i, c.name)
		} else if got := nameOf(t, c.err); got != c.name {
			t.Errorf("%s case %d: name %q, want %q", kind, i, got, c.name)
		}
	}
}

func TestProductsErrorsNameTheArgumentAndNothingPanics(t *testing.T) {
	a, b := reals(3, 1), reals(4, 2)
	out := make([]DoubleDouble, 6)
	sc := convScratch(t, 3, 4)
	bad := []DoubleDouble{FromFloat64(math.NaN())}
	checkNames(t, "convolve", []named{
		{"a", Convolve(nil, b, out, sc)},
		{"b", Convolve(a, nil, out, sc)},
		{"a", Convolve(bad, b, out, sc)},
		{"b", Convolve(a, bad, out, sc)},
		{"out", Convolve(a, b, out[:5], sc)},
		{"scratch", Convolve(a, b, out, sc[:len(sc)-1])},
	})
	x := complexes(4, 3)
	y := make([]ComplexDouble, 4)
	zs := cztScratch(t, 4, 4)
	nf := append([]ComplexDouble(nil), x...)
	nf[1].Im = FromFloat64(math.Inf(1))
	checkNames(t, "czt", []named{
		{"x", Czt(nil, 0, 0.1, y, zs)},
		{"start", Czt(x, math.Inf(1), 0.1, y, zs)},
		{"step", Czt(x, 0, math.NaN(), y, zs)},
		{"out", Czt(x, 0, 0.1, nil, zs)},
		{"scratch", Czt(x, 0, 0.1, y, zs[:3])},
		{"x", Czt(nf, 0, 0.1, y, zs)},
	})
	// Extreme values give no panic.
	big := make([]ComplexDouble, 4)
	for i := range big {
		big[i].Re = FromFloat64(1e300)
	}
	_ = Czt(big, 1e300, 1e300, y, zs)
	_ = Convolve([]DoubleDouble{FromFloat64(1e300)}, []DoubleDouble{FromFloat64(1e300)}, out[:1], sc)
	if _, err := ConvolveScratchLen(math.MaxInt, 2); !errors.Is(err, ErrOverflow) {
		t.Errorf("convolve_scratch_len overflow: %v", err)
	}
	if _, err := CztScratchLen(math.MaxInt, math.MaxInt); !errors.Is(err, ErrOverflow) {
		t.Errorf("czt_scratch_len overflow: %v", err)
	}
}

func TestScratchLenErrorsHaveTheTypeAndNameOfTheRustErrors(t *testing.T) {
	var in *InvalidInputError
	for _, c := range []struct {
		name string
		f    func() (int, error)
	}{
		{"n", func() (int, error) { return ConvolveScratchLen(0, 3) }},
		{"m", func() (int, error) { return ConvolveScratchLen(2, 0) }},
		{"n", func() (int, error) { return CztScratchLen(0, 3) }},
		{"count", func() (int, error) { return CztScratchLen(3, 0) }},
		{"n", func() (int, error) { return DeconvolveScratchLen(0) }},
	} {
		if _, err := c.f(); !errors.As(err, &in) || in.Name != c.name {
			t.Errorf("want InvalidInputError %q, got %v", c.name, err)
		}
	}
	var ov *OverflowError
	_, err := ConvolveScratchLen(math.MaxInt, 2)
	if !errors.As(err, &ov) || ov.Function != "convolve_scratch_len" {
		t.Errorf("got %v", err)
	}
	_, err = CztScratchLen(math.MaxInt, math.MaxInt)
	if !errors.As(err, &ov) || ov.Function != "czt_scratch_len" {
		t.Errorf("got %v", err)
	}
	_, err = DeconvolveScratchLen(math.MaxInt)
	if !errors.As(err, &ov) || ov.Function != "deconvolve_scratch_len" {
		t.Errorf("got %v", err)
	}
}

func TestConvolveUMatchesTheDirectSumOfSquares(t *testing.T) {
	for _, c := range [][2]int{{1, 1}, {3, 5}, {16, 9}, {20, 7}, {33, 40}} {
		n, m := c[0], c[1]
		a, b := reals(n, 11+u64(n)), reals(m, 12+u64(m))
		sa, sb := positive(n, 13), positive(m, 14)
		out, plain := make([]DoubleDouble, n+m-1), make([]DoubleDouble, n+m-1)
		variance := make([]float64, n+m-1)
		sc := convScratch(t, n, m)
		if err := ConvolveU(a, b, sa, sb, out, variance, sc); err != nil {
			t.Fatal(err)
		}
		if err := Convolve(a, b, plain, sc); err != nil {
			t.Fatal(err)
		}
		for k := range out {
			if !sameBits(out[k], plain[k]) {
				t.Fatalf("n %d m %d k %d: values differ from Convolve", n, m, k)
			}
		}
		for k, v := range variance {
			e := 0.0
			for i := 0; i < n; i++ {
				if k >= i && k-i < m {
					j := k - i
					x, y := a[i].Hi(), b[j].Hi()
					e += float64(sa[i]*sa[i]*y*y) + float64(x*x*sb[j]*sb[j]) + float64(sa[i]*sa[i]*sb[j]*sb[j])
				}
			}
			if math.Abs(v-e) > 1e-12*math.Max(e, 1e-300) {
				t.Fatalf("n %d m %d k %d: %g %g", n, m, k, v, e)
			}
		}
		if err := ConvolveU(a, b, []float64{0}, []float64{0}, out, variance, sc); err != nil {
			t.Fatal(err)
		}
		for _, v := range variance {
			if v != 0 {
				t.Fatalf("variance %g with zero std_dev", v)
			}
		}
		if err := ConvolveU(a, b, []float64{0.25}, sb, out, variance, sc); err != nil {
			t.Fatal(err)
		}
	}
}

func TestCztUMatchesTheDirectSumOfSquares(t *testing.T) {
	n, count := 13, 20
	x := complexes(n, 5)
	p := positive(2*n, 6)
	sd := make([][2]float64, n)
	for i := range sd {
		sd[i] = [2]float64{p[2*i], p[2*i+1]}
	}
	start, step := 0.125, 1.0/64.0
	out, plain := make([]ComplexDouble, count), make([]ComplexDouble, count)
	variance := make([]ComplexVariance, count)
	sc := cztScratch(t, n, count)
	if err := CztU(x, start, step, sd, out, variance, sc); err != nil {
		t.Fatal(err)
	}
	if err := Czt(x, start, step, plain, sc); err != nil {
		t.Fatal(err)
	}
	for k := range out {
		if !sameBits(out[k].Re, plain[k].Re) || !sameBits(out[k].Im, plain[k].Im) {
			t.Fatalf("k %d: values differ from Czt", k)
		}
	}
	for k, v := range variance {
		var re, im, cov float64
		for j, s := range sd {
			// The kernel e^(-2 pi i (j / 8 + j k / 64)) = e^(-2 pi i (8 j + j k) / 64).
			w := root(t, 64*64-(8*u64(j)+u64(j)*u64(k))%64, 64)
			c, d := w.Re.Hi(), w.Im.Hi()
			s0, s1 := s[0]*s[0], s[1]*s[1]
			re += float64(c*c*s0) + float64(d*d*s1)
			im += float64(d*d*s0) + float64(c*c*s1)
			cov += c * d * (s0 - s1)
		}
		if math.Abs(v.Re-re) > 1e-12*re || math.Abs(v.Im-im) > 1e-12*im || math.Abs(v.Cov-cov) > 1e-12*(re+im) {
			t.Fatalf("k %d: %v %g %g %g", k, v, re, im, cov)
		}
	}
	z := make([]ComplexVariance, count)
	if err := CztU(x, start, step, [][2]float64{{0, 0}}, out, z, sc); err != nil {
		t.Fatal(err)
	}
	for _, v := range z {
		if v != noVar {
			t.Fatalf("variance %v with zero std_dev", v)
		}
	}
}

func TestCheckFiniteNamesTheInput(t *testing.T) {
	for _, name := range []string{"x", "other"} {
		err := checkFinite(name, nil)
		if err == nil || nameOf(t, err) != name {
			t.Errorf("empty list, name %q: %v", name, err)
		}
	}
}

func TestBadStdDevNamesStdDev(t *testing.T) {
	a, b := reals(3, 1), reals(4, 2)
	out := make([]DoubleDouble, 6)
	variance := make([]float64, 6)
	sc := convScratch(t, 3, 4)
	ok := []float64{0.1}
	for _, bad := range [][]float64{{-1}, {math.NaN()}, {math.Inf(1)}, {0.1, 0.2}} {
		for _, p := range [][2][]float64{{bad, ok}, {ok, bad}} {
			err := ConvolveU(a, b, p[0], p[1], out, variance, sc)
			if err == nil || !strings.HasPrefix(nameOf(t, err), "std_dev") {
				t.Errorf("%v: %v", bad, err)
			}
		}
	}
	x := complexes(4, 3)
	y := make([]ComplexDouble, 4)
	v := make([]ComplexVariance, 4)
	zs := cztScratch(t, 4, 4)
	for _, bad := range [][][2]float64{{{-1, 0}}, {{0, math.NaN()}}, {{math.Inf(1), 0}}, {{0.1, 0.1}, {0.1, 0.1}, {0.1, 0.1}}} {
		err := CztU(x, 0, 0.1, bad, y, v, zs)
		if err == nil || nameOf(t, err) != "std_dev" {
			t.Errorf("%v: %v", bad, err)
		}
	}
}
