package xprecfft

import (
	"os"
	"strings"
	"testing"
)

const (
	docPath     = "../docs/go.md"
	examplePath = "example_test.go"
	outputMark  = "<!-- expected output of go/example_test.go -->"
)

// goNames are the 16 Go functions of goFunctions.
var goNames = []string{
	"Unit", "Fft", "FftScratchLen", "FftU", "Irfft", "Rfft", "RfftU",
	"Convolve", "ConvolveScratchLen", "ConvolveU", "Czt", "CztScratchLen", "CztU",
	"Deconvolve", "DeconvolveScratchLen", "DeconvolveU",
}

// readFile reads the document (doc true) or the example file (doc false).
func readFile(t *testing.T, doc bool) string {
	t.Helper()
	var b []byte
	var err error
	if doc {
		b, err = os.ReadFile(docPath)
	} else {
		b, err = os.ReadFile(examplePath)
	}
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// markedParts gives the code between each docs:start and docs:end line, with
// the indentation removed.
func markedParts(src string) []string {
	var parts []string
	cur := make([]string, 0, 16)
	in := false
	for _, line := range strings.Split(src, "\n") {
		switch trimmed := strings.TrimSpace(line); {
		case trimmed == "// docs:start":
			in, cur = true, cur[:0]
		case trimmed == "// docs:end":
			if in {
				parts = append(parts, strings.Join(cur, "\n"))
			}
			in = false
		case in:
			cur = append(cur, strings.TrimLeft(line, "\t "))
		}
	}
	return parts
}

// goBlocks gives the text of each go block of the document.
func goBlocks(doc string) []string {
	var blocks []string
	cur := make([]string, 0, 16)
	in := false
	for _, line := range strings.Split(doc, "\n") {
		switch {
		case !in && line == "```go":
			in, cur = true, cur[:0]
		case in && line == "```":
			blocks = append(blocks, strings.Join(cur, "\n"))
			in = false
		case in:
			cur = append(cur, strings.TrimLeft(line, "\t "))
		}
	}
	return blocks
}

// outputLines gives the lines of the Output blocks of the marked examples.
func outputLines(src string) []string {
	var out []string
	for _, ex := range strings.Split(src, "\nfunc ")[1:] {
		if !strings.Contains(ex, "// docs:start") {
			continue
		}
		in := false
		for _, line := range strings.Split(ex, "\n") {
			trimmed := strings.TrimSpace(line)
			if trimmed == "// Output:" {
				in = true
				continue
			}
			if in && strings.HasPrefix(trimmed, "// ") {
				out = append(out, strings.TrimPrefix(trimmed, "// "))
			}
		}
	}
	return out
}

// textAfterMarker gives the lines of the text block after the marker line.
func textAfterMarker(doc string) ([]string, bool) {
	_, rest, ok := strings.Cut(doc, outputMark+"\n")
	if !ok {
		return nil, false
	}
	rest, ok = strings.CutPrefix(rest, "```text\n")
	if !ok {
		return nil, false
	}
	body, _, ok := strings.Cut(rest, "\n```")
	return strings.Split(body, "\n"), ok
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readFile(t, true)
	src := readFile(t, false)
	parts := markedParts(src)
	if len(parts) != 2 {
		t.Fatalf("example_test.go has %d marked parts, want 2", len(parts))
	}
	blocks := goBlocks(doc)
	for i, part := range parts {
		found := false
		for _, b := range blocks {
			if strings.Contains(b, part) {
				found = true
			}
		}
		if !found {
			t.Errorf("marked part %d is not in a go block of %s:\n%s", i+1, docPath, part)
		}
	}
	want := outputLines(src)
	got, ok := textAfterMarker(doc)
	if !ok {
		t.Fatalf("%s has no text block after the line %q", docPath, outputMark)
	}
	for i := 0; i < len(want) || i < len(got); i++ {
		var w, g string
		if i < len(want) {
			w = want[i]
		}
		if i < len(got) {
			g = got[i]
		}
		if w != g {
			t.Errorf("output line %d: document has %q, example has %q", i+1, g, w)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	if len(goNames) != len(goFunctions) {
		t.Fatalf("goNames has %d names, goFunctions has %d", len(goNames), len(goFunctions))
	}
	doc := readFile(t, true)
	for _, name := range goNames {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("%s does not name the function %s", docPath, name)
		}
	}
}
