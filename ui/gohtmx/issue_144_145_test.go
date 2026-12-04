package ui

import (
	"os"
	"strings"
	"testing"
)

func TestIssues144To145(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// #144: nav-tree Depth / Indent
	navHTML, err := Capture(tpl, "nav-tree", NavTreeArgs{
		ID: "wiki-tree",
		Items: []NavTreeItem{
			{Label: "Root", Href: "/wiki/root", Depth: 1},
			{Label: "Nested", Href: "/wiki/nested", Indent: 3},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-depth="1"`, `--ui-nav-depth:1`, `data-depth="3"`, `--ui-nav-depth:3`} {
		if !strings.Contains(string(navHTML), want) {
			t.Fatalf("nav-tree missing %q: %s", want, navHTML)
		}
	}

	// #147: map[string]any (dict) with omitted/zero Depth & Indent must not error on gt
	navMapHTML, err := Capture(tpl, "nav-tree", map[string]any{
		"ID": "wiki-dict",
		"Items": []map[string]any{
			{"Label": "Omitted", "Href": "/wiki/a"},
			{"Label": "Zero", "Href": "/wiki/b", "Depth": 0},
			{"Label": "Two", "Href": "/wiki/c", "Depth": 2},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(navMapHTML), `data-depth="0"`) || !strings.Contains(string(navMapHTML), `data-depth="2"`) {
		t.Fatalf("unexpected nav-tree dict output: %s", navMapHTML)
	}
	if _, err := Capture(tpl, "skeleton", map[string]any{}); err != nil {
		t.Fatalf("skeleton with empty dict failed: %v", err)
	}

	// #145: menu POST form action items
	menuHTML, err := Capture(tpl, "menu", MenuArgs{
		ID:    "acct-menu",
		Label: "Account",
		Items: []MenuItem{
			{Label: "Profile", Href: "/account"},
			{
				Label:        "Log out",
				Variant:      "destructive",
				FormAction:   "/logout",
				Method:       "post",
				HiddenFields: map[string]string{"csrf": "tok123"},
				FormAttrs:    map[string]string{"data-turbo": "false"},
			},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`<form class="ui-menu-form" action="/logout" method="post" data-turbo="false">`,
		`<input type="hidden" name="csrf" value="tok123">`,
		`type="submit"`,
		`role="menuitem"`,
		`data-variant="destructive"`,
	} {
		if !strings.Contains(string(menuHTML), want) {
			t.Fatalf("menu missing %q: %s", want, menuHTML)
		}
	}

	patternsCSS, err := os.ReadFile("assets/ely-patterns.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`.ui-nav-tree__item[data-depth] .ui-nav-tree__link`, `.ui-menu-panel .ui-menu-form`} {
		if !strings.Contains(string(patternsCSS), want) {
			t.Fatalf("ely-patterns.css missing %q", want)
		}
	}
}
