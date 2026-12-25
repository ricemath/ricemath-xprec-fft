package xprecfft

import (
	"bytes"
	"io/fs"
	"os"
	"strings"
	"testing"
)

// pkg.go.dev shows a module only when it has a licence file inside the module folder. Each file
// must equal the file of the repository root.
func TestLicenceFilesEqualTheRoot(t *testing.T) {
	here, root := os.DirFS("."), os.DirFS("..")
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		a, err := fs.ReadFile(here, name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		b, err := fs.ReadFile(root, name)
		if err != nil {
			t.Fatalf("../%s: %v", name, err)
		}
		if !bytes.Equal(a, b) {
			t.Errorf("%s differs from ../%s", name, name)
		}
	}
}

func TestModulePath(t *testing.T) {
	mod, err := fs.ReadFile(os.DirFS("."), "go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(mod), "module ricemath.com/xprec-fft\n") {
		t.Errorf("go.mod starts with %q", strings.SplitN(string(mod), "\n", 2)[0])
	}
}

func TestReleaseDocumentsExist(t *testing.T) {
	for _, name := range []string{"CHANGELOG.md", "INSTALL.md"} {
		if info, err := fs.Stat(os.DirFS("."), name); err != nil || info.Size() == 0 {
			t.Errorf("%s is missing or empty", name)
		}
	}
}
