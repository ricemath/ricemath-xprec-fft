package xprecfft

import (
	"errors"
	"math"
	"os"
	"sort"
	"strconv"
	"strings"
	"testing"
)

func decScratch(t *testing.T, n int) []ComplexDouble {
	t.Helper()
	l, err := DeconvolveScratchLen(n)
	if err != nil {
		t.Fatal(err)
	}
	return make([]ComplexDouble, l)
}

// kernel is large at the centre, so its spectrum has no zero.
func kernel(n int, seed uint64) []DoubleDouble {
	s := seed
	out := make([]DoubleDouble, n)
	for i := range out {
		v := 0.0
		if i == 0 {
			v = 3 * float64(n)
		}
		hi := v + random(&s)
		out[i] = NewDoubleDouble(hi, random(&s)*1e-17)
	}
	return out
}

// circular gives the circular convolution by the direct sum.
func circular(h, x []DoubleDouble) []DoubleDouble {
	n := len(h)
	out := make([]DoubleDouble, n)
	for k := range out {
		acc := Zero()
		for i := range x {
			acc = acc.Add(h[(k+n-i)%n].Mul(x[i]))
		}
		out[k] = acc
	}
	return out
}

func TestDeconvolveReplaysTheFixtures(t *testing.T) {
	rep := replay(t, "deconvolve", func(r row) outcome {
		y, h := ddList(list(r.Args[0])), ddList(list(r.Args[1]))
		e := list(r.Value)
		scale, _ := strconv.ParseFloat(r.Scale, 64)
		out := make([]DoubleDouble, len(y))
		sc := make([]ComplexDouble, 0)
		if l, err := DeconvolveScratchLen(len(y)); err == nil {
			sc = make([]ComplexDouble, l)
		}
		factor, err := Deconvolve(y, h, out, sc)
		if err != nil || len(e) != len(out) || math.Abs(factor/scale-1) >= 1e-6 {
			return outcome{err: err, gap: math.Inf(1)}
		}
		worst := 0.0
		for k, v := range out {
			worst = math.Max(worst, gapOf(v, e[k], 0))
		}
		return outcome{gap: worst, limit: scale * math.Ldexp(1, -100)}
	})
	if rep.Rows != 3 {
		t.Errorf("deconvolve rows %d, want 3", rep.Rows)
	}
}

func TestConvolutionOfTheResultWithHGivesYBack(t *testing.T) {
	for _, n := range []int{1, 2, 3, 5, 7, 12, 17, 30, 33, 50} {
		h := kernel(n, 11+u64(n))
		s := 99 + u64(n)
		y := make([]DoubleDouble, n)
		for i := range y {
			hi := random(&s)
			y[i] = NewDoubleDouble(hi, random(&s)*1e-17)
		}
		out := make([]DoubleDouble, n)
		factor, err := Deconvolve(y, h, out, decScratch(t, n))
		if err != nil {
			t.Fatal(err)
		}
		lim := factor * math.Ldexp(1, -95) * 4 * float64(n*n)
		for k, b := range circular(h, out) {
			if g := gapOf(b, y[k].Hi(), y[k].Lo()); g > lim {
				t.Fatalf("n %d k %d: error %g above %g", n, k, g, lim)
			}
		}
	}
}

func TestLinearConvolveAgreesWithTheCircularForm(t *testing.T) {
	n := 8
	h, x := kernel(n, 5), kernel(n, 6)
	lin := make([]DoubleDouble, 2*n-1)
	if err := Convolve(h, x, lin, convScratch(t, n, n)); err != nil {
		t.Fatal(err)
	}
	wrapped := make([]DoubleDouble, n)
	for k := range wrapped {
		wrapped[k] = lin[k]
		if k+n < len(lin) {
			wrapped[k] = wrapped[k].Add(lin[k+n])
		}
	}
	out := make([]DoubleDouble, n)
	if _, err := Deconvolve(wrapped, h, out, decScratch(t, n)); err != nil {
		t.Fatal(err)
	}
	for k, a := range out {
		if g := gapOf(a, x[k].Hi(), x[k].Lo()); g >= 1e-25 {
			t.Errorf("k %d: error %g", k, g)
		}
	}
}

