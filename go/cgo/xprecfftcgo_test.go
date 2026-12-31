//go:build cgo

package xprecfftcgo

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"
	"unsafe"

	xp "ricemath.com/xprec-fft"
	"ricemath.com/xprec-fft/internal/fixture"
)

// The fixture helpers are short copies of those of go/replay_test.go, which a
// test package cannot import. The tolerances are those of the replay: scale * 2^-100.

const fixturePath = "../../tests/fixtures/values.tsv"

// row is one row of values.tsv.
type row struct {
	Args         []string
	Error, Value string
	Scale        string
}

func rows(t testing.TB, function string) []row {
	t.Helper()
	table, err := fixture.Read(fixturePath)
	if err != nil {
		t.Fatalf("%v", err)
	}
	fc, ac, ec, vc, sc := table.Col("function"), table.Col("args"), table.Col("error"), table.Col("value"), table.Col("scale")
	var found []row
	for _, f := range table.Rows {
		if f[fc] == function {
			found = append(found, row{Args: strings.Split(f[ac], ";"), Error: f[ec], Value: f[vc], Scale: f[sc]})
		}
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

func list(text string) []float64 {
	var out []float64
	for _, item := range strings.Split(text, ",") {
		if item == "" {
			continue
		}
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			panic(fmt.Sprintf("bad list item %q: %v", item, err))
		}
		out = append(out, v)
	}
	return out
}

func ddList(v []float64) []xp.DoubleDouble {
	out := make([]xp.DoubleDouble, 0, len(v)/2)
	for i := 0; i+1 < len(v); i += 2 {
		out = append(out, xp.NewDoubleDouble(v[i], v[i+1]))
	}
	return out
}

func cxList(v []float64) []xp.ComplexDouble {
	out := make([]xp.ComplexDouble, 0, len(v)/4)
	for i := 0; i+3 < len(v); i += 4 {
		out = append(out, xp.ComplexDouble{Re: xp.NewDoubleDouble(v[i], v[i+1]), Im: xp.NewDoubleDouble(v[i+2], v[i+3])})
	}
	return out
}

func flatDD(v []xp.DoubleDouble) []float64 {
	out := make([]float64, 0, 2*len(v))
	for _, d := range v {
		out = append(out, d.Hi(), d.Lo())
	}
	return out
}

func flatCx(v []xp.ComplexDouble) []float64 {
	out := make([]float64, 0, 4*len(v))
	for _, c := range v {
		out = append(out, c.Re.Hi(), c.Re.Lo(), c.Im.Hi(), c.Im.Lo())
	}
	return out
}

// gap gives the largest |(hi - hi') + (lo - lo')| over the pairs of two flat lists.
func gap(a, b []float64) float64 {
	if len(a) != len(b) || len(a)%2 != 0 {
		return math.Inf(1)
	}
	worst := 0.0
	for i := 0; i < len(a); i += 2 {
		worst = math.Max(worst, math.Abs((a[i]-b[i])+(a[i+1]-b[i+1])))
	}
	if math.IsNaN(worst) {
		return math.Inf(1)
	}
	return worst
}

func sameBits(a, b []float64) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if math.Float64bits(a[i]) != math.Float64bits(b[i]) {
			return false
		}
	}
	return true
}

// impl is the set of the 16 functions, from package xprecfft or from this package.
type impl struct {
	Unit                                func(k, n uint64) (xp.ComplexDouble, error)
	FftScratchLen, DeconvolveScratchLen func(n int) (int, error)
	ConvolveScratchLen, CztScratchLen   func(n, m int) (int, error)
	Fft                                 func(x []xp.ComplexDouble, d xp.Direction, out, scratch []xp.ComplexDouble) error
	Rfft                                func(x []xp.DoubleDouble, out, scratch []xp.ComplexDouble) error
	Irfft                               func(x []xp.ComplexDouble, out []xp.DoubleDouble, scratch []xp.ComplexDouble) error
	FftU                                func(x []xp.ComplexDouble, d xp.Direction, sd [][2]float64, out []xp.ComplexDouble, v []xp.ComplexVariance, scratch []xp.ComplexDouble) error
	RfftU                               func(x []xp.DoubleDouble, sd [][2]float64, out []xp.ComplexDouble, v []xp.ComplexVariance, scratch []xp.ComplexDouble) error
	Convolve                            func(a, b, out []xp.DoubleDouble, scratch []xp.ComplexDouble) error
	ConvolveU                           func(a, b []xp.DoubleDouble, sda, sdb []float64, out []xp.DoubleDouble, v []float64, scratch []xp.ComplexDouble) error
	Czt                                 func(x []xp.ComplexDouble, start, step float64, out, scratch []xp.ComplexDouble) error
	CztU                                func(x []xp.ComplexDouble, start, step float64, sd [][2]float64, out []xp.ComplexDouble, v []xp.ComplexVariance, scratch []xp.ComplexDouble) error
	Deconvolve                          func(y, h, out []xp.DoubleDouble, scratch []xp.ComplexDouble) (float64, error)
	DeconvolveU                         func(y, h []xp.DoubleDouble, sd []float64, out []xp.DoubleDouble, v []float64, scratch []xp.ComplexDouble) (float64, error)
}

