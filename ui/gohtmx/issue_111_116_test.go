package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestIssues111To116(t *testing.T) {
	tpl, err := NewTemplatesForLocale("ko")
	if err != nil {
		t.Fatal(err)
	}

	// #111 SearchPalette CSS defaults
	cssBytes, err := Files.ReadFile("assets/ely-api-interaction.css")
	if err != nil {
		t.Fatal(err)
	}
	css := string(cssBytes)
	for _, want := range []string{
		`.ely-interaction__palette,`,
		`height:auto`,
		`flex:0 1 auto;display:flex;flex-direction:column`,
		`flex:0 0 auto;width:100%;height:auto`,
		`border-top:1px solid var(--line`,
	} {
		if !strings.Contains(css, want) {
			t.Errorf("ely-api-interaction.css missing %q", want)
		}
	}

	// #112 diff & diff-row
	diffHTML, err := Capture(tpl, "diff", DiffArgs{
		ID:     "proposal-diff",
		Title:  "Entity Update",
		Status: "Draft",
		Actor:  "alice",
		Reason: "Fix typo",
		Rows: []DiffRowArgs{
			{Label: "Title", Before: "Old", After: "New", ExcludeName: "exclude", ExcludeValue: "title"},
			{Label: "Note", Before: "x", AfterBody: template.HTML(`<input name="note" value="y">`)},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-diff"`, `class="ui-diff-row"`, `name="exclude"`, `<input name="note" value="y">`, `Draft`} {
		if !strings.Contains(string(diffHTML), want) {
			t.Errorf("diff missing %q:\n%s", want, diffHTML)
		}
	}

	// #113 stat-card & description-list
	statHTML, err := Capture(tpl, "stat-card", StatCardArgs{
		ID: "kpi-1", Href: "/alerts", Urgent: true, Label: "Open Alerts", Value: "12", Delta: "+3",
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`<a `, `class="ui-stat-card is-urgent"`, `href="/alerts"`, `12`, `&#43;3`} {
		if !strings.Contains(string(statHTML), want) {
			t.Errorf("stat-card missing %q:\n%s", want, statHTML)
		}
	}

	dlHTML, err := Capture(tpl, "description-list", DescriptionListArgs{
		ID:      "meta-dl",
		Columns: 3,
		Items: []DescriptionItem{
			{Label: "ID", Value: "run_123", Code: true},
			{Label: "Latency", Value: "42ms", Numeric: true},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`<dl `, `data-columns="3"`, `<code>run_123</code>`, `class="ui-tabular"`} {
		if !strings.Contains(string(dlHTML), want) {
			t.Errorf("description-list missing %q:\n%s", want, dlHTML)
		}
	}

	// #114 action-bar / sticky-footer
	barHTML, err := Capture(tpl, "action-bar", ActionBarArgs{
		ID:      "review-bar",
		Summary: "2 changes staged",
		Actions: template.HTML(`<button type="submit">Approve</button>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`<footer `, `class="ui-action-bar"`, `2 changes staged`, `>Approve</button>`} {
		if !strings.Contains(string(barHTML), want) {
			t.Errorf("action-bar missing %q:\n%s", want, barHTML)
		}
	}

	// #115 nav-tree / sidebar-tree
	treeHTML, err := Capture(tpl, "nav-tree", NavTreeArgs{
		ID: "ws-tree",
		Groups: []NavTreeGroup{
			{
				Label: "Entities",
				Count: "4",
				Open:  true,
				Items: []NavTreeItem{
					{Label: "Users", Href: "/entities/users", Current: true, Count: "12", Trailing: template.HTML(`<button type="button">Pin</button>`)},
				},
			},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-nav-tree"`, `<details class="ui-nav-tree__group" open>`, `aria-current="page"`, `class="ui-nav-tree__trailing"`, `>Pin</button>`} {
		if !strings.Contains(string(treeHTML), want) {
			t.Errorf("nav-tree missing %q:\n%s", want, treeHTML)
		}
	}

	// #116 chip & chip-group / pin-bar
	filterHTML, err := Capture(tpl, "chip-group", ChipGroupArgs{
		ID:    "stream-filters",
		Label: "Stream filters",
		Items: []ChipArgs{
			{Label: "Errors", Name: "level", Value: "error", Pressed: true},
			{Label: "Pinned", Href: "/pinned", Dismissible: true, RemoveAttrs: map[string]string{"hx-delete": "/pins/1"}},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`aria-pressed="true"`, `class="ui-chip__link"`, `hx-delete="/pins/1"`, `class="ui-chip__remove"`} {
		if !strings.Contains(string(filterHTML), want) {
			t.Errorf("chip-group missing %q:\n%s", want, filterHTML)
		}
	}

	emptyPinHTML, err := Capture(tpl, "pin-bar", ChipGroupArgs{ID: "pins", EmptyText: "No pinned items"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(emptyPinHTML), "No pinned items") {
		t.Errorf("pin-bar empty state missing text:\n%s", emptyPinHTML)
	}
}
