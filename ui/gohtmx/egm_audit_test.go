package ui

import (
	"html/template"
	"io/fs"
	"strings"
	"testing"
)

func TestEgmProactiveAuditFixes(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// 1. withProps preserves struct fields on ClearableInputArgs & PasswordInputArgs
	clrHTML, err := Capture(tpl, "clearable-input", ClearableInputArgs{
		ID:          "search-q",
		Name:        "q",
		Value:       "hello",
		Placeholder: "Search...",
		Required:    true,
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`name="q"`, `value="hello"`, `placeholder="Search..."`, `required`} {
		if !strings.Contains(string(clrHTML), want) {
			t.Fatalf("clearable-input struct dropped %q: %s", want, clrHTML)
		}
	}
	pwdHTML, err := Capture(tpl, "password-input", PasswordInputArgs{
		ID:       "pwd",
		Name:     "password",
		Value:    "secret",
		Disabled: true,
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`type="password"`, `name="password"`, `value="secret"`, `disabled`} {
		if !strings.Contains(string(pwdHTML), want) {
			t.Fatalf("password-input struct dropped %q: %s", want, pwdHTML)
		}
	}

	// 2. ToastArgs.Dismissible: ptr(false) omits close button
	f := false
	toastHTML, err := Capture(tpl, "toast", ToastArgs{Title: "Saved", Dismissible: &f})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(toastHTML), `ui-toast__close`) {
		t.Fatalf("toast with Dismissible=false should not render close button: %s", toastHTML)
	}

	// 3. tableColumnInfo & tableCellInfo preserve map[string]any Attrs from dict
	tblHTML, err := Capture(tpl, "table", map[string]any{
		"Columns": []any{map[string]any{"Label": "Name", "Attrs": map[string]any{"data-col": "name"}}},
		"Rows": []TableRow{{
			Cells: []any{map[string]any{"Text": "Alice", "Colspan": 2, "Attrs": map[string]any{"data-cell": "alice"}}},
		}},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-col="name"`, `data-cell="alice"`, `colspan="2"`} {
		if !strings.Contains(string(tblHTML), want) {
			t.Fatalf("table dict Attrs missing %q: %s", want, tblHTML)
		}
	}

	// 4. Assets() returns embedded assets FS
	afs, err := Assets()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := fs.Stat(afs, "ui-controls.js"); err != nil {
		t.Fatalf("Assets() missing ui-controls.js: %v", err)
	}

	// 5. SignaturePadArgs.TypeLabel is honored
	sigHTML, err := Capture(tpl, "signature-pad", SignaturePadArgs{ID: "sig", Name: "sig", TypeLabel: "서명 입력"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(sigHTML), `서명 입력`) {
		t.Fatalf("signature-pad ignored TypeLabel: %s", sigHTML)
	}

	// 6. GraphNode.Href renders SVG <a>
	gHTML, err := Capture(tpl, "graph", GraphArgs{
		Nodes: []GraphNode{{ID: "n1", Label: "Node", X: 10, Y: 10, Href: "/nodes/n1"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(gHTML), `<a href="/nodes/n1">`) {
		t.Fatalf("graph missing node Href link: %s", gHTML)
	}

	// 7. data-table Compact mode preserves Class, Attrs, Row ID/Class/Attrs/Subrow, TableCell
	dtHTML, err := Capture(tpl, "data-table", DataTableArgs{
		ID:      "dt-c",
		Class:   "custom-dt",
		Compact: true,
		Attrs:   map[string]string{"data-test": "dt"},
		Columns: []TableColumn{{Label: "A"}, {Label: "B"}},
		Rows: []DataTableRow{{
			ID:     "r1",
			Class:  "row-hi",
			Attrs:  map[string]string{"data-row": "1"},
			Cells:  []any{TableCell{Text: "Merged", Colspan: 2, Class: "c-span"}},
			Subrow: &TableSubrow{Body: template.HTML("<b>Detail</b>")},
		}},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`custom-dt`, `data-test="dt"`, `id="r1"`, `class="row-hi"`, `data-row="1"`, `colspan="2"`, `class="c-span"`, `ui-table-subrow`, `<b>Detail</b>`} {
		if !strings.Contains(string(dtHTML), want) {
			t.Fatalf("compact data-table missing %q: %s", want, dtHTML)
		}
	}

	// 8. ChartArgs, CalendarArgs, BreadcrumbItem, ChipArgs.Disabled, PopoverArgs.Placement, StatCardArgs.Variant
	chHTML, err := Capture(tpl, "chart", ChartArgs{ID: "ch1", Class: "ch-cls", Label: "CPU", Attrs: map[string]string{"data-ch": "1"}})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(chHTML), `id="ch1"`) || !strings.Contains(string(chHTML), `ch-cls`) || !strings.Contains(string(chHTML), `data-ch="1"`) {
		t.Fatalf("chart missing ID/Class/Attrs: %s", chHTML)
	}

	chipHTML, err := Capture(tpl, "chip", ChipArgs{Label: "Locked", Href: "/x", Dismissible: true, Disabled: true, Variant: "warning"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(chipHTML), `aria-disabled="true"`) || strings.Contains(string(chipHTML), `href="/x"`) || !strings.Contains(string(chipHTML), `data-tone="warning"`) {
		t.Fatalf("chip disabled/tone unexpected: %s", chipHTML)
	}

	popHTML, err := Capture(tpl, "popover", PopoverArgs{ID: "pop1", TriggerLabel: "Open", Placement: "top"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(popHTML), `data-placement="top"`) {
		t.Fatalf("popover missing data-placement: %s", popHTML)
	}
}