var goImpl = impl{
	xp.Unit, xp.FftScratchLen, xp.DeconvolveScratchLen, xp.ConvolveScratchLen, xp.CztScratchLen,
	xp.Fft, xp.Rfft, xp.Irfft, xp.FftU, xp.RfftU, xp.Convolve, xp.ConvolveU, xp.Czt, xp.CztU, xp.Deconvolve, xp.DeconvolveU,
}

var cImpl = impl{
	Unit, FftScratchLen, DeconvolveScratchLen, ConvolveScratchLen, CztScratchLen,
	Fft, Rfft, Irfft, FftU, RfftU, Convolve, ConvolveU, Czt, CztU, Deconvolve, DeconvolveU,
}

func scratch(f func() (int, error)) []xp.ComplexDouble {
	if l, err := f(); err == nil {
		return make([]xp.ComplexDouble, l)
	}
	return nil
}

// result is what one function gives for one row: a flat list of values and an error.
type result struct {
	vals   []float64
	err    error
	factor float64
}

// shape replays one fixture function with one implementation and gives the
// expected flat list and the limit of the row.
type shape struct {
	function string
	run      func(m impl, r row) result
	want     func(r row) []float64
	factor   bool // the function gives a factor, checked against the scale
}

func scaleOf(r row) float64 { s, _ := strconv.ParseFloat(r.Scale, 64); return s }

func shapes() []shape {
	return []shape{
		{function: "unit", run: func(m impl, r row) result {
			k, _ := strconv.ParseUint(r.Args[0], 10, 64)
			n, _ := strconv.ParseUint(r.Args[1], 10, 64)
			w, err := m.Unit(k, n)
			return result{vals: flatCx([]xp.ComplexDouble{w}), err: err}
		}, want: func(r row) []float64 { return list(r.Value) }},
		{function: "dft", run: func(m impl, r row) result {
			x := cxList(list(r.Args[1]))
			d := xp.DirectionInverse
			if r.Args[0] == "-1" {
				d = xp.DirectionForward
			}
			out := make([]xp.ComplexDouble, len(x))
			if err := m.Fft(x, d, out, scratch(func() (int, error) { return m.FftScratchLen(len(x)) })); err != nil {
				return result{err: err}
			}
			if d == xp.DirectionInverse { // the fixture has no factor: undo the 1 / n
				f := xp.FromFloat64(float64(len(x)))
				for i, y := range out {
					out[i] = xp.ComplexDouble{Re: y.Re.Mul(f), Im: y.Im.Mul(f)}
				}
			}
			return result{vals: flatCx(out)}
		}, want: func(r row) []float64 { return list(r.Value) }},
		{function: "rfft", run: func(m impl, r row) result {
			x := ddList(list(r.Args[0]))
			out := make([]xp.ComplexDouble, len(x)/2+1)
			err := m.Rfft(x, out, scratch(func() (int, error) { return m.FftScratchLen(len(x)) }))
			return result{vals: flatCx(out), err: err}
		}, want: func(r row) []float64 { return list(r.Value) }},
		{function: "convolve", run: func(m impl, r row) result {
			a, b := ddList(list(r.Args[0])), ddList(list(r.Args[1]))
			out := make([]xp.DoubleDouble, len(a)+len(b)-1)
			err := m.Convolve(a, b, out, scratch(func() (int, error) { return m.ConvolveScratchLen(len(a), len(b)) }))
			return result{vals: flatDD(out), err: err}
		}, want: func(r row) []float64 { return list(r.Value) }},
		{function: "czt", run: func(m impl, r row) result {
			start, _ := strconv.ParseFloat(r.Args[0], 64)
			step, _ := strconv.ParseFloat(r.Args[1], 64)
			count, _ := strconv.Atoi(r.Args[2])
			x := cxList(list(r.Args[3]))
			out := make([]xp.ComplexDouble, count)
			err := m.Czt(x, start, step, out, scratch(func() (int, error) { return m.CztScratchLen(len(x), count) }))
			return result{vals: flatCx(out), err: err}
		}, want: func(r row) []float64 { return list(r.Value) }},
		{function: "deconvolve", factor: true, run: func(m impl, r row) result {
			y, h := ddList(list(r.Args[0])), ddList(list(r.Args[1]))
			out := make([]xp.DoubleDouble, len(y))
			f, err := m.Deconvolve(y, h, out, scratch(func() (int, error) { return m.DeconvolveScratchLen(len(y)) }))
			return result{vals: flatDD(out), err: err, factor: f}
		}, want: func(r row) []float64 { // the fixture has the high parts only
			e := list(r.Value)
			out := make([]float64, 0, 2*len(e))
			for _, v := range e {
				out = append(out, v, 0)
			}
			return out
		}},
	}
}

