package xprecfft

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-xprec-fft/go/internal/fixture"
)

const values = "../tests/fixtures/values.tsv"

func TestVersionMatchesCargo(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version\s*=\s*"([^"]+)"`).FindSubmatch(b)
	if m == nil {
		t.Fatal("no version line")
	}
	if string(m[1]) != Version {
		t.Fatalf("Version %q, Cargo.toml %q", Version, m[1])
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err  error
		is   error
		text string
	}{
		{&InvalidInputError{Name: "n", Reason: "bad"}, ErrInvalidInput, "n: bad"},
		{&LengthError{Name: "x", Expected: 4, Found: 3}, ErrLength, "x: length 3, expected 4"},
		{&OverflowError{Function: "f"}, ErrOverflow, "f: the value does not fit"},
		{&WriteError{}, ErrWrite, "the writer reported an error"},
	}
	sentinels := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	for _, c := range cases {
		wrapped := fmt.Errorf("ctx: %w", c.err)
		for _, s := range sentinels {
			if got := errors.Is(wrapped, s); got != errors.Is(s, c.is) {
				t.Errorf("%v Is %v = %v", c.err, s, got)
			}
		}
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
	}
	var ii *InvalidInputError
	if !errors.As(fmt.Errorf("w: %w", cases[0].err), &ii) || ii.Name != "n" || ii.Reason != "bad" {
		t.Error("As InvalidInputError")
	}
	var le *LengthError
	if !errors.As(fmt.Errorf("w: %w", cases[1].err), &le) || le.Expected != 4 || le.Found != 3 {
		t.Error("As LengthError")
	}
	var oe *OverflowError
	if !errors.As(cases[2].err, &oe) || oe.Function != "f" {
		t.Error("As OverflowError")
	}
	var we *WriteError
	if !errors.As(cases[3].err, &we) {
		t.Error("As WriteError")
	}
}

func TestReader(t *testing.T) {
	tab, err := fixture.Read(values)
	if err != nil {
		t.Fatal(err)
	}
	if len(tab.Rows) != 515 {
		t.Fatalf("rows %d", len(tab.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if fmt.Sprint(tab.Columns) != fmt.Sprint(want) {
		t.Fatalf("columns %v", tab.Columns)
	}
	if tab.Col("value") != 3 || tab.Col("nope") != -1 {
		t.Fatal("Col")
	}
}

func TestReaderHeaderAndBadRow(t *testing.T) {
	p := filepath.Join(t.TempDir(), "a.tsv")
	if err := os.WriteFile(p, []byte("# c\na\tb\n1\t2\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	tab, err := fixture.Read(p)
	if err != nil || fmt.Sprint(tab.Columns) != "[a b]" || len(tab.Rows) != 1 {
		t.Fatalf("%v %v", tab, err)
	}
	if err := os.WriteFile(p, []byte("a\tb\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(p); err == nil {
		t.Fatal("missing field accepted")
	}
}

func TestFloats(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("dash")
	}
	for _, s := range []string{"nan", "inf", "-inf", "1.5"} {
		if _, ok, err := fixture.Float(s); !ok || err != nil {
			t.Fatal(s)
		}
	}
	v, err := fixture.Floats("1,2", ",")
	if err != nil || len(v) != 2 {
		t.Fatal("list")
	}
	if v, err := fixture.Floats("-", ","); err != nil || len(v) != 0 {
		t.Fatal("empty list")
	}
}
