package xprecfft

import (
	"bytes"
	"os"
	"strings"
	"testing"
)

// pkg.go.dev shows a module only when it has a licence file inside the module folder. Each file
// must equal the file of the repository root.
func TestLicenceFilesEqualTheRoot(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		here, err := os.ReadFile(name) //nolint:gosec // name comes from the fixed list above
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		root, err := os.ReadFile("../" + name) //nolint:gosec // name comes from the fixed list above
		if err != nil {
			t.Fatalf("../%s: %v", name, err)
		}
		if !bytes.Equal(here, root) {
			t.Errorf("%s differs from ../%s", name, name)
		}
	}
}

func TestModulePath(t *testing.T) {
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(mod), "module ricemath.com/xprec-fft\n") {
		t.Errorf("go.mod starts with %q", strings.SplitN(string(mod), "\n", 2)[0])
	}
}

func TestReleaseDocumentsExist(t *testing.T) {
	for _, name := range []string{"CHANGELOG.md", "INSTALL.md"} {
		if info, err := os.Stat(name); err != nil || info.Size() == 0 {
			t.Errorf("%s is missing or empty", name)
		}
	}
}
