package ui

import (
	"os"
	"strings"
	"testing"
)

func TestElyDesignDefaultsAlignment(t *testing.T) {
	// 1. BrandPreset("ely") matches ely-gpui-mobile Palette
	p, ok := BrandPreset("ely")
	if !ok {
		t.Fatal("BrandPreset(\"ely\") should exist")
	}
	css := string(BrandThemeCSS(p))
	for _, want := range []string{
		"--color-paper:#FCFAF7;",
		"--color-ink:#181613;",
		"--color-line:#E1DFDD;",
		"--focus:#3772BB;",
		"--approved:#267B4C;",
		"--warning:#A25F12;",
		"--error:#BA3E38;",
		"--color-paper:#252525;",
		"--color-ink:#F3F1F0;",
	} {
		if !strings.Contains(css, want) {
			t.Fatalf("BrandElyPalette CSS missing %q", want)
		}
	}

	// 2. ely-controls.css and ely-patterns.css use Ely dimensions and neutral fallbacks
	controlsCSS, err := os.ReadFile("assets/ely-controls.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		"--color-paper:#fcfaf7",
		"--color-ink:#181613",
		"--color-line:#e1dfdd",
		"min(23.75rem,100vw)",
		"min(22.5rem,calc(100vw - 2rem))",
		"min(27.5rem,calc(100vw - 2rem))",
		"::picker-icon { display: none; }",
	} {
		if !strings.Contains(string(controlsCSS), want) {
			t.Fatalf("ely-controls.css missing Ely default %q", want)
		}
	}
	for _, forbidden := range []string{"#e4e4e7", "#d4d4d8", "#dc2626", "#16a34a", "#2563eb", "#6366f1", "#4f46e5", "#eef2ff"} {
		if strings.Contains(string(controlsCSS), forbidden) {
			t.Fatalf("ely-controls.css still contains non-Ely fallback %q", forbidden)
		}
	}

	patternsCSS, err := os.ReadFile("assets/ely-patterns.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{"min-width:12.5rem", "15rem", "min-height:var(--ely-control-height,1.75rem)"} {
		if !strings.Contains(string(patternsCSS), want) {
			t.Fatalf("ely-patterns.css missing Ely default %q", want)
		}
	}
}
