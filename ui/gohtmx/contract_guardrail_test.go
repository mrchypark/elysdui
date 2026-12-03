package ui

import (
	"bytes"
	"strings"
	"testing"
)

func TestContractGuardrailCommonPropsAndXSS(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// Every core/pattern/control template must accept ID, Class, and validated Attrs
	// without error, and must reject unsafe event handler attributes.
	templates := []struct {
		name  string
		extra map[string]any
	}{
		{"button", map[string]any{"Label": "Go"}},
		{"input", nil},
		{"textarea", nil},
		{"select", nil},
		{"checkbox", nil},
		{"switch", nil},
		{"progress", nil},
		{"badge", map[string]any{"Text": "New"}},
		{"separator", nil},
		{"kbd", map[string]any{"Text": "K"}},
		{"field-label", map[string]any{"Label": "Name"}},
		{"field-description", map[string]any{"Text": "Help"}},
		{"card", map[string]any{"Title": "Card"}},
		{"stack", map[string]any{"Content": "Stack"}},
		{"grid", map[string]any{"Content": "Grid"}},
		{"code-block", map[string]any{"Content": "code"}},
		{"avatar", map[string]any{"Text": "AB"}},
		{"alert", map[string]any{"Content": "Alert"}},
		{"empty-state", map[string]any{"Title": "Empty"}},
		{"accordion", nil},
		{"breadcrumb", nil},
		{"timeline", nil},
		{"menu", map[string]any{"Label": "Menu"}},
		{"table", nil},
		{"dialog", nil},
		{"tabs", nil},
		{"drawer", nil},
		{"toast", map[string]any{"Content": "Hi"}},
		{"toast-stack", nil},
		{"pagination", nil},
		{"pager", nil},
		{"stepper", nil},
		{"popover", map[string]any{"TriggerLabel": "Open"}},
		{"field", map[string]any{"Label": "Name"}},
		{"diff", map[string]any{"Title": "Changes"}},
		{"diff-row", map[string]any{"Label": "Name", "Before": "A", "After": "B"}},
		{"stat-card", map[string]any{"Label": "Runs", "Value": "42"}},
		{"kpi-card", map[string]any{"Label": "Runs", "Value": "42"}},
		{"description-list", nil},
		{"dl", nil},
		{"action-bar", map[string]any{"Summary": "Ready"}},
		{"sticky-footer", map[string]any{"Summary": "Ready"}},
		{"nav-tree", nil},
		{"sidebar-tree", nil},
		{"chip", map[string]any{"Label": "Filter"}},
		{"chip-group", nil},
		{"pin-bar", nil},
		{"radio-group", nil},
		{"clearable-input", nil},
		{"password-input", nil},
		{"combobox", nil},
	}

	for _, tc := range templates {
		t.Run(tc.name, func(t *testing.T) {
			props := map[string]any{
				"ID":    "guard-" + tc.name,
				"Class": "guard-class",
				"Attrs": map[string]string{"data-guardrail": "ok"},
			}
			for k, v := range tc.extra {
				props[k] = v
			}
			var out bytes.Buffer
			if err := tpl.ExecuteTemplate(&out, tc.name, props); err != nil {
				t.Fatalf("template %q failed with common props: %v", tc.name, err)
			}
			s := out.String()
			if !strings.Contains(s, `data-guardrail="ok"`) {
				t.Errorf("template %q did not emit data-guardrail attr:\n%s", tc.name, s)
			}
			if !strings.Contains(s, `guard-class`) {
				t.Errorf("template %q did not emit Class:\n%s", tc.name, s)
			}

			// Unsafe attribute must be rejected.
			badProps := map[string]any{
				"ID":    "guard-bad-" + tc.name,
				"Attrs": map[string]string{"onclick": "alert(1)"},
			}
			for k, v := range tc.extra {
				badProps[k] = v
			}
			out.Reset()
			if err := tpl.ExecuteTemplate(&out, tc.name, badProps); err == nil {
				t.Errorf("template %q accepted unsafe onclick attribute", tc.name)
			}
		})
	}
}
