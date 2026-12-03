package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestIssue109CompleteTypedBuilders(t *testing.T) {
	tpl, err := NewTemplatesForLocale("ko")
	if err != nil {
		t.Fatal(err)
	}

	val := 42
	minVal := 0
	maxVal := 100
	dec := false

	cases := []struct {
		name string
		args any
		want string
	}{
		{"alert", AlertArgs{ID: "a1", Class: "warn", Title: "Note", Body: template.HTML(`<em>OK</em>`), Urgent: true}, `role="alert"`},
		{"code-block", CodeBlockArgs{ID: "cb1", Class: "mono", Label: "JSON", Content: `{"ok":true}`}, `<pre id="cb1"`},
		{"input", InputArgs{ID: "in1", Name: "email", Type: "email", Placeholder: "a@b.com", Required: true, Attrs: map[string]string{"hx-get": "/check"}}, `type="email"`},
		{"select", SelectArgs{ID: "sel1", Name: "role", Placeholder: "Choose", Value: "admin", Options: []Option{{Value: "admin", Label: "Admin"}}}, `<option value="admin" selected>Admin</option>`},
		{"textarea", TextareaArgs{ID: "ta1", Name: "bio", Rows: 4, Value: "hello"}, `rows="4"`},
		{"checkbox", CheckboxArgs{ID: "chk1", Name: "agree", Checked: true}, `checked`},
		{"switch", SwitchArgs{ID: "sw1", Name: "dark", Size: "sm", Checked: true}, `role="switch"`},
		{"slider", SliderArgs{ID: "sl1", Name: "vol", Value: &val, Min: &minVal, Max: &maxVal}, `value="42"`},
		{"progress", ProgressArgs{ID: "pr1", Value: &val, Max: 100}, `value="42"`},
		{"radio-group", RadioGroupArgs{ID: "rg1", Name: "plan", Value: "pro", Options: []Option{{Value: "pro", Label: "Pro"}}}, `value="pro" checked`},
		{"separator", SeparatorArgs{ID: "sep1", Decorative: &dec}, `<hr id="sep1"`},
		{"kbd", KbdArgs{ID: "k1", Text: "Esc"}, `>Esc</kbd>`},
		{"kbd-group", KbdGroupArgs{ID: "kg1", Keys: []string{"Ctrl", "K"}}, `Ctrl`},
		{"field-label", FieldLabelArgs{For: "in1", Label: "Email", Required: true}, `<small>필수</small>`},
		{"field-description", FieldDescriptionArgs{ID: "fd1", Text: "Help"}, `id="fd1"`},
		{"datalist", DatalistArgs{ID: "dl1", Options: []Option{{Value: "v1", Label: "L1"}}}, `label="L1"`},
		{"stack", StackArgs{ID: "st1", Horizontal: true, Content: "Row"}, `ui-stack--row`},
		{"grid", GridArgs{ID: "gr1", Content: "Cell"}, `class="ui-grid"`},
		{"avatar", AvatarArgs{ID: "av1", Text: "CY", Label: "CY"}, `>CY</span>`},
		{"empty-state", EmptyStateArgs{ID: "es1", Title: "None", HeadingLevel: 2}, `<h2>None</h2>`},
		{"accordion", AccordionArgs{ID: "ac1", Items: []AccordionItem{{Label: "Q", Body: template.HTML(`<p>A</p>`), Open: true}}}, `<details class="ui-card" open>`},
		{"breadcrumb", BreadcrumbArgs{ID: "bc1", Items: []BreadcrumbItem{{Label: "Home", Href: "/"}, {Label: "Now"}}}, `aria-current="page"`},
		{"timeline", TimelineArgs{ID: "tl1", Items: []TimelineItem{{Time: "10:00", Label: "Init", Body: template.HTML(`<span>Done</span>`)}}}, `<span>Done</span>`},
		{"menu", MenuArgs{ID: "mn1", Label: "Actions", Items: []MenuItem{{Label: "Edit", Value: "edit"}}}, `role="menu"`},
		{"app-shell", AppShellArgs{ID: "sh1", Header: template.HTML(`<b>H</b>`), Main: template.HTML(`<p>M</p>`)}, `data-ui-component="app-shell"`},
		{"app-toolbar", AppToolbarArgs{ID: "tb1", Leading: template.HTML(`<span>L</span>`)}, `class="ely-app-toolbar"`},
		{"app-sidebar", AppSidebarArgs{ID: "sb1", Label: "Nav", Content: template.HTML(`<a>A</a>`)}, `aria-label="Nav"`},
		{"app-inspector", AppInspectorArgs{ID: "insp1", Title: "Info", Content: template.HTML(`<p>I</p>`)}, `aria-label="인스펙터 닫기"`},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			out, err := Capture(tpl, tc.name, tc.args)
			if err != nil {
				t.Fatalf("Capture(%q) failed: %v", tc.name, err)
			}
			if !strings.Contains(string(out), tc.want) {
				t.Errorf("%s output missing %q:\n%s", tc.name, tc.want, out)
			}
		})
	}
}
