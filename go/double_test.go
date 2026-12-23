package xprecfft

import (
	"fmt"
	"strings"
	"testing"
)

// recorder is a tb that keeps the messages.
type recorder struct {
	errors, fatals []string
}

func (r *recorder) Helper()                       {}
func (r *recorder) Logf(string, ...any)           {}
func (r *recorder) Errorf(f string, a ...any)     { r.errors = append(r.errors, fmt.Sprintf(f, a...)) }
func (r *recorder) Fatalf(f string, a ...any)     { r.fatals = append(r.fatals, fmt.Sprintf(f, a...)) }

func TestReplayDoubleDoubleFourOperationsReplayTheFixtures(t *testing.T) {
	ops := map[string]func(a, b DoubleDouble) DoubleDouble{
		"add": DoubleDouble.Add, "sub": DoubleDouble.Sub, "mul": DoubleDouble.Mul, "div": DoubleDouble.Div,
	}
	for name, run := range ops {
		if rep := replayBinary(t, name, run); rep.Rows <= 80 {
			t.Errorf("%s: only %d rows", name, rep.Rows)
		}
	}
}

func TestReplayDoubleDoubleChangedValueFails(t *testing.T) {
	rec := &recorder{}
	replayBinary(rec, "add", func(a, b DoubleDouble) DoubleDouble {
		return a.Add(b).Mul(FromFloat64(1 + 1e-6))
	})
	if len(rec.errors) != 1 || !strings.HasPrefix(rec.errors[0], "failed rows") {
		t.Fatalf("errors %q", rec.errors)
	}
}

func TestReplayDoubleDoubleFunctionWithoutRowFails(t *testing.T) {
	rec := &recorder{}
	rows(rec, "no_such_function")
	if len(rec.fatals) != 1 || !strings.Contains(rec.fatals[0], "no fixture rows") {
		t.Fatalf("fatals %q", rec.fatals)
	}
}

func TestReplayDoubleDoubleErrorRowsMatchByKindAndName(t *testing.T) {
	e := &InvalidInputError{Name: "n", Reason: "r"}
	cases := []struct {
		err  error
		spec string
		want bool
	}{
		{e, "invalid_input", true}, {e, "invalid_input:n", true}, {e, "invalid_input:x", false},
		{e, "length", false}, {nil, "length", false}, {&LengthError{Name: "out"}, "length:out", true},
		{&OverflowError{}, "overflow", true},
	}
	for _, c := range cases {
		if got := errorMatches(c.err, c.spec); got != c.want {
			t.Errorf("%v %s: %v", c.err, c.spec, got)
		}
	}
}

func TestDoubleDoubleResultOutOfRangeIsNotFinite(t *testing.T) {
	big := FromFloat64(1e200)
	if big.Mul(big).IsFinite() {
		t.Error("big*big finite")
	}
	if One().Div(Zero()).IsFinite() {
		t.Error("1/0 finite")
	}
	if !(big.Hi() > One().Hi()) {
		t.Error("big not above one")
	}
	x := NewDoubleDouble(1, 1e-20)
	if x.Hi() != 1 || x.Lo() != 1e-20 || x.Sub(One()).Hi() != 1e-20 {
		t.Error("new, hi, lo")
	}
}
