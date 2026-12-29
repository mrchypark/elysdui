package ui

import (
	"io/fs"
	"strings"
	"testing"
)

func TestIssues200To203TemplatesAndCSS(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// #201: nav-tree-item wraps label in <span> for both link and non-link items (preserving Count and Current)
	out, err := Capture(tpl, "nav-tree", NavTreeArgs{
		Items: []NavTreeItem{
			{Label: "Very Long Linked Navigation Item Label", Href: "/long", Count: "12"},
			{Label: "Very Long Static Navigation Item Label", Count: "3", Current: true},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	html := string(out)
	for _, want := range []string{
		`<span>Very Long Linked Navigation Item Label</span><small class="ui-muted">12</small>`,
		`aria-current="page"><span>Very Long Static Navigation Item Label</span><small class="ui-muted">3</small>`,
	} {
		if !strings.Contains(html, want) {
			t.Fatalf("nav-tree HTML missing %q:\n%s", want, html)
		}
	}

	assetsFS, err := Assets()
	if err != nil {
		t.Fatal(err)
	}
	controlsCSS, err := fs.ReadFile(assetsFS, "ely-controls.css")
	if err != nil {
		t.Fatal(err)
	}
	controls := string(controlsCSS)
	if strings.Contains(controls, "\n[data-slot='button']:not([data-size^='icon']) { align-self: flex-start;") {
		t.Fatalf("#200: global button rule must not unconditionally set align-self: flex-start")
	}
	if strings.Contains(controls, ".sdui-stack") {
		t.Fatalf("#200: ui/gohtmx ely-controls.css must not depend on adapter .sdui-stack class")
	}
}
