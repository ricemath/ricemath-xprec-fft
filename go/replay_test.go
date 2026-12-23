package xprecfft

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-xprec-fft/go/internal/fixture"
)

// The helpers of this file port tests/common/mod.rs and the replay loops of the
// Rust tests. The constants are those of the Rust tests: 2^-102 for the four
// operations and 2^-100 for the other functions; no tolerance is widened.

const fixturePath = "../tests/fixtures/values.tsv"

// tb is the part of testing.TB that the replay uses; a test can pass a recorder.
type tb interface {
	Helper()
	Errorf(format string, args ...any)
	Fatalf(format string, args ...any)
	Logf(format string, args ...any)
}

// row is one row of values.tsv.
type row struct {
	Args  []string // the arguments, split at ';'
	Error string   // empty, or the kind of the error
	Value string   // the expected value
	Scale string   // the size for an error limit, or empty
}

// report is the result of one replay.
type report struct {
	Function string
	Rows     int      // the number of rows replayed
	Failed   []string // the rows that failed, with the reason
	Errors   int      // the number of error rows
	Worst    float64  // the largest error of the value rows
}

// outcome is what a shape function gives for one row.
type outcome struct {
	gap, limit float64 // the error and its limit
	err        error   // the error that the function under test gave
}

// rows gives the rows of one function, with the checks of the Rust rows().
func rows(t tb, function string) []row {
	t.Helper()
	table, err := fixture.Read(fixturePath)
	if err != nil {
		t.Fatalf("%v", err)
		return nil
	}
	fc, ac, ec, vc, sc := table.Col("function"), table.Col("args"), table.Col("error"), table.Col("value"), table.Col("scale")
	var found []row
	for _, f := range table.Rows {
		if f[fc] != function {
			continue
		}
		r := row{Args: strings.Split(f[ac], ";"), Error: f[ec], Value: f[vc], Scale: f[sc]}
		whole := len(r.Args) > 0 && r.Args[0] != "" && (r.Error == "" || r.Value == "") && !strings.Contains(r.Scale, ";")
		if !whole {
			t.Fatalf("bad fixture row of %s: %v", function, f)
			return nil
		}
		found = append(found, r)
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// list gives the items of a list with commas; empty items are skipped.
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

// kindOf gives the sentinel of an error kind of the fixture.
func kindOf(kind string) error {
	switch kind {
	case "invalid_input":
		return ErrInvalidInput
	case "length":
		return ErrLength
	case "overflow":
		return ErrOverflow
	case "write":
		return ErrWrite
	}
	return nil
}

// errorMatches checks an error row: the kind, and the input name when the
// field is "kind:name".
func errorMatches(err error, spec string) bool {
	kind, name, hasName := strings.Cut(spec, ":")
	want := kindOf(kind)
	if err == nil || want == nil || !errors.Is(err, want) {
		return false
	}
	if !hasName {
		return true
	}
	var in *InvalidInputError
	var ln *LengthError
	switch {
	case errors.As(err, &in):
		return in.Name == name
	case errors.As(err, &ln):
		return ln.Name == name
	}
	return false
}

// replay runs check on every row of function and reports all failures in one
// Errorf that starts with "failed rows". It fails when the function has no row.
func replay(t tb, function string, check func(r row) outcome) report {
	t.Helper()
	rep := report{Function: function}
	for _, r := range rows(t, function) {
		rep.Rows++
		o := check(r)
		switch {
		case r.Error != "":
			rep.Errors++
			if !errorMatches(o.err, r.Error) {
				rep.Failed = append(rep.Failed, fmt.Sprintf("%s %v: error %v, want %s", function, r.Args, o.err, r.Error))
			}
		case o.err != nil:
			rep.Failed = append(rep.Failed, fmt.Sprintf("%s %v: unexpected error %v", function, r.Args, o.err))
		default:
			rep.Worst = math.Max(rep.Worst, o.gap)
			if !(o.gap <= o.limit) {
				rep.Failed = append(rep.Failed, fmt.Sprintf("%s %v: error %g above limit %g", function, r.Args, o.gap, o.limit))
			}
		}
	}
	t.Logf("replay %s: rows %d, error rows %d, worst error %g, failed %d", function, rep.Rows, rep.Errors, rep.Worst, len(rep.Failed))
	if len(rep.Failed) > 0 {
		t.Errorf("failed rows (%d of %d):\n%s", len(rep.Failed), rep.Rows, strings.Join(rep.Failed, "\n"))
	}
	return rep
}

// gapOf gives (got.hi - hi) + (got.lo - lo), the error of the Rust tests.
func gapOf(got DoubleDouble, hi, lo float64) float64 {
	return math.Abs((got.Hi() - hi) + (got.Lo() - lo))
}

// replayBinary replays a function of two double-doubles. Limit: |value| 2^-102.
func replayBinary(t tb, function string, f func(a, b DoubleDouble) DoubleDouble) report {
	t.Helper()
	return replay(t, function, func(r row) outcome {
		v, e := list(r.Args[0]), list(r.Value)
		got := f(NewDoubleDouble(v[0], v[1]), NewDoubleDouble(v[2], v[3]))
		return outcome{gap: gapOf(got, e[0], e[1]), limit: math.Abs(e[0]) * math.Ldexp(1, -102)}
	})
}

// replayUnary replays a function of one double-double. Limit: scale |value| 2^-100.
func replayUnary(t tb, function string, f func(a DoubleDouble) (DoubleDouble, error)) report {
	t.Helper()
	return replay(t, function, func(r row) outcome {
		v, e := list(r.Args[0]), list(r.Value)
		scale, _ := strconv.ParseFloat(r.Scale, 64)
		got, err := f(NewDoubleDouble(v[0], v[1]))
		return outcome{gap: gapOf(got, e[0], e[1]), limit: scale * math.Abs(e[0]) * math.Ldexp(1, -100), err: err}
	})
}

// replayUnit replays a function of two integers that gives a complex number. Limit: scale 2^-100.
func replayUnit(t tb, function string, f func(k, n uint64) (ComplexDouble, error)) report {
	t.Helper()
	return replay(t, function, func(r row) outcome {
		k, _ := strconv.ParseUint(r.Args[0], 10, 64)
		n, _ := strconv.ParseUint(r.Args[1], 10, 64)
		e := list(r.Value)
		scale, _ := strconv.ParseFloat(r.Scale, 64)
		w, err := f(k, n)
		g := math.Max(gapOf(w.Re, e[0], e[1]), gapOf(w.Im, e[2], e[3]))
		return outcome{gap: g, limit: scale * math.Ldexp(1, -100), err: err}
	})
}

// complexList reads lists of four numbers: hi and lo of re, hi and lo of im.
func complexList(v []float64) []ComplexDouble {
	out := make([]ComplexDouble, 0, len(v)/4)
	for i := 0; i+3 < len(v); i += 4 {
		out = append(out, ComplexDouble{Re: NewDoubleDouble(v[i], v[i+1]), Im: NewDoubleDouble(v[i+2], v[i+3])})
	}
	return out
}

// compareComplex gives the largest error of out against the expected list.
func compareComplex(out, want []ComplexDouble) float64 {
	if len(out) != len(want) {
		return math.Inf(1)
	}
	worst := 0.0
	for k, y := range out {
		w := want[k]
		worst = math.Max(worst, math.Max(gapOf(y.Re, w.Re.Hi(), w.Re.Lo()), gapOf(y.Im, w.Im.Hi(), w.Im.Lo())))
	}
	return worst
}

// replayDft replays a transform of a complex list. The first argument is the
// sign, -1 for forward. The fixture has no factor: f gives the transform
// without the 1 / n of the inverse. Limit: scale 2^-100.
func replayDft(t tb, function string, f func(x []ComplexDouble, d Direction) ([]ComplexDouble, error)) report {
	t.Helper()
	return replay(t, function, func(r row) outcome {
		d := DirectionInverse
		if r.Args[0] == "-1" {
			d = DirectionForward
		}
		scale, _ := strconv.ParseFloat(r.Scale, 64)
		out, err := f(complexList(list(r.Args[1])), d)
		return outcome{gap: compareComplex(out, complexList(list(r.Value))), limit: scale * math.Ldexp(1, -100), err: err}
	})
}

// replayRfft replays a transform of a real list. Limit: scale 2^-100.
func replayRfft(t tb, function string, f func(x []DoubleDouble) ([]ComplexDouble, error)) report {
	t.Helper()
	return replay(t, function, func(r row) outcome {
		v := list(r.Args[0])
		x := make([]DoubleDouble, 0, len(v)/2)
		for i := 0; i+1 < len(v); i += 2 {
			x = append(x, NewDoubleDouble(v[i], v[i+1]))
		}
		scale, _ := strconv.ParseFloat(r.Scale, 64)
		out, err := f(x)
		return outcome{gap: compareComplex(out, complexList(list(r.Value))), limit: scale * math.Ldexp(1, -100), err: err}
	})
}
