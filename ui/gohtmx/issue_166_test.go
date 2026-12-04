package ui

import (
	"os"
	"strings"
	"testing"
)

func TestIssue166MenuTriggerNeutralVariant(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}
	menuHTML, err := Capture(tpl, "menu", MenuArgs{
		ID:    "locale-menu",
		Label: "Language",
		Items: []MenuItem{
			{Label: "한국어", Value: "ko", Attrs: map[string]string{"lang": "ko"}},
			{Label: "Delete", Variant: "destructive", FormAction: "/delete", Method: "post"},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	out := string(menuHTML)
	for _, want := range []string{
		`data-ui-menu-trigger`,
		`data-variant="outline"`,
		`popovertarget="locale-menu-popup"`,
		`aria-haspopup="menu"`,
		`aria-controls="locale-menu-popup"`,
		`aria-expanded="false"`,
		`lang="ko"`,
		`data-variant="ghost"`,
		`data-variant="destructive"`,
		`action="/delete"`,
	} {
		if !strings.Contains(out, want) {
			t.Fatalf("menu output missing %q: %s", want, out)
		}
	}
	if strings.Contains(out, `data-variant="default"`) || strings.Contains(out, `data-variant="primary"`) {
		t.Fatalf("menu trigger should not inherit primary/default variant: %s", out)
	}

	appCSS, err := os.ReadFile("assets/app.css")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(appCSS), `[data-slot=button][data-variant=outline]:hover`) {
		t.Fatalf("app.css missing outline button hover rule")
	}
}