// kindName gives the kind of an error of package xprecfft and its input name.
func kindName(err error) string {
	var in *xp.InvalidInputError
	var ln *xp.LengthError
	var ov *xp.OverflowError
	switch {
	case err == nil:
		return "none"
	case errors.As(err, &in):
		return "invalid_input:" + in.Name
	case errors.As(err, &ln):
		return "length:" + ln.Name
	case errors.As(err, &ov):
		return "overflow:" + ov.Function
	}
	return "other:" + err.Error()
}

func TestTypesHaveTheLayoutOfTheCTypes(t *testing.T) {
	if unsafe.Sizeof(xp.DoubleDouble{}) != 16 || unsafe.Sizeof(xp.ComplexDouble{}) != 32 || unsafe.Sizeof(xp.ComplexVariance{}) != 24 {
		t.Errorf("sizes %d %d %d", unsafe.Sizeof(xp.DoubleDouble{}), unsafe.Sizeof(xp.ComplexDouble{}), unsafe.Sizeof(xp.ComplexVariance{}))
	}
}

func TestCgoAndPureGoAgreeOnEveryFixtureRow(t *testing.T) {
	total, equalTotal := 0, 0
	for _, s := range shapes() {
		equal, count := 0, 0
		for _, r := range rows(t, s.function) {
			count++
			g, c := s.run(goImpl, r), s.run(cImpl, r)
			if r.Error != "" {
				spec := r.Error
				if !strings.HasPrefix(kindName(g.err), strings.SplitN(spec, ":", 2)[0]) || kindName(g.err) != kindName(c.err) {
					t.Errorf("%s %v: go error %v, cgo error %v, want %s", s.function, r.Args, g.err, c.err, r.Error)
				}
				continue
			}
			if g.err != nil || c.err != nil {
				t.Errorf("%s %v: go error %v, cgo error %v", s.function, r.Args, g.err, c.err)
				continue
			}
			want, limit := s.want(r), scaleOf(r)*math.Ldexp(1, -100)
			if gg, gc := gap(g.vals, want), gap(c.vals, want); !(gg <= limit) || !(gc <= limit) {
				t.Errorf("%s %v: row check: go %g, cgo %g, limit %g", s.function, r.Args, gg, gc, limit)
			}
			if d := gap(g.vals, c.vals); !(d <= 2*limit) {
				t.Errorf("%s %v: go and cgo differ by %g, above %g", s.function, r.Args, d, 2*limit)
			}
			if s.factor {
				for _, f := range []float64{g.factor, c.factor} {
					if math.Abs(f/scaleOf(r)-1) >= 1e-6 {
						t.Errorf("%s %v: factor %g, scale %g", s.function, r.Args, f, scaleOf(r))
					}
				}
			}
			if sameBits(g.vals, c.vals) {
				equal++
			}
		}
		t.Logf("%s: rows %d, rows with equal bits %d", s.function, count, equal)
		total += count
		equalTotal += equal
	}
	t.Logf("all functions: rows %d, rows with equal bits %d", total, equalTotal)
}

