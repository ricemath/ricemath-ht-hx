package hthx

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

// Given the module, when its license files are read, then each file is nonempty.
func TestLicenceFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			data, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if len(data) == 0 {
				t.Fatalf("%s: file is empty", name)
			}
			// Given a clone, when copies are compared, then their bytes match.
			// Without the root file, only this repository check is skipped.
			t.Run("repository", func(t *testing.T) {
				if !bytes.Equal(data, repoFile(t, name)) {
					t.Fatalf("%s: module copy differs from the root file", name)
				}
			})
		})
	}
}
