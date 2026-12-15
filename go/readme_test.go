package hthx

import (
	"context"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"regexp"
	"strings"
	"testing"
)

// readmePairs finds each ```go block that is followed (after at most one line of
// text) by a ```text block, and returns the pairs in page order.
func readmePairs(t *testing.T) [][2]string {
	t.Helper()
	page := string(must(fs.ReadFile(os.DirFS("."), "README.md")))
	pattern := regexp.MustCompile("(?s)```go\n(.*?)```\n+(?:[^\n`]*\n+)?```text\n(.*?)```")
	found := pattern.FindAllStringSubmatch(page, -1)
	pairs := make([][2]string, 0, len(found))
	for _, m := range found {
		pairs = append(pairs, [2]string{m[1], m[2]})
	}
	return pairs
}

func runReadmeProgram(t *testing.T, dir, source string) string {
	t.Helper()
	if err := os.MkdirAll(dir, 0o750); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if err := os.RemoveAll(dir); err != nil {
			t.Errorf("remove %s: %v", dir, err)
		}
	})
	if err := os.WriteFile(dir+"/main.go", []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	command := exec.CommandContext(context.Background(), "go", "run", ".")
	command.Dir = dir
	command.Env = append(os.Environ(), "GOTOOLCHAIN=local", "GOPROXY=off", "GOWORK=off")
	output, err := command.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, output, source)
	}
	return string(output)
}

// TestDocsGoReadmeRunsEveryExample runs each example of go/README.md and compares
// its output with the block after it. Whole programs run alone; short snippets
// run together, each in its own function.
func TestDocsGoReadmeRunsEveryExample(t *testing.T) {
	pairs := readmePairs(t)
	const header = "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\ththx \"ricemath.com/ht-hx\"\n)\n\nvar _ = errors.Is\n\n"
	var snippets [][2]string
	whole := 0
	for i, pair := range pairs {
		if strings.HasPrefix(pair[0], "package main") {
			whole++
			got := runReadmeProgram(t, fmt.Sprintf("_readme_whole_%d", i), pair[0])
			if strings.TrimRight(got, "\n") != strings.TrimRight(pair[1], "\n") {
				t.Errorf("go/README.md whole program %d: got %q, want %q", i, got, pair[1])
			}
			continue
		}
		snippets = append(snippets, pair)
	}
	if whole != 2 {
		t.Fatalf("got %d whole programs in go/README.md, want 2 (result and error)", whole)
	}
	if len(snippets) != 37 {
		t.Fatalf("got %d function examples in go/README.md, want 37", len(snippets))
	}
	var program strings.Builder
	program.WriteString(header)
	for i, pair := range snippets {
		fmt.Fprintf(&program, "func example%d() {\n%s}\n\n", i, pair[0])
	}
	program.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&program, "\tfmt.Println(\"=== %d\")\n\texample%d()\n", i, i)
	}
	program.WriteString("}\n")
	got := runReadmeProgram(t, "_readme_snippets", program.String())
	chunks := strings.Split(got, "=== ")[1:]
	if len(chunks) != len(snippets) {
		t.Fatalf("got %d outputs, want %d", len(chunks), len(snippets))
	}
	for i, chunk := range chunks {
		_, body, _ := strings.Cut(chunk, "\n")
		if strings.TrimRight(body, "\n") != strings.TrimRight(snippets[i][1], "\n") {
			t.Errorf("go/README.md example %d: got %q, want %q\n%s", i, body, snippets[i][1], snippets[i][0])
		}
	}
}

// TestDocsGoReadmeHasEverySection checks the page layout.
func TestDocsGoReadmeHasEverySection(t *testing.T) {
	page := string(must(fs.ReadFile(os.DirFS("."), "README.md")))
	last := -1
	headings := []string{
		"# hthx, for Go",
		"\n## Install\n",
		"\n## Quick start\n",
		"\n## Functions\n",
		"\n## Errors\n",
		"\n## Number types\n",
		"\n## Accuracy\n",
		"\n## Release notes\n",
		"\n## Help\n",
		"\n## Technical notes\n",
	}
	for _, heading := range headings {
		at := strings.Index(page, heading)
		if at < 0 || at < last {
			t.Errorf("go/README.md: heading %q is missing or out of order", strings.TrimSpace(heading))
		}
		last = at
	}
	for _, label := range []string{"**In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"} {
		if got := strings.Count(page, label); got != 37 {
			t.Errorf("go/README.md: %q appears %d times, want 37", label, got)
		}
	}
}