// rng is a small deterministic generator of samples in [-1, 1).
type rng uint64

func (r *rng) next() float64 {
	*r ^= *r << 13
	*r ^= *r >> 7
	*r ^= *r << 17
	return float64(*r>>11)/float64(1<<52) - 1
}

func (r *rng) dd(n int) []xp.DoubleDouble {
	out := make([]xp.DoubleDouble, n)
	for i := range out {
		out[i] = xp.NewDoubleDouble(r.next(), r.next()*1e-17)
	}
	return out
}

func (r *rng) cx(n int) []xp.ComplexDouble {
	out := make([]xp.ComplexDouble, n)
	for i := range out {
		out[i] = xp.ComplexDouble{Re: xp.NewDoubleDouble(r.next(), r.next()*1e-17), Im: xp.NewDoubleDouble(r.next(), r.next()*1e-17)}
	}
	return out
}

func (r *rng) positive(n int) []float64 {
	out := make([]float64, n)
	for i := range out {
		out[i] = 0.05 + 0.04*r.next()
	}
	return out
}

// near checks that two lists agree within a relative error of the largest item.
func near(t *testing.T, what string, a, b []float64, rel float64) {
	t.Helper()
	if len(a) != len(b) {
		t.Errorf("%s: lengths %d and %d", what, len(a), len(b))
		return
	}
	top := 0.0
	for i := range a {
		top = math.Max(top, math.Max(math.Abs(a[i]), math.Abs(b[i])))
	}
	for i := range a {
		if !(math.Abs(a[i]-b[i]) <= rel*top) {
			t.Errorf("%s[%d]: go %g, cgo %g", what, i, a[i], b[i])
			return
		}
	}
}

func varsFlat(v []xp.ComplexVariance) []float64 {
	out := make([]float64, 0, 3*len(v))
	for _, x := range v {
		out = append(out, x.Re, x.Im, x.Cov)
	}
	return out
}

func TestUncertaintyFunctionsAgree(t *testing.T) {
	r := rng(88172645463325252)
	for n := 1; n <= 24; n++ {
		x, rx := r.cx(n), r.dd(n)
		sd := make([][2]float64, n)
		for i := range sd {
			sd[i] = [2]float64{r.positive(1)[0], r.positive(1)[0]}
		}
		for _, d := range []xp.Direction{xp.DirectionForward, xp.DirectionInverse} {
			var vals [2][]float64
			var vars [2][]float64
			for i, m := range []impl{goImpl, cImpl} {
				out, v := make([]xp.ComplexDouble, n), make([]xp.ComplexVariance, n)
				if err := m.FftU(x, d, sd, out, v, scratch(func() (int, error) { return m.FftScratchLen(n) })); err != nil {
					t.Fatalf("fft_u n=%d impl %d: %v", n, i, err)
				}
				vals[i], vars[i] = flatCx(out), varsFlat(v)
			}
			near(t, "fft_u value", vals[0], vals[1], 1e-25)
			near(t, "fft_u variance", vars[0], vars[1], 1e-9)
		}
		var vals, vars [2][]float64
		for i, m := range []impl{goImpl, cImpl} {
			out, v := make([]xp.ComplexDouble, n/2+1), make([]xp.ComplexVariance, n/2+1)
			if err := m.RfftU(rx, sd, out, v, scratch(func() (int, error) { return m.FftScratchLen(n) })); err != nil {
				t.Fatalf("rfft_u n=%d impl %d: %v", n, i, err)
			}
			vals[i], vars[i] = flatCx(out), varsFlat(v)
		}
		near(t, "rfft_u value", vals[0], vals[1], 1e-25)
		near(t, "rfft_u variance", vars[0], vars[1], 1e-9)
		for i, m := range []impl{goImpl, cImpl} {
			out, v := make([]xp.ComplexDouble, n+3), make([]xp.ComplexVariance, n+3)
			if err := m.CztU(x, 0.125, 0.0625, sd, out, v, scratch(func() (int, error) { return m.CztScratchLen(n, n+3) })); err != nil {
				t.Fatalf("czt_u n=%d impl %d: %v", n, i, err)
			}
			vals[i], vars[i] = flatCx(out), varsFlat(v)
		}
		near(t, "czt_u value", vals[0], vals[1], 1e-25)
		near(t, "czt_u variance", vars[0], vars[1], 1e-9)
		uncertaintyProducts(t, &r, n, rx)
	}
}

