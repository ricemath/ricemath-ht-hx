package hthx

import (
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	guide := string(must(fs.ReadFile(os.DirFS(".."), "docs/go.md")))
	source := string(must(fs.ReadFile(os.DirFS("."), "example_test.go")))
	output := markedDocsExamples(t, guide, source)
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, rest, found := strings.Cut(guide, marker)
	if !found {
		t.Fatal("docs/go.md: missing expected output block")
	}
	actual, _, closed := strings.Cut(rest, "```")
	if !closed {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	compareDocsOutput(t, guide, rest, actual, output)
}

func markedDocsExamples(t *testing.T, guide, source string) string {
	t.Helper()
	var output strings.Builder
	marked := 0
	examples := regexp.MustCompile(`(?m)^func (Example\w+)\(\) \{\n((?:.*\n)*?)\}`).FindAllStringSubmatch(source, -1)
	for _, example := range examples {
		name, body := example[1], example[2]
		_, rest, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		marked++
		code, _, ended := strings.Cut(rest, "// docs:end")
		if !ended {
			t.Fatalf("%s: missing docs:end", name)
		}
		lines := strings.Split(strings.TrimRight(code, "\t\n"), "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, "\t")
		}
		block := "```go\n" + strings.Join(lines, "\n") + "\n```"
		if !strings.Contains(guide, block) {
			t.Errorf("%s: marked code missing from a Go block in docs/go.md", name)
		}
		_, tail, found := strings.Cut(body, "// Output:\n")
		if !found {
			t.Fatalf("%s: missing Output", name)
		}
		for _, line := range strings.Split(strings.TrimSpace(tail), "\n") {
			line = strings.TrimSpace(line)
			if !strings.HasPrefix(line, "// ") {
				break
			}
			output.WriteString(strings.TrimPrefix(line, "// "))
			output.WriteByte('\n')
		}
	}
	if marked != 2 {
		t.Fatalf("got %d marked examples, want 2", marked)
	}
	return output.String()
}

func compareDocsOutput(t *testing.T, guide, rest, actual, expected string) {
	t.Helper()
	got := strings.Split(actual, "\n")
	want := strings.Split(expected, "\n")
	firstLine := strings.Count(guide[:len(guide)-len(rest)], "\n") + 1
	for i := 0; i < max(len(got), len(want)); i++ {
		var a, b string
		if i < len(got) {
			a = got[i]
		}
		if i < len(want) {
			b = want[i]
		}
		if a != b || i >= len(got) || i >= len(want) {
			t.Errorf("docs/go.md:%d: output got %q, want %q", firstLine+i, a, b)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	guide := string(must(fs.ReadFile(os.DirFS(".."), "docs/go.md")))
	source := string(must(fs.ReadFile(os.DirFS("."), "rating_test.go")))
	_, ports, found := strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(t *testing.T) {")
	if !found {
		t.Fatal("rating_test.go: missing API mapping test")
	}
	ports, _, _ = strings.Cut(ports, "\n\t}")
	mappings := regexp.MustCompile(`(?m)^\s*"([a-z_]+)":\s+(\w+)\[float64\],$`).FindAllStringSubmatch(ports, -1)
	count := len(mappings)
	for _, pair := range mappings {
		for _, name := range pair[1:] {
			if !strings.Contains(guide, "`"+name+"`") {
				t.Errorf("docs/go.md: missing API name %s", name)
			}
		}
	}
	if count != 37 {
		t.Fatalf("checked %d function mappings, want 37", count)
	}
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results and bits", "Tests", "Example"} {
		if !strings.Contains(guide, "\n## "+section+"\n") {
			t.Errorf("docs/go.md: missing section %s", section)
		}
	}
	if strings.Contains(guide, "TODO") {
		t.Error("docs/go.md: unfinished text")
	}
}
