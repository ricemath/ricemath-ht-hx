package hthx

import (
	"os"
	"strings"
	"testing"
)

func readGoPage(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func TestGoPageOrder(t *testing.T) {
	page := readGoPage(t)
	plain := strings.Index(page, "hthx.Rate(hthx.Counterflow()")
	first := strings.Index(strings.ToLower(page), "uncertain")
	section := strings.Index(page, "## Uncertain inputs")
	if plain < 0 || first < 0 || section < 0 {
		t.Fatalf("missing: plain %d word %d section %d", plain, first, section)
	}
	if plain > first {
		t.Errorf("the plain example must come before the first use of the word uncertain")
	}
	body := page[section:]
	for _, want := range []string{
		"hthx.CounterflowEffectiveness(2.0, 0.5)",
		"hthx.CounterflowEffectivenessU(ntu, cr)",
		"Plain calls do not change.",
		"near_limit",
		"ErrUnavailable",
		"Propagate with a correlation matrix",
	} {
		if !strings.Contains(body, want) {
			t.Errorf("section lacks %q", want)
		}
	}
}

// TestGoPageOutputs checks that the output lines of the page are the output of
// the Example functions in example_uncertain_test.go.
func TestGoPageOutputs(t *testing.T) {
	page := readGoPage(t)
	src, err := os.ReadFile("example_uncertain_test.go")
	if err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(string(src), "\n")
	count := 0
	for _, line := range lines {
		rest, ok := strings.CutPrefix(strings.TrimSpace(line), "// ")
		if !ok || strings.HasPrefix(rest, "docs:") || rest == "Output:" {
			continue
		}
		if strings.Contains(rest, "effectiveness") || strings.Contains(rest, "near_limit") ||
			strings.Contains(rest, "warning set") || strings.Contains(rest, "gradient") || strings.Contains(rest, "unavailable:") {
			count++
			if !strings.Contains(page, "\n"+rest+"\n") {
				t.Errorf("page lacks output line %q", rest)
			}
		}
	}
	if count != 7 {
		t.Errorf("expected 7 output lines, found %d", count)
	}
}