// uncertaintyProducts compares convolve_u and deconvolve_u of both implementations.
func uncertaintyProducts(t *testing.T, r *rng, n int, rx []xp.DoubleDouble) {
	t.Helper()
	var vals, vars [2][]float64
	{
		sa, sb := r.positive(n), r.positive(n+2)
		for i, m := range []impl{goImpl, cImpl} {
			out, v := make([]xp.DoubleDouble, 2*n+1), make([]float64, 2*n+1)
			if err := m.ConvolveU(rx, r2(rx, n+2), sa, sb, out, v, scratch(func() (int, error) { return m.ConvolveScratchLen(n, n+2) })); err != nil {
				t.Fatalf("convolve_u n=%d impl %d: %v", n, i, err)
			}
			vals[i], vars[i] = flatDD(out), v
		}
		near(t, "convolve_u value", vals[0], vals[1], 1e-25)
		near(t, "convolve_u variance", vars[0], vars[1], 1e-9)
		h := make([]xp.DoubleDouble, n)
		for i := range h {
			h[i] = xp.FromFloat64(float64(i%3) + 2 + 0.1*float64(i)) // a kernel without a zero in its spectrum
		}
		h[0] = xp.FromFloat64(float64(8 * n))
		var f [2]float64
		sdy := r.positive(1)
		for i, m := range []impl{goImpl, cImpl} {
			out, v := make([]xp.DoubleDouble, n), make([]float64, n)
			var err error
			f[i], err = m.DeconvolveU(rx, h, sdy, out, v, scratch(func() (int, error) { return m.DeconvolveScratchLen(n) }))
			if err != nil {
				t.Fatalf("deconvolve_u n=%d impl %d: %v", n, i, err)
			}
			vals[i], vars[i] = flatDD(out), v
		}
		near(t, "deconvolve_u value", vals[0], vals[1], 1e-25)
		near(t, "deconvolve_u variance", vars[0], vars[1], 1e-9)
		if math.Abs(f[0]/f[1]-1) > 1e-9 {
			t.Errorf("deconvolve_u factor: go %g, cgo %g", f[0], f[1])
		}
	}
}

// r2 gives a list of m items made from the first items of a, repeated.
func r2(a []xp.DoubleDouble, m int) []xp.DoubleDouble {
	out := make([]xp.DoubleDouble, m)
	for i := range out {
		out[i] = a[i%len(a)].Neg()
	}
	return out
}

func TestIrfftRoundTripAgrees(t *testing.T) {
	r := rng(0x9e3779b97f4a7c15)
	for _, n := range []int{1, 2, 3, 8, 15, 16, 33} {
		x := r.dd(n)
		var back [2][]float64
		for i, m := range []impl{goImpl, cImpl} {
			sp := make([]xp.ComplexDouble, n/2+1)
			sc := scratch(func() (int, error) { return m.FftScratchLen(n) })
			if err := m.Rfft(x, sp, sc); err != nil {
				t.Fatalf("rfft n=%d: %v", n, err)
			}
			out := make([]xp.DoubleDouble, n)
			if err := m.Irfft(sp, out, sc); err != nil {
				t.Fatalf("irfft n=%d: %v", n, err)
			}
			back[i] = flatDD(out)
		}
		near(t, "irfft", back[0], back[1], 1e-28)
		near(t, "irfft against the input", back[1], flatDD(x), 1e-28)
	}
}