func TestDeconvolveErrorsNameTheArgumentAndNothingPanics(t *testing.T) {
	h, y := kernel(4, 1), kernel(4, 2)
	out := make([]DoubleDouble, 4)
	sc := decScratch(t, 4)
	badY := append([]DoubleDouble(nil), y...)
	badY[1] = FromFloat64(math.NaN())
	badH := append([]DoubleDouble(nil), h...)
	badH[2] = FromFloat64(math.Inf(1))
	call := func(y, h, out []DoubleDouble, sc []ComplexDouble) error {
		_, err := Deconvolve(y, h, out, sc)
		return err
	}
	checkNames(t, "deconvolve", []named{
		{"y", call(nil, h, out, sc)},
		{"h", call(y, nil, out, sc)},
		{"h", call(y, h[:3], out, sc)},
		{"out", call(y, h, out[:3], sc)},
		{"scratch", call(y, h, out, sc[:4])},
		{"y", call(badY, h, out, sc)},
		{"h", call(y, badH, out, sc)},
	})
	if _, err := DeconvolveScratchLen(0); err == nil {
		t.Error("DeconvolveScratchLen(0) has no error")
	}
}

func TestAZeroInTheSpectrumOfHNamesH(t *testing.T) {
	zero := make([]DoubleDouble, 4)
	y := kernel(4, 2)
	out := []DoubleDouble{FromFloat64(7), FromFloat64(7), FromFloat64(7), FromFloat64(7)}
	_, err := Deconvolve(y, zero, out, decScratch(t, 4))
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "h" {
		t.Errorf("zero h: %v", err)
	}
	for _, v := range out {
		if v.Hi() != 7 {
			t.Errorf("out changed: %v", out)
		}
	}
	ones := []DoubleDouble{One(), One(), One(), One()}
	_, err = Deconvolve(y, ones, out, decScratch(t, 4))
	if !errors.As(err, &in) || in.Name != "h" {
		t.Errorf("ones h: %v", err)
	}
}

// checkKernelVariance compares the variances with the direct sum over the
// kernel g of the map y -> x: the response to a unit sample.
func checkKernelVariance(t *testing.T, h []DoubleDouble, sd, variance []float64) {
	t.Helper()
	n := len(h)
	g := make([][]float64, n)
	for j := range g {
		unit := make([]DoubleDouble, n)
		unit[j] = One()
		o := make([]DoubleDouble, n)
		if _, err := Deconvolve(unit, h, o, decScratch(t, n)); err != nil {
			t.Fatal(err)
		}
		g[j] = make([]float64, n)
		for k, v := range o {
			g[j][k] = v.Hi()
		}
	}
	for k := range variance {
		want := 0.0
		for j := range g {
			p := g[j][k] * sd[j]
			want += p * p
		}
		if math.Abs(variance[k]-want) > 1e-9*want+1e-300 {
			t.Errorf("n %d k %d: %g %g", n, k, variance[k], want)
		}
	}
}

func TestVariancesAgreeWithTheDirectSumAndValuesHaveTheSameBits(t *testing.T) {
	for _, n := range []int{1, 2, 5, 8, 13, 24} {
		h, y := kernel(n, 40+u64(n)), kernel(n, 80+u64(n))
		s := 7 + u64(n)
		sd := make([]float64, n)
		for i := range sd {
			sd[i] = math.Abs(random(&s)) + 0.1
		}
		plain, with := make([]DoubleDouble, n), make([]DoubleDouble, n)
		variance := make([]float64, n)
		f1, err := Deconvolve(y, h, plain, decScratch(t, n))
		if err != nil {
			t.Fatal(err)
		}
		f2, err := DeconvolveU(y, h, sd, with, variance, decScratch(t, n))
		if err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(f1) != math.Float64bits(f2) {
			t.Errorf("n %d: factors differ", n)
		}
		for k := range plain {
			if !sameBits(plain[k], with[k]) {
				t.Errorf("n %d k %d: values differ", n, k)
			}
		}
		checkKernelVariance(t, h, sd, variance)
		zeros := make([]float64, n)
		if _, err := DeconvolveU(y, h, []float64{0}, with, zeros, decScratch(t, n)); err != nil {
			t.Fatal(err)
		}
		for _, v := range zeros {
			if v != 0 {
				t.Errorf("n %d: variance %g with zero std_dev", n, v)
			}
		}
	}
}

