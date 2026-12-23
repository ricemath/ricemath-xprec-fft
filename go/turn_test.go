package xprecfft

import (
	"errors"
	"math"
	"testing"
)

func TestReplaySqrtFixtures(t *testing.T) {
	replayUnary(t, "sqrt", DoubleDouble.Sqrt)
}

func TestReplayComplexDoubleUnitFixtures(t *testing.T) {
	if rep := replayUnit(t, "unit", Unit); rep.Rows <= 20 {
		t.Errorf("only %d rows", rep.Rows)
	}
}

func TestComplexDoubleUnitCircleProperty(t *testing.T) {
	state := uint64(0x123456789abcdef0)
	next := func() uint64 {
		state = state*6364136223846793005 + 1442695040888963407
		return state >> 11
	}
	for i := range 2000 {
		var n uint64
		if i%2 == 0 {
			n = next()%5000 + 1
		} else {
			n = next() + 1
		}
		k := next()
		w, err := Unit(k, n)
		if err != nil {
			t.Fatal(err)
		}
		sum := w.Re.Mul(w.Re).Add(w.Im.Mul(w.Im)).Sub(One())
		if math.Abs(sum.Hi()) > math.Ldexp(1, -100) {
			t.Fatalf("%d %d: %g", k, n, sum.Hi())
		}
	}
}

func TestComplexDoubleUnitSymmetriesAreExactAtQuarterTurns(t *testing.T) {
	table := [][2]float64{{1, 0}, {0, 1}, {-1, 0}, {0, -1}}
	for q, want := range table {
		w, err := Unit(uint64(q)*5, 20)
		if err != nil || w.Re.Hi() != want[0] || w.Im.Hi() != want[1] {
			t.Errorf("q %d: %v %v", q, w, err)
		}
	}
	w, err := Unit(math.MaxUint64, math.MaxUint64)
	if err != nil || w.Re.Hi() != 1 {
		t.Errorf("max: %v %v", w, err)
	}
}

func TestComplexDoubleBadInputGivesAnErrorThatNamesTheArgument(t *testing.T) {
	var in *InvalidInputError
	_, err := Unit(3, 0)
	if !errors.As(err, &in) || in.Name != "n" {
		t.Errorf("unit: %v", err)
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
		_, err := FromFloat64(bad).Sqrt()
		if !errors.As(err, &in) || in.Name != "self" {
			t.Errorf("sqrt %v: %v", bad, err)
		}
	}
	if z, err := Zero().Sqrt(); err != nil || z != Zero() {
		t.Errorf("sqrt 0: %v %v", z, err)
	}
}

func TestComplexDoubleFillRootsHasTheBitsOfUnit(t *testing.T) {
	for n := 1; n <= 200; n++ {
		tw := make([]ComplexDouble, n)
		fillRoots(tw)
		for k, got := range tw {
			want, _ := Unit(uint64(k), uint64(n))
			if got != want {
				t.Fatalf("n %d k %d", n, k)
			}
		}
	}
}
