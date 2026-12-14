package hthx

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoMissing makes repository checks mandatory only in a repository gate.
func repoMissing(t *testing.T, rel string, err error) {
	t.Helper()
	if !errors.Is(err, fs.ErrNotExist) || os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: %v", rel, err)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join("..", rel)
	info, err := os.Stat(path)
	if err != nil {
		repoMissing(t, rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return os.DirFS(path)
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := fs.ReadFile(repoDir(t, "."), rel)
	if err != nil {
		repoMissing(t, rel, err)
	}
	return data
}

// repoPath checks availability before passing a repository table to the reader.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	repoFile(t, rel)
	return filepath.Join("..", rel)
}
