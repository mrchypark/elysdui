package ui

import (
	"strings"
	"testing"
)

func TestIssue150HiddenAndRelSupport(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// input Hidden
	inHTML, err := Capture(tpl, "input", InputArgs{Name: "token", Hidden: true})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(inHTML), " hidden") {
		t.Fatalf("input missing hidden attribute: %s", inHTML)
	}

	// button Hidden & Rel
	btnHTML, err := Capture(tpl, "button", ButtonArgs{Label: "Docs", Href: "https://example.com", Rel: "noreferrer", Hidden: true})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(btnHTML), `rel="noreferrer"`) || !strings.Contains(string(btnHTML), " hidden") {
		t.Fatalf("button link missing rel or hidden: %s", btnHTML)
	}

	// badge Hidden, Target & Rel
	badgeHTML, err := Capture(tpl, "badge", BadgeArgs{Tag: "a", Text: "External", Href: "https://example.com", Target: "_blank", Hidden: true})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(badgeHTML), `rel="noopener noreferrer"`) || !strings.Contains(string(badgeHTML), " hidden") {
		t.Fatalf("badge link missing rel or hidden: %s", badgeHTML)
	}

	// sibling controls Hidden
	for _, tc := range []struct {
		name string
		data any
	}{
		{"textarea", TextareaArgs{Name: "bio", Hidden: true}},
		{"select", SelectArgs{Name: "role", Hidden: true}},
		{"checkbox", CheckboxArgs{Name: "ok", Hidden: true}},
		{"switch", SwitchArgs{Name: "on", Hidden: true}},
		{"slider", SliderArgs{Name: "vol", Hidden: true}},
		{"radio-group", RadioGroupArgs{Name: "plan", Hidden: true}},
		{"field", FieldArgs{Label: "Secret", Hidden: true}},
	} {
		out, err := Capture(tpl, tc.name, tc.data)
		if err != nil {
			t.Fatalf("%s render failed: %v", tc.name, err)
		}
		if !strings.Contains(string(out), " hidden") {
			t.Fatalf("%s missing hidden attribute: %s", tc.name, out)
		}
	}
}
