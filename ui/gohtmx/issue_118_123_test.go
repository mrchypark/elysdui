package ui

import (
	"bytes"
	"html/template"
	"strings"
	"testing"
)

func TestIssues118To123(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// #118 Brand palette light/dark + --sidebar token
	styleHTML, err := Capture(tpl, "brand-theme", map[string]any{"Preset": "green"})
	if err != nil {
		t.Fatal(err)
	}
	s := string(styleHTML)
	for _, want := range []string{
		`<style data-ely-brand-theme="green">`,
		`:root{`,
		`:root[data-theme='dark']{`,
		`--sidebar:`,
		`--color-accent:`,
		`--accent-hover:`,
		`--accent-tint:`,
		`--on-accent:`,
	} {
		if !strings.Contains(s, want) {
			t.Errorf("brand-theme missing %q:\n%s", want, s)
		}
	}
	if strings.Contains(s, "[data-ely-family]") || strings.Contains(s, "color-scheme:light") || strings.Contains(s, "color-scheme: light") {
		t.Errorf("brand-theme must not clobber [data-ely-family] or force color-scheme:\n%s", s)
	}

	patternsCSS, err := Files.ReadFile("assets/ely-patterns.css")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(patternsCSS), `background:var(--sidebar,var(--surface))`) {
		t.Errorf("ely-app-shell__sidebar should use --sidebar token")
	}

	// #119 app-shell StickyPanes
	shellHTML, err := Capture(tpl, "app-shell", AppShellArgs{
		ID:          "sh",
		StickyPanes: true,
		Header:      template.HTML(`<b>H</b>`),
		Sidebar:     template.HTML(`<nav>S</nav>`),
		Main:        template.HTML(`<p>M</p>`),
		Inspector:   template.HTML(`<aside>I</aside>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(shellHTML), `data-sticky-panes="true"`) {
		t.Errorf("app-shell missing data-sticky-panes=\"true\":\n%s", shellHTML)
	}

	// #120 drawer Mode="inline"
	drawerHTML, err := Capture(tpl, "drawer", DrawerArgs{
		ID:    "raw-drawer",
		Mode:  "inline",
		Open:  true,
		Title: "Asset",
		Body:  template.HTML(`<p>Details</p>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(drawerHTML), `data-mode="inline"`) {
		t.Errorf("drawer missing data-mode=\"inline\":\n%s", drawerHTML)
	}

	// #121 radio-group segmented & card variants
	segHTML, err := Capture(tpl, "radio-group", RadioGroupArgs{
		ID:      "mode-rg",
		Name:    "mode",
		Variant: "segmented",
		Value:   "live",
		Options: []Option{{Value: "live", Label: "Live"}, {Value: "batch", Label: "Batch"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(segHTML), `data-variant="segmented"`) {
		t.Errorf("radio-group missing data-variant=\"segmented\":\n%s", segHTML)
	}

	cardHTML, err := Capture(tpl, "radio-group", RadioGroupArgs{
		ID:      "tier-rg",
		Name:    "tier",
		Variant: "card",
		Options: []Option{{Value: "t1", Label: "Tier 1", Description: "Immediate alert"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-variant="card"`, `<strong>Tier 1</strong>`, `Immediate alert`} {
		if !strings.Contains(string(cardHTML), want) {
			t.Errorf("radio-group card missing %q:\n%s", want, cardHTML)
		}
	}

	// #122 diff-row Status="fill" + inline input CSS
	diffHTML, err := Capture(tpl, "diff-row", DiffRowArgs{
		Label:     "Summary",
		Status:    "fill",
		Before:    "—",
		AfterBody: template.HTML(`<input name="summary" value="AI draft">`),
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(diffHTML), `data-status="fill"`) {
		t.Errorf("diff-row missing data-status=\"fill\":\n%s", diffHTML)
	}
	controlsCSS, err := Files.ReadFile("assets/ely-controls.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`.ui-diff-row[data-status="fill"]`,
		`.ui-diff-row__after :is(input,select,textarea)`,
		`.ui-drawer[data-mode="inline"]`,
		`[data-slot="radio-group"][data-variant="segmented"]`,
		`[data-slot="radio-group"][data-variant="card"]`,
	} {
		if !strings.Contains(string(controlsCSS), want) {
			t.Errorf("ely-controls.css missing %q", want)
		}
	}

	// #123 SearchPalette HideTrigger / Triggerless
	var palOut bytes.Buffer
	if err := RenderComponent(tpl, &palOut, Component{
		Chapter: "navigation",
		Name:    "SearchPalette",
		ID:      "omni",
		Props:   map[string]any{"HideTrigger": true},
	}); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(palOut.String(), `class="ely-interaction__palette-trigger"`) {
		t.Errorf("SearchPalette with HideTrigger=true should omit trigger button:\n%s", palOut.String())
	}
	if !strings.Contains(palOut.String(), `id="omni-search-palette"`) {
		t.Errorf("SearchPalette with HideTrigger=true should still render <dialog>:\n%s", palOut.String())
	}
}
