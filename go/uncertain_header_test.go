package hthx

import (
	"regexp"
	"strings"
	"testing"
)

// headerExempt lists C functions with an uncertainty form that Go cannot have, each with its reason.
// It is empty: every function of the C header has U and Propagate forms in Go.
var headerExempt = map[string]string{}

// TestHeaderCoverage reads the C uncertainty header and fails when a function with a _u or
// _propagate form has no U or Propagate form in go/.
func TestHeaderCoverage(t *testing.T) {
	hdr := repoFile(t, "capi/include/ricemath_ht_hx_uncertain.h")
	re := regexp.MustCompile(`\brm_hx_([a-z0-9_]+?)_(u|propagate)(?:_f32)?\(`)
	names := map[string]bool{}
	for _, m := range re.FindAllStringSubmatch(string(hdr), -1) {
		names[m[1]] = true
	}
	if len(names) < 40 {
		t.Fatalf("only %d functions found in the header", len(names))
	}
	have := exportedFuncs(t)
	for name := range names {
		if reason, ok := headerExempt[name]; ok {
			if strings.TrimSpace(reason) == "" {
				t.Errorf("%s: empty reason", name)
			}
			continue
		}
		g := goName(name)
		for _, suffix := range []string{"U", "Propagate"} {
			if !have[g+suffix] {
				t.Errorf("%s: header has an uncertainty form, go/ lacks %s%s", name, g, suffix)
			}
		}
	}
}