func TestScratchLengthsAgreeOnErrors(t *testing.T) {
	for _, n := range []int{1, 2, 7, 64, 1000} {
		for name, f := range map[string]func(m impl) error{
			"fft":        func(m impl) error { _, err := m.FftScratchLen(n); return err },
			"convolve":   func(m impl) error { _, err := m.ConvolveScratchLen(n, n); return err },
			"czt":        func(m impl) error { _, err := m.CztScratchLen(n, n); return err },
			"deconvolve": func(m impl) error { _, err := m.DeconvolveScratchLen(n); return err },
		} {
			if g, c := f(goImpl), f(cImpl); g != nil || c != nil {
				t.Errorf("%s_scratch_len(%d): go %v, cgo %v", name, n, g, c)
			}
		}
	}
	for name, f := range map[string]func(m impl) error{
		"convolve": func(m impl) error { _, err := m.ConvolveScratchLen(math.MaxInt, 2); return err },
		"czt":      func(m impl) error { _, err := m.CztScratchLen(math.MaxInt, math.MaxInt); return err },
	} {
		g, c := f(goImpl), f(cImpl)
		if !errors.Is(g, xp.ErrOverflow) || !errors.Is(c, xp.ErrOverflow) {
			t.Errorf("%s overflow: go %v, cgo %v", name, g, c)
		}
	}
}

type invalidCase struct {
	name string
	want string
	run  func(m impl) error
}

// invalidInputs holds the inputs that the cases use.
type invalidInputs struct {
	nan      xp.DoubleDouble
	x, nanX  []xp.ComplexDouble
	rx, a, b []xp.DoubleDouble
	zeros    []xp.DoubleDouble
}

func newInvalidInputs() invalidInputs {
	r := rng(12345)
	in := invalidInputs{nan: xp.FromFloat64(math.NaN()), x: r.cx(4), rx: r.dd(4), a: r.dd(3), b: r.dd(4), zeros: make([]xp.DoubleDouble, 4)}
	in.nanX = append([]xp.ComplexDouble(nil), in.x...)
	in.nanX[1].Im = in.nan
	return in
}

func TestInvalidTransformInputGivesTheSameErrorTypeAndName(t *testing.T) {
	in := newInvalidInputs()
	x, nanX, rx := in.x, in.nanX, in.rx
	checkInvalid(t, []invalidCase{
		{"fft nil x", "x", func(m impl) error {
			return m.Fft(nil, xp.DirectionForward, make([]xp.ComplexDouble, 4), scratch(func() (int, error) { return m.FftScratchLen(4) }))
		}},
		{"fft nan x", "x", func(m impl) error {
			return m.Fft(nanX, xp.DirectionForward, make([]xp.ComplexDouble, 4), scratch(func() (int, error) { return m.FftScratchLen(4) }))
		}},
		{"fft short out", "out", func(m impl) error {
			return m.Fft(x, xp.DirectionForward, make([]xp.ComplexDouble, 3), scratch(func() (int, error) { return m.FftScratchLen(4) }))
		}},
		{"fft short scratch", "scratch", func(m impl) error {
			sc := scratch(func() (int, error) { return m.FftScratchLen(4) })
			return m.Fft(x, xp.DirectionForward, make([]xp.ComplexDouble, 4), sc[:len(sc)-1])
		}},
		{"rfft short out", "out", func(m impl) error {
			return m.Rfft(rx, make([]xp.ComplexDouble, 2), scratch(func() (int, error) { return m.FftScratchLen(4) }))
		}},
		{"irfft nil x", "x", func(m impl) error {
			return m.Irfft(nil, make([]xp.DoubleDouble, 4), scratch(func() (int, error) { return m.FftScratchLen(4) }))
		}},
	})
}

