package hthx

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"strconv"
	"strings"
	"testing"
)

func readDocsFile(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func parseDocsSource(t *testing.T, path string, source string) *ast.File {
	t.Helper()
	file, err := parser.ParseFile(token.NewFileSet(), path, source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	return file
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	guide := readDocsFile(t, "docs/go.md")
	source := readDocsFile(t, "go/example_test.go")
	file := parseDocsSource(t, "example_test.go", source)
	output := markedDocsExamples(t, guide, source, file)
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

func markedDocsExamples(t *testing.T, guide, source string, file *ast.File) string {
	t.Helper()
	var output strings.Builder
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Body == nil {
			continue
		}
		body := source[int(fn.Body.Pos())-1 : int(fn.Body.End())-1]
		_, rest, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		marked++
		code, _, ended := strings.Cut(rest, "// docs:end")
		if !ended {
			t.Fatalf("%s: missing docs:end", fn.Name.Name)
		}
		lines := strings.Split(strings.TrimRight(code, "\t\n"), "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, "\t")
		}
		block := "```go\n" + strings.Join(lines, "\n") + "\n```"
		if !strings.Contains(guide, block) {
			t.Errorf("%s: marked code missing from a Go block in docs/go.md", fn.Name.Name)
		}
		_, tail, found := strings.Cut(body, "// Output:\n")
		if !found {
			t.Fatalf("%s: missing Output", fn.Name.Name)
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
	guide := readDocsFile(t, "docs/go.md")
	file := parseDocsSource(t, "rating_test.go", readDocsFile(t, "go/rating_test.go"))
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			key, keyOK := pair.Key.(*ast.BasicLit)
			value, valueOK := pair.Value.(*ast.IndexExpr)
			if !keyOK || !valueOK {
				return true
			}
			name, err := strconv.Unquote(key.Value)
			if err != nil {
				t.Fatal(err)
			}
			goName, ok := value.X.(*ast.Ident)
			if !ok {
				t.Fatal("port is not a named Go function")
			}
			count++
			for _, name := range []string{name, goName.Name} {
				if !strings.Contains(guide, "`"+name+"`") {
					t.Errorf("docs/go.md: missing API name %s", name)
				}
			}
			return true
		})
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
