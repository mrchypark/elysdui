package ui

import (
	"os"
	"strings"
	"testing"
)

func TestIssues158To159(t *testing.T) {
	// #158: ely-api.js handles htmx:before:response for data-ely-swap-errors="true"
	apiJS, err := os.ReadFile("assets/ely-api.js")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`htmx:before:response`, `data-ely-swap-errors="true"`, `ctx.shouldSwap = true`} {
		if !strings.Contains(string(apiJS), want) {
			t.Fatalf("ely-api.js missing %q", want)
		}
	}

	// #159: --shadow-sm and --shadow-md in BrandThemeCSS and ely-controls.css
	css := string(BrandThemeCSS(BrandGreenPalette()))
	if !strings.Contains(css, `--shadow-sm:`) || !strings.Contains(css, `--shadow-md:`) {
		t.Fatalf("BrandThemeCSS missing --shadow-sm / --shadow-md: %s", css)
	}
	controlsCSS, err := os.ReadFile("assets/ely-controls.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`--shadow-sm:`, `--shadow-md:`, `.ui-stat-card[data-variant="inline"]`, `.ui-stat-card[data-density="compact"]`} {
		if !strings.Contains(string(controlsCSS), want) {
			t.Fatalf("ely-controls.css missing %q", want)
		}
	}

	// #159: stat-card Compact and Variant: "inline"
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}
	scHTML, err := Capture(tpl, "stat-card", StatCardArgs{
		Label:   "Dead Letters",
		Value:   "3",
		Compact: true,
		Variant: "inline",
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(scHTML), `data-density="compact"`) || !strings.Contains(string(scHTML), `data-variant="inline"`) {
		t.Fatalf("stat-card missing compact/inline attrs: %s", scHTML)
	}
}