func TestInvalidProductInputGivesTheSameErrorTypeAndName(t *testing.T) {
	in := newInvalidInputs()
	x, a, b, nan, zeros := in.x, in.a, in.b, in.nan, in.zeros
	checkInvalid(t, []invalidCase{
		{"convolve nil a", "a", func(m impl) error {
			return m.Convolve(nil, b, make([]xp.DoubleDouble, 3), scratch(func() (int, error) { return m.ConvolveScratchLen(3, 4) }))
		}},
		{"convolve nan b", "b", func(m impl) error {
			return m.Convolve(a, []xp.DoubleDouble{nan}, make([]xp.DoubleDouble, 3), scratch(func() (int, error) { return m.ConvolveScratchLen(3, 1) }))
		}},
		{"convolve short out", "out", func(m impl) error {
			return m.Convolve(a, b, make([]xp.DoubleDouble, 5), scratch(func() (int, error) { return m.ConvolveScratchLen(3, 4) }))
		}},
		{"convolve short scratch", "scratch", func(m impl) error {
			sc := scratch(func() (int, error) { return m.ConvolveScratchLen(3, 4) })
			return m.Convolve(a, b, make([]xp.DoubleDouble, 6), sc[:len(sc)-1])
		}},
		{"czt infinite start", "start", func(m impl) error {
			return m.Czt(x, math.Inf(1), 0.1, make([]xp.ComplexDouble, 4), scratch(func() (int, error) { return m.CztScratchLen(4, 4) }))
		}},
		{"czt nan step", "step", func(m impl) error {
			return m.Czt(x, 0, math.NaN(), make([]xp.ComplexDouble, 4), scratch(func() (int, error) { return m.CztScratchLen(4, 4) }))
		}},
		{"czt nil out", "out", func(m impl) error {
			return m.Czt(x, 0, 0.1, nil, scratch(func() (int, error) { return m.CztScratchLen(4, 4) }))
		}},
		{"deconvolve zero kernel", "h", func(m impl) error {
			_, err := m.Deconvolve(b, zeros, make([]xp.DoubleDouble, 4), scratch(func() (int, error) { return m.DeconvolveScratchLen(4) }))
			return err
		}},
		{"deconvolve short h", "h", func(m impl) error {
			_, err := m.Deconvolve(b, b[:3], make([]xp.DoubleDouble, 4), scratch(func() (int, error) { return m.DeconvolveScratchLen(4) }))
			return err
		}},
		{"fft_u bad std_dev", "std_dev", func(m impl) error {
			return m.FftU(x, xp.DirectionForward, [][2]float64{{1, 1}, {1, 1}}, make([]xp.ComplexDouble, 4), make([]xp.ComplexVariance, 4), scratch(func() (int, error) { return m.FftScratchLen(4) }))
		}},
		{"convolve_u negative std_dev_a", "std_dev_a", func(m impl) error {
			return m.ConvolveU(a, b, []float64{-1}, []float64{1}, make([]xp.DoubleDouble, 6), make([]float64, 6), scratch(func() (int, error) { return m.ConvolveScratchLen(3, 4) }))
		}},
		{"deconvolve_u wrong std_dev", "std_dev", func(m impl) error {
			_, err := m.DeconvolveU(b, b, []float64{1, 1}, make([]xp.DoubleDouble, 4), make([]float64, 4), scratch(func() (int, error) { return m.DeconvolveScratchLen(4) }))
			return err
		}},
		{"unit zero n", "n", func(m impl) error { _, err := m.Unit(1, 0); return err }},
	})
}

func checkInvalid(t *testing.T, cases []invalidCase) {
	t.Helper()
	for _, c := range cases {
		g, e := c.run(goImpl), c.run(cImpl)
		if g == nil || e == nil {
			t.Errorf("%s: go error %v, cgo error %v", c.name, g, e)
			continue
		}
		if kindName(g) != kindName(e) {
			t.Errorf("%s: go gives %q, cgo gives %q", c.name, kindName(g), kindName(e))
		}
		if !strings.HasSuffix(kindName(e), ":"+c.want) {
			t.Errorf("%s: cgo gives %q, want the name %q", c.name, kindName(e), c.want)
		}
	}
}

func TestConcurrentCallsKeepTheirOwnValueOrError(t *testing.T) {
	const goroutines, rounds = 8, 200
	type job struct {
		n    int
		x    []xp.ComplexDouble
		want []float64
	}
	r := rng(777)
	jobs := make([]job, goroutines)
	for g := range jobs {
		n := g + 3
		x := r.cx(n)
		out := make([]xp.ComplexDouble, n)
		sc := scratch(func() (int, error) { return FftScratchLen(n) })
		if err := Fft(x, xp.DirectionForward, out, sc); err != nil {
			t.Fatal(err)
		}
		jobs[g] = job{n: n, x: x, want: flatCx(out)}
	}
	var wg sync.WaitGroup
	for g := range goroutines {
		wg.Add(1)
		go func() {
			defer wg.Done()
			j := jobs[g]
			a, b := r2(make([]xp.DoubleDouble, 1), j.n), r2(make([]xp.DoubleDouble, 1), j.n)
			for range rounds {
				switch g % 4 {
				case 0, 2: // a valid call
					out := make([]xp.ComplexDouble, j.n)
					sc := scratch(func() (int, error) { return FftScratchLen(j.n) })
					if err := Fft(j.x, xp.DirectionForward, out, sc); err != nil || !sameBits(flatCx(out), j.want) {
						t.Errorf("goroutine %d: error %v or a value of another call", g, err)
						return
					}
				case 1: // an invalid call: no a
					err := Convolve(nil, b, make([]xp.DoubleDouble, j.n), scratch(func() (int, error) { return ConvolveScratchLen(j.n, j.n) }))
					if kindName(err) != "invalid_input:a" {
						t.Errorf("goroutine %d: got %v", g, err)
						return
					}
				default: // an invalid call: out too short for its own length
					err := Convolve(a, b, make([]xp.DoubleDouble, j.n), scratch(func() (int, error) { return ConvolveScratchLen(j.n, j.n) }))
					if kindName(err) != "length:out" {
						t.Errorf("goroutine %d: got %v", g, err)
						return
					}
				}
			}
		}()
	}
	wg.Wait()
}

