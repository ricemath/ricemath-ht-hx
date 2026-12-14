package hthx

import (
	"context"
	"errors"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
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

// Given missing repository inputs, when checked, then standalone tests skip and gate tests fail.
func TestRepoMissing(t *testing.T) {
	if kind := os.Getenv("RICEMATH_REPO_HELPER_TEST"); kind != "" {
		switch kind {
		case "file":
			repoFile(t, "tests/absent-repository-input")
		case "directory":
			repoDir(t, "tests/absent-repository-input")
		}
		t.Fatal("missing input accepted")
	}
	binary, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	for _, kind := range []string{"file", "directory"} {
		for _, strict := range []string{"", "1"} {
			t.Run(kind+"/strict="+strict, func(t *testing.T) {
				ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
				defer cancel()
				command := exec.CommandContext(ctx, binary, "-test.run=^TestRepoMissing$", "-test.v")
				command.Env = append(os.Environ(), "RICEMATH_REPO_HELPER_TEST="+kind, "RICEMATH_REPO_TESTS="+strict)
				output, err := command.CombinedOutput()
				text := string(output)
				if strict == "1" {
					if err == nil || !strings.Contains(text, "--- FAIL:") {
						t.Fatalf("expected failure: %v\n%s", err, text)
					}
				} else if err != nil || !strings.Contains(text, "--- SKIP:") || !strings.Contains(text, "not in a clone of the repository") {
					t.Fatalf("expected skip: %v\n%s", err, text)
				}
				if !strings.Contains(text, "tests/absent-repository-input") {
					t.Fatalf("missing path in diagnostic: %s", text)
				}
			})
		}
	}
}

// Given fixture copies, when the gate compares them, then a mismatch names both paths.
func TestFixtureCopyGateCheck(t *testing.T) {
	gate := string(repoFile(t, "tools/gate.sh"))
	_, check, found := strings.Cut(gate, "for copy in go/testdata/fixtures/*; do\n")
	if !found {
		t.Fatal("fixture copy check missing")
	}
	check, _, found = strings.Cut(check, "\ndone\n")
	if !found {
		t.Fatal("fixture copy check is not closed")
	}
	script := "fail() { printf '%s\\n' \"$*\"; exit 1; }\nfor copy in go/testdata/fixtures/*; do\n" + check + "\ndone\n"
	dir := t.TempDir()
	paths := []string{"tests/fixtures/values.tsv", "go/testdata/fixtures/values.tsv"}
	data := repoFile(t, paths[0])
	for _, path := range paths {
		full := filepath.Join(dir, path)
		if err := os.MkdirAll(filepath.Dir(full), 0o750); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(full, data, 0o600); err != nil {
			t.Fatal(err)
		}
	}
	for _, mismatch := range []bool{false, true} {
		if mismatch {
			if err := os.WriteFile(filepath.Join(dir, paths[1]), append(data, '\n'), 0o600); err != nil {
				t.Fatal(err)
			}
		}
		command := exec.CommandContext(context.Background(), "bash")
		command.Stdin = strings.NewReader(script)
		command.Dir = dir
		output, err := command.CombinedOutput()
		if !mismatch && err != nil {
			t.Fatalf("equal copies rejected: %v\n%s", err, output)
		}
		if mismatch && (err == nil || !strings.Contains(string(output), paths[0]) || !strings.Contains(string(output), paths[1])) {
			t.Fatalf("mismatch must name both files: %v\n%s", err, output)
		}
	}
}
