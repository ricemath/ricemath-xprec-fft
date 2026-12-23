package xprecfft

import (
	"errors"
	"math"
	"testing"
)

var (
	zeroC = ComplexDouble{}
	noVar = ComplexVariance{}
)

func gap(a DoubleDouble, hi, lo float64) float64 { return gapOf(a, hi, lo) }

func random(state *uint64) float64 {
	*state = *state*6364136223846793005 + 1442695040888963407
	return float64(uint32(*state>>32))/4294967296.0 - 0.5
}

func samples(n int, seed uint64) []ComplexDouble {
	s := seed
	out := make([]ComplexDouble, n)
	for i := range out {
		re := NewDoubleDouble(random(&s), random(&s)*1e-17)
		im := NewDoubleDouble(random(&s), random(&s)*1e-17)
		out[i] = ComplexDouble{Re: re, Im: im}
	}
	return out
}

func scratchFor(t *testing.T, n int) []ComplexDouble {
	t.Helper()
	l, err := FftScratchLen(n)
	if err != nil {
		t.Fatal(err)
	}
	return make([]ComplexDouble, l)
}

func realParts(x []ComplexDouble) []DoubleDouble {
	out := make([]DoubleDouble, len(x))
	for i, v := range x {
		out[i] = v.Re
	}
	return out
}

func TestFftReplayDftAndRfftFixtures(t *testing.T) {
	dft := replayDft(t, "dft", func(x []ComplexDouble, d Direction) ([]ComplexDouble, error) {
		n := len(x)
		out := make([]ComplexDouble, n)
		sc := make([]ComplexDouble, 0)
		if l, err := FftScratchLen(n); err == nil {
			sc = make([]ComplexDouble, l)
		}
		if err := Fft(x, d, out, sc); err != nil {
			return nil, err
		}
		if d == DirectionInverse { // the fixture has no factor: undo the 1 / n
			f := FromFloat64(float64(n))
			for i, y := range out {
				out[i] = ComplexDouble{Re: y.Re.Mul(f), Im: y.Im.Mul(f)}
			}
		}
		return out, nil
	})
	if dft.Rows < 20 {
		t.Errorf("only %d dft rows", dft.Rows)
	}
	replayRfft(t, "rfft", func(x []DoubleDouble) ([]ComplexDouble, error) {
		out := make([]ComplexDouble, len(x)/2+1)
		l, _ := FftScratchLen(len(x))
		return out, Rfft(x, out, make([]ComplexDouble, l))
	})
}

func TestFftForwardThenInverseReturnsTheInputForLengths1To200(t *testing.T) {
	for n := 1; n <= 200; n++ {
		x := samples(n, uint64(n))
		y, z := make([]ComplexDouble, n), make([]ComplexDouble, n)
		sc := scratchFor(t, n)
		if err := Fft(x, DirectionForward, y, sc); err != nil {
			t.Fatal(err)
		}
		if err := Fft(y, DirectionInverse, z, sc); err != nil {
			t.Fatal(err)
		}
		diff, size := 0.0, 0.0
		for i, a := range x {
			diff = math.Max(diff, math.Max(math.Abs(a.Re.Sub(z[i].Re).Hi()), math.Abs(a.Im.Sub(z[i].Im).Hi())))
			size = math.Max(size, math.Max(math.Abs(a.Re.Hi()), math.Abs(a.Im.Hi())))
		}
		if diff > 1e-29*size {
			t.Errorf("n %d: %g %g", n, diff, size)
		}
	}
}

func TestFftIrfftRealTransformRoundTripsAndMatchesTheComplexOne(t *testing.T) {
	for _, n := range []int{1, 2, 3, 7, 8, 9, 30, 31, 64, 97} {
		x := realParts(samples(n, 7+uint64(n)))
		xc := make([]ComplexDouble, n)
		for i, v := range x {
			xc[i] = ComplexDouble{Re: v}
		}
		full, half := make([]ComplexDouble, n), make([]ComplexDouble, n/2+1)
		sc := scratchFor(t, n)
		if err := Fft(xc, DirectionForward, full, sc); err != nil {
			t.Fatal(err)
		}
		if err := Rfft(x, half, sc); err != nil {
			t.Fatal(err)
		}
		for k, h := range half {
			if full[k] != h {
				t.Errorf("n %d k %d differs", n, k)
			}
		}
		back := make([]DoubleDouble, n)
		if err := Irfft(half, back, sc); err != nil {
			t.Fatal(err)
		}
		for i, a := range x {
			if math.Abs(a.Sub(back[i]).Hi()) > 1e-29 {
				t.Errorf("n %d i %d", n, i)
			}
		}
	}
}

func errName(err error) string {
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name
	case errors.As(err, &ln):
		return ln.Name
	}
	return "<" + err.Error() + ">"
}

func TestFftBadInputGivesAnErrorThatNamesTheArgument(t *testing.T) {
	x := samples(6, 1)
	out := make([]ComplexDouble, 6)
	sc := scratchFor(t, 6)
	check := func(label string, err error, want string) {
		t.Helper()
		if err == nil || errName(err) != want {
			t.Errorf("%s: %v, want %s", label, err, want)
		}
	}
	check("empty", Fft(nil, DirectionForward, nil, sc), "x")
	check("out", Fft(x, DirectionForward, out[:5], sc), "out")
	check("scratch", Fft(x, DirectionForward, out, sc[:len(sc)-1]), "scratch")
	bad := append([]ComplexDouble(nil), x...)
	bad[2].Im = FromFloat64(math.NaN())
	check("nan", Fft(bad, DirectionInverse, out, sc), "x")
	check("rfft", Rfft(nil, nil, sc), "x")
	check("irfft", Irfft(nil, nil, sc), "out")
	check("irfft x", Irfft(x[:2], make([]DoubleDouble, 6), sc), "x")
	if _, err := FftScratchLen(math.MaxInt); !errors.Is(err, ErrOverflow) {
		t.Errorf("scratch len: %v", err)
	}
	if DirectionForward.String() != "Forward" || DirectionInverse.String() != "Inverse" {
		t.Error("Direction.String")
	}
}

