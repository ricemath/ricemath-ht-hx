package hthx

import (
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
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
	guide := string(repoFile(t, "docs/go.md"))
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

// moduleFile reads a file of the Go module folder. It uses no file outside go/.
func moduleFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// firstMarkedExample returns the first docs:start part of example_test.go
// (without its leading tab) and the Output lines of the same function.
func firstMarkedExample(t *testing.T) (code, output string) {
	t.Helper()
	source := moduleFile(t, "example_test.go")
	_, rest, found := strings.Cut(source, "// docs:start\n")
	if !found {
		t.Fatal("example_test.go: no docs:start")
	}
	body, tail, found := strings.Cut(rest, "// docs:end")
	if !found {
		t.Fatal("example_test.go: no docs:end")
	}
	lines := strings.Split(strings.TrimRight(body, "\t\n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "\t")
	}
	_, outs, found := strings.Cut(tail, "// Output:\n")
	if !found {
		t.Fatal("example_test.go: no Output")
	}
	var out strings.Builder
	for _, line := range strings.Split(outs, "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "// ") {
			break
		}
		out.WriteString(strings.TrimPrefix(line, "// ") + "\n")
	}
	return strings.Join(lines, "\n"), out.String()
}

// TestGoReadmeSectionsInOrder checks the headings of go/README.md. The page
// keeps its own headings; each item of the README plan has a place in them.
func TestGoReadmeSectionsInOrder(t *testing.T) {
	page := moduleFile(t, "README.md")
	if !strings.HasPrefix(page, "# hthx") {
		t.Error("go/README.md: must start with # hthx")
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/ht-hx.svg)](https://pkg.go.dev/ricemath.com/ht-hx)"
	if !strings.Contains(page, badge) {
		t.Error("go/README.md: missing Go Reference badge")
	}
	position := 0
	for _, heading := range []string{"Install", "Quick start", "Functions", "Errors", "Accuracy", "Release notes", "Help"} {
		index := strings.Index(page[position:], "\n## "+heading+"\n")
		if index < 0 {
			t.Fatalf("go/README.md: section %q missing or out of order", heading)
		}
		position += index + 1
	}
	for _, text := range []string{"go get ricemath.com/ht-hx@latest", "go/vX.Y.Z", "CHANGELOG.md", "(LICENSE-MIT)", "(LICENSE-APACHE)", "https://pkg.go.dev/ricemath.com/ht-hx"} {
		if !strings.Contains(page, text) {
			t.Errorf("go/README.md: missing %q", text)
		}
	}
}

// TestGoReadmeHoldsTheFirstExample compares the first whole program and its
// output block in go/README.md with the first marked example of example_test.go.
func TestGoReadmeHoldsTheFirstExample(t *testing.T) {
	code, want := firstMarkedExample(t)
	page := moduleFile(t, "README.md")
	_, rest, found := strings.Cut(page, "```go\npackage main\n")
	if !found {
		t.Fatal("go/README.md: no whole program")
	}
	program, after, _ := strings.Cut(rest, "\n```\n")
	_, body, found := strings.Cut(program, "func main() {\n")
	if !found {
		t.Fatal("go/README.md: no func main")
	}
	lines := strings.Split(strings.TrimSuffix(strings.TrimRight(body, "\n"), "}"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "\t")
	}
	if got := strings.TrimRight(strings.Join(lines, "\n"), "\n"); got != code {
		t.Errorf("go/README.md: program body got %q, want %q", got, code)
	}
	_, block, found := strings.Cut(after, "```text\n")
	if !found {
		t.Fatal("go/README.md: no output block")
	}
	actual, _, _ := strings.Cut(block, "```")
	got, expected := strings.Split(actual, "\n"), strings.Split(want, "\n")
	first := strings.Count(page[:len(page)-len(block)], "\n") + 1
	for i := 0; i < max(len(got), len(expected)); i++ {
		var a, b string
		if i < len(got) {
			a = got[i]
		}
		if i < len(expected) {
			b = expected[i]
		}
		if a != b {
			t.Errorf("go/README.md:%d: output got %q, want %q", first+i, a, b)
		}
	}
}

// TestGoLinksResolve checks the links of README.md, INSTALL.md and CONTRIBUTING.md.
func TestGoLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	fence := regexp.MustCompile("(?s)```.*?```|`[^`\n]*`") // code is not a link
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := fence.ReplaceAllString(moduleFile(t, name), "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target := m[1]
			switch {
			case strings.HasPrefix(target, "https://"), strings.HasPrefix(target, "#"):
			case strings.Contains(target, "://"):
				t.Errorf("go/%s: link %q is not https", name, target)
			default:
				path, _, _ := strings.Cut(target, "#")
				if _, err := fs.Stat(os.DirFS("."), path); err != nil {
					t.Errorf("go/%s: link %q names no file in go/", name, target)
				}
			}
		}
	}
}

// TestGoChangelogTopVersion checks the first release entry of CHANGELOG.md.
func TestGoChangelogTopVersion(t *testing.T) {
	log := moduleFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if m == nil {
		t.Fatal("go/CHANGELOG.md: no version entry")
	}
	if m[1] != Version {
		t.Errorf("go/CHANGELOG.md: top version %q, want %q", m[1], Version)
	}
	if !strings.Contains(log, "go/v<version>") || !strings.Contains(log, "go/v"+Version) {
		t.Error("go/CHANGELOG.md: must name the tag form go/v<version>")
	}
}

// TestGoFilesHaveNoReplace checks that no file in go/ tells users to use a replace line.
func TestGoFilesHaveNoReplace(t *testing.T) {
	old := "github.com/ricemath/ricemath-ht-hx-rust" + "/go"
	replace := regexp.MustCompile(`(?m)^\s*replace\s+ricemath\.com/ht-hx`)
	err := fs.WalkDir(os.DirFS("."), ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || strings.HasSuffix(path, "_test.go") || strings.HasPrefix(path, "testdata/") {
			return err
		}
		text := string(must(fs.ReadFile(os.DirFS("."), path)))
		if strings.Contains(text, old) {
			t.Errorf("go/%s: names the old module path", path)
		}
		if replace.MatchString(text) {
			t.Errorf("go/%s: has a replace line for the module", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
