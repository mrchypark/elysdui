package ui

import (
	"os"
	"strings"
	"testing"
)

func TestIssues169_180_181(t *testing.T) {
	// #180 part 1: Tailwind dark:* utilities respect data-theme="dark" and
	// guard prefers-color-scheme: dark against explicit data-theme="light".
	appCSS, err := os.ReadFile("assets/app.css")
	if err != nil {
		t.Fatal(err)
	}
	app := string(appCSS)
	if !strings.Contains(app, `[data-theme=dark]`) {
		t.Fatal("app.css dark:* utilities missing [data-theme=dark] selector")
	}
	if !strings.Contains(app, `:not([data-theme=light]`) {
		t.Fatal("app.css dark:* prefers-color-scheme media query missing :not([data-theme=light]) guard")
	}

	// #180 part 2: default palette tokens in ely-controls.css live in @layer theme.
	controlsCSS, err := os.ReadFile("assets/ely-controls.css")
	if err != nil {
		t.Fatal(err)
	}
	controls := string(controlsCSS)
	if !strings.Contains(controls, `@layer theme{:root{--color-paper:#fcfaf7;`) {
		t.Fatal("ely-controls.css light palette defaults must be inside @layer theme")
	}

	// #181: nav-tree active item exposes semantic contrast tokens with existing defaults.
	for _, want := range []string{
		`font-weight:var(--nav-active-weight,600)`,
		`background:var(--nav-active-bg,var(--accent-tint,color-mix(in srgb,var(--color-accent,currentColor) 10%,transparent)))`,
		`color:var(--nav-active-fg,var(--color-accent,inherit))`,
	} {
		if !strings.Contains(controls, want) {
			t.Fatalf("ely-controls.css nav-tree active rule missing %q", want)
		}
	}

	// #169: SearchPalette dialog/interaction dialog are centered and close button
	// is excluded from variant fills.
	interactionCSS, err := os.ReadFile("assets/ely-api-interaction.css")
	if err != nil {
		t.Fatal(err)
	}
	interaction := string(interactionCSS)
	for _, want := range []string{
		`button:not([data-slot="button"]):not(.ely-interaction__palette-close)`,
		`.ely-interaction__palette,[data-ely-family="interaction"] .ely-interaction__palette{margin:auto;`,
		`[data-ely-family="interaction"] .ely-interaction__dialog{margin:auto;`,
	} {
		if !strings.Contains(interaction, want) {
			t.Fatalf("ely-api-interaction.css missing %q", want)
		}
	}
}