func direct(x [][2]float64, k, n int, inverse bool) ComplexVariance {
	var v ComplexVariance
	for j, p := range x {
		w, _ := Unit(uint64(j*k%n), uint64(n))
		c, s := w.Re.Hi(), -w.Im.Hi()
		if inverse {
			s = w.Im.Hi()
		}
		sr, si := p[0], p[1]
		v.Re += c*c*sr*sr + s*s*si*si
		v.Im += s*s*sr*sr + c*c*si*si
		v.Cov += c * s * (sr*sr - si*si)
	}
	return v
}

func near(t *testing.T, label string, got, want, tol float64, n, k int) {
	t.Helper()
	if math.Abs(got-want) > tol {
		t.Errorf("%s n %d k %d: %g vs %g", label, n, k, got, want)
	}
}

func TestFftUVariancesAgreeWithTheDirectSumAndValuesKeepTheirBits(t *testing.T) {
	for _, n := range []int{1, 2, 3, 5, 7, 8, 12, 13, 30, 49} {
		x := samples(n, 99+uint64(n))
		s := uint64(n)
		std := make([][2]float64, n)
		for i := range std {
			std[i] = [2]float64{math.Abs(random(&s)) * 2, math.Abs(random(&s))}
		}
		for _, dir := range []Direction{DirectionForward, DirectionInverse} {
			plain, with, vr := make([]ComplexDouble, n), make([]ComplexDouble, n), make([]ComplexVariance, n)
			sc := scratchFor(t, n)
			if err := Fft(x, dir, plain, sc); err != nil {
				t.Fatal(err)
			}
			if err := FftU(x, dir, std, with, vr, sc); err != nil {
				t.Fatal(err)
			}
			norm := 1.0
			if dir == DirectionInverse {
				norm = 1 / float64(n*n)
			}
			for k, v := range vr {
				if plain[k] != with[k] {
					t.Errorf("n %d k %d: bits differ", n, k)
				}
				d := direct(std, k, n, dir == DirectionInverse)
				tol := 1e-12 * (d.Re + d.Im) * norm
				near(t, "re", v.Re, d.Re*norm, tol, n, k)
				near(t, "im", v.Im, d.Im*norm, tol, n, k)
				near(t, "cov", v.Cov, d.Cov*norm, tol, n, k)
			}
		}
		checkRealAndZero(t, n, x)
	}
}

func checkRealAndZero(t *testing.T, n int, x []ComplexDouble) {
	t.Helper()
	xr := realParts(x)
	p, w, vr := make([]ComplexDouble, n/2+1), make([]ComplexDouble, n/2+1), make([]ComplexVariance, n/2+1)
	sc := scratchFor(t, n)
	if err := Rfft(xr, p, sc); err != nil {
		t.Fatal(err)
	}
	if err := RfftU(xr, [][2]float64{{0.25, 0}}, w, vr, sc); err != nil {
		t.Fatal(err)
	}
	all := make([][2]float64, n)
	for i := range all {
		all[i] = [2]float64{0.25, 0}
	}
	for k, v := range vr {
		if p[k] != w[k] {
			t.Errorf("n %d k %d: bits differ", n, k)
		}
		d := direct(all, k, n, false)
		tol := 1e-12 * math.Max(d.Re+d.Im, 1e-3)
		near(t, "re", v.Re, d.Re, tol, n, k)
		near(t, "im", v.Im, d.Im, tol, n, k)
		near(t, "cov", v.Cov, d.Cov, tol, n, k)
	}
	out := make([]ComplexDouble, n)
	vz := make([]ComplexVariance, n)
	for i := range vz {
		vz[i] = ComplexVariance{Re: 1, Im: 1, Cov: 1}
	}
	if err := FftU(x, DirectionForward, [][2]float64{{0, 0}}, out, vz, sc); err != nil {
		t.Fatal(err)
	}
	for k, v := range vz {
		if v != noVar {
			t.Errorf("n %d k %d: %v not zero", n, k, v)
		}
	}
}

func TestFftUBadStdDevGivesAnErrorThatNamesStdDev(t *testing.T) {
	x := samples(4, 3)
	out, sc, vr := make([]ComplexDouble, 4), scratchFor(t, 4), make([]ComplexVariance, 4)
	cases := [][][2]float64{
		{{-1, 0}}, {{0, math.NaN()}}, {{math.Inf(1), 0}}, {},
		make([][2]float64, 3), make([][2]float64, 5),
	}
	for _, c := range cases {
		err := FftU(x, DirectionForward, c, out, vr, sc)
		if err == nil || errName(err) != "std_dev" {
			t.Errorf("%v: %v", c, err)
		}
	}
	err := RfftU(realParts(x), [][2]float64{{-1, 0}}, out[:3], vr[:3], sc)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "std_dev" {
		t.Errorf("rfftu: %v", err)
	}
	_ = zeroC
}