func firstRow(b *testing.B, function string) row {
	b.Helper()
	return rows(b, function)[0]
}

func benchScratch(b *testing.B, m impl) {
	r := firstRow(b, "convolve")
	na, nb := len(list(r.Args[0]))/2, len(list(r.Args[1]))/2
	b.ResetTimer()
	for range b.N {
		if _, err := m.ConvolveScratchLen(na, nb); err != nil {
			b.Fatal(err)
		}
	}
}

func benchUnit(b *testing.B, m impl) {
	r := firstRow(b, "unit")
	k, _ := strconv.ParseUint(r.Args[0], 10, 64)
	n, _ := strconv.ParseUint(r.Args[1], 10, 64)
	b.ResetTimer()
	for range b.N {
		if _, err := m.Unit(k, n); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkConvolveScratchLenGo(b *testing.B)  { benchScratch(b, goImpl) }
func BenchmarkConvolveScratchLenCgo(b *testing.B) { benchScratch(b, cImpl) }
func BenchmarkUnitGo(b *testing.B)                { benchUnit(b, goImpl) }
func BenchmarkUnitCgo(b *testing.B)               { benchUnit(b, cImpl) }

// TestFreshTransformBits checks new inputs, not rows from the fixture file.
func TestFreshTransformBits(t *testing.T) {
	random := rng(0x7135a9d284c6e80f)
	text := func(values []float64) string {
		parts := make([]string, len(values))
		for i, value := range values {
			parts[i] = strconv.FormatFloat(value, 'g', -1, 64)
		}
		return strings.Join(parts, ",")
	}
	for i := 0; i < 50; i++ {
		n := 2 + i%15
		realInput := text(flatDD(random.dd(n)))
		complexInput := text(flatCx(random.cx(n)))
		kernel := make([]xp.DoubleDouble, n)
		kernel[0] = xp.One()
		kernel[1] = xp.FromFloat64(0.125)
		inputs := map[string][]string{
			"dft":        {"-1", complexInput},
			"rfft":       {realInput},
			"convolve":   {realInput, text(flatDD(random.dd(3)))},
			"czt":        {"0.125", "0.0625", "7", complexInput},
			"deconvolve": {realInput, text(flatDD(kernel))},
		}
		for _, shape := range shapes() {
			args, ok := inputs[shape.function]
			if !ok {
				continue
			}
			r := row{Args: args}
			g, c := shape.run(goImpl, r), shape.run(cImpl, r)
			if g.err != nil || c.err != nil {
				t.Fatalf("%s point %d: Go %v, C %v", shape.function, i, g.err, c.err)
			}
			if !sameBits(g.vals, c.vals) {
				t.Fatalf("%s point %d: value bits differ", shape.function, i)
			}
			// The f64 factor uses different hypot implementations in Go and Rust.
			// Allow one relative f64 epsilon; double-double value bits stay exact.
			if shape.factor && math.Abs(g.factor-c.factor) > math.Ldexp(1, -52)*c.factor {
				t.Fatalf("%s point %d: args %v; factor bits Go %016x, Rust %016x", shape.function, i, args, math.Float64bits(g.factor), math.Float64bits(c.factor))
			}
			if shape.factor && i == 11 {
				t.Logf("condition factor: Go %.17g, Rust %.17g", g.factor, c.factor)
			}
		}
	}
}