func TestABadStdDevNamesStdDev(t *testing.T) {
	h, y := kernel(4, 1), kernel(4, 2)
	out := make([]DoubleDouble, 4)
	variance := make([]float64, 4)
	sc := decScratch(t, 4)
	for _, bad := range [][]float64{{-1}, {math.NaN()}, {math.Inf(1), math.Inf(1), math.Inf(1), math.Inf(1)}, {1, 1}, nil} {
		_, err := DeconvolveU(y, h, bad, out, variance, sc)
		if err == nil || nameOf(t, err) != "std_dev" {
			t.Errorf("%v: %v", bad, err)
		}
	}
	_, err := DeconvolveU(y, h, []float64{1}, out, variance[:3], sc)
	var ln *LengthError
	if !errors.As(err, &ln) || ln.Name != "variance" {
		t.Errorf("short variance: %v", err)
	}
}

// goFunctions maps each public Rust function of src/lib.rs to its Go port.
var goFunctions = map[string]any{
	"unit":                   Unit,
	"fft":                    Fft,
	"fft_scratch_len":        FftScratchLen,
	"fft_u":                  FftU,
	"irfft":                  Irfft,
	"rfft":                   Rfft,
	"rfft_u":                 RfftU,
	"convolve":               Convolve,
	"convolve_scratch_len":   ConvolveScratchLen,
	"convolve_u":             ConvolveU,
	"czt":                    Czt,
	"czt_scratch_len":        CztScratchLen,
	"czt_u":                  CztU,
	"deconvolve":             Deconvolve,
	"deconvolve_scratch_len": DeconvolveScratchLen,
	"deconvolve_u":           DeconvolveU,
}

// rustFunctions reads the hand-written function exports of lib.rs.
func rustFunctions(t *testing.T) []string {
	t.Helper()
	text, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	return parseRustFunctions(string(text))
}

func parseRustFunctions(text string) []string {
	skip := map[string]bool{"Error": true, "ComplexDouble": true, "ComplexVariance": true, "Direction": true, "DoubleDouble": true, "ExactNumber": true, "Fraction": true}
	var names []string
	var statement string
	for _, line := range strings.Split(text, "\n") {
		line = strings.TrimSpace(line)
		if statement == "" && !strings.HasPrefix(line, "pub use ") {
			continue
		}
		statement += " " + line
		if !strings.Contains(line, ";") {
			continue
		}
		_, items, _ := strings.Cut(statement, "::")
		statement = ""
		items = strings.NewReplacer("{", "", "}", "", ";", "").Replace(items)
		for _, name := range strings.Split(items, ",") {
			if name = strings.TrimSpace(name); name != "" && !skip[name] &&
				!strings.HasSuffix(name, "_f32") && !strings.HasSuffix(name, "_ratio") {
				names = append(names, name)
			}
		}
	}
	sort.Strings(names)
	return names
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	names := rustFunctions(t)
	if len(names) != len(goFunctions) {
		t.Errorf("lib.rs has %d functions %v, the map has %d", len(names), names, len(goFunctions))
	}
	for _, name := range names {
		if f, ok := goFunctions[name]; !ok || f == nil {
			t.Errorf("the Rust function %s has no Go function", name)
		}
	}
	listed := map[string]bool{}
	for _, name := range names {
		listed[name] = true
	}
	for name := range goFunctions {
		if !listed[name] {
			t.Errorf("the map has %s, which lib.rs does not export", name)
		}
	}
	t.Logf("Rust functions: %d, Go functions: %d", len(names), len(goFunctions))
}

// TestRustFunctionExports keeps generated forms out of the hand-written API check.
func TestRustFunctionExports(t *testing.T) {
	for _, tc := range []struct {
		name string
		text string
		want string
	}{
		{"single line", "pub use turn::{ComplexDouble, unit};", "unit"},
		{"multiline", "pub use products::{\n convolve, czt, czt_f32, czt_ratio,\n};", "convolve,czt"},
		{"generated forms", "pub use unfold::{deconvolve, deconvolve_f32, deconvolve_ratio, deconvolve_u};", "deconvolve,deconvolve_u"},
		{"plain functions retained", "pub use example::{new_function, fft_u};", "fft_u,new_function"},
		{"types and comments", "// pub use example::{hidden};\npub use number::{ExactNumber, Fraction};", ""},
	} {
		t.Run(tc.name, func(t *testing.T) {
			if got := strings.Join(parseRustFunctions(tc.text), ","); got != tc.want {
				t.Errorf("functions = %q, want %q", got, tc.want)
			}
		})
	}
}
