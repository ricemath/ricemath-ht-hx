package hthx

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

// exportedFuncs returns the exported top-level function names of the package.
func exportedFuncs(t *testing.T) map[string]bool {
	t.Helper()
	fset := token.NewFileSet()
	pkgs, err := parser.ParseDir(fset, ".", func(fi os.FileInfo) bool {
		return !strings.HasSuffix(fi.Name(), "_test.go")
	}, 0)
	if err != nil {
		t.Fatal(err)
	}
	out := map[string]bool{}
	for _, pkg := range pkgs {
		for _, f := range pkg.Files {
			for _, d := range f.Decls {
				if fn, ok := d.(*ast.FuncDecl); ok && fn.Recv == nil && fn.Name.IsExported() {
					out[fn.Name.Name] = true
				}
			}
		}
	}
	return out
}

// goName turns a Rust name such as p_and_r into the Go name PAndR.
func goName(rust string) string {
	var b strings.Builder
	for _, part := range strings.Split(rust, "_") {
		b.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	return b.String()
}

func TestScopeComplete(t *testing.T) {
	page, err := os.ReadFile("../docs/uncertainty-scope.md")
	if err != nil {
		t.Fatal(err)
	}
	row := regexp.MustCompile("^\\| `([a-z0-9_]+)` \\| `[^`]*` \\| in scope \\|")
	var scope []string
	omitted := map[string]bool{}
	for _, line := range strings.Split(string(page), "\n") {
		if m := row.FindStringSubmatch(line); m != nil {
			scope = append(scope, m[1])
		}
		if rest, ok := strings.CutPrefix(line, "Not in this language: "); ok {
			for _, name := range regexp.MustCompile(`[A-Za-z_]\w*`).FindAllString(rest, -1) {
				omitted[name] = true
			}
		}
	}
	if len(scope) == 0 {
		t.Fatal("no in-scope function found on the scope page")
	}
	have := exportedFuncs(t)
	for _, name := range scope {
		g := goName(name)
		if !have[g] {
			if !omitted[name] {
				t.Errorf("%s: no exported Go plain call %s and not named in 'Not in this language'", name, g)
			}
			continue
		}
		if omitted[name] {
			t.Errorf("%s: exported in Go but named in 'Not in this language'", name)
		}
		for _, suffix := range []string{"U", "Propagate"} {
			if !have[g+suffix] {
				t.Errorf("%s: missing exported %s%s", name, g, suffix)
			}
		}
	}
}
