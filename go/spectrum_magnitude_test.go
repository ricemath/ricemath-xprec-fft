package xprecfft

import (
	"math"
	"testing"
)

func TestSpectrumMagnitudeScaling(t *testing.T) {
	for _, exponent := range []int{-1070, -500, 0, 500, 1000} {
		x, y := math.Ldexp(3, exponent), math.Ldexp(4, exponent)
		want := math.Ldexp(5, exponent)
		for _, pair := range [][2]float64{{x, y}, {y, x}, {-x, y}, {x, -y}} {
			if got := spectrumMagnitude(pair[0], pair[1]); math.Float64bits(got) != math.Float64bits(want) {
				t.Fatalf("exponent %d: got %016x, want %016x", exponent, math.Float64bits(got), math.Float64bits(want))
			}
		}
	}
	for _, pair := range [][2]float64{{0, 0}, {1, 0}, {1, math.SmallestNonzeroFloat64}, {math.MaxFloat64, math.SmallestNonzeroFloat64}} {
		if got := spectrumMagnitude(pair[0], pair[1]); math.Float64bits(got) != math.Float64bits(pair[0]) {
			t.Fatalf("%v: got %016x", pair, math.Float64bits(got))
		}
	}
}
