package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestNavTreeSubgroupsAndHeaderActions(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	out, err := Capture(tpl, "nav-tree", NavTreeArgs{
		ID:        "workspace-nav",
		AriaLabel: "Workspace",
		Items: []NavTreeItem{
			{Label: "Inbox", Href: "/inbox", Count: "3"},
		},
		Groups: []NavTreeGroup{
			{
				ID:      "grp-panels",
				Class:   "panels-group",
				Label:   "Panels",
				Count:   "2",
				Open:    true,
				Attrs:   map[string]string{"data-group": "panels"},
				Actions: template.HTML(`<button type="button" data-slot="button" data-variant="ghost" data-size="icon-xs" aria-label="New folder">+</button>`),
				Subgroups: []NavTreeSubgroup{
					{
						ID:      "sub-sales",
						Class:   "folder-sales",
						Label:   "Sales Folder",
						Count:   "1",
						Open:    true,
						Attrs:   map[string]string{"data-folder-id": "sales"},
						Actions: template.HTML(`<button type="button" data-slot="button" data-variant="ghost" data-size="icon-xs" aria-label="Share Sales Folder">Share</button>`),
						Items: []NavTreeItem{
							{Label: "Pipeline Panel", Href: "/panels/pipeline", Current: true},
						},
					},
					{
						ID:        "sub-archive",
						Label:     "Archive",
						Collapsed: true,
						Items: []NavTreeItem{
							{Label: "Legacy Panel", Href: "/panels/legacy"},
						},
					},
				},
				Items: []NavTreeItem{
					{Label: "Overview", Href: "/panels/overview"},
				},
			},
			{
				ID:      "sec-data",
				Caption: "Data",
				Actions: template.HTML(`<button type="button" aria-label="New data folder">+</button>`),
				Subgroups: []NavTreeSubgroup{
					{
						Label: "Finance Folder",
						Open:  true,
						Items: []NavTreeItem{
							{Label: "Invoices", Href: "/data/invoices"},
						},
					},
				},
			},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	html := string(out)

	for _, want := range []string{
		`<details id="grp-panels" class="ui-nav-tree__group panels-group" open data-group="panels">`,
		`<span class="ui-nav-tree__summary-label">Panels</span>`,
		`<span class="ui-nav-tree__summary-meta"><span class="ui-muted">2</span><span class="ui-nav-tree__actions"><button type="button" data-slot="button" data-variant="ghost" data-size="icon-xs" aria-label="New folder">+</button></span></span>`,
		`<div class="ui-nav-tree__subgroups">`,
		`<details id="sub-sales" class="ui-nav-tree__subgroup folder-sales" open data-folder-id="sales">`,
		`<span class="ui-nav-tree__summary-label">Sales Folder</span>`,
		`aria-label="Share Sales Folder"`,
		`href="/panels/pipeline" aria-current="page"`,
		`<details id="sub-archive" class="ui-nav-tree__subgroup">`,
		`href="/panels/overview"`,
		`<div id="sec-data" class="ui-nav-tree__section"><div class="ui-nav-tree__section-head"><p class="ui-nav-tree__caption">Data</p><div class="ui-nav-tree__actions"><button type="button" aria-label="New data folder">+</button></div></div>`,
		`Finance Folder`,
		`href="/data/invoices"`,
	} {
		if !strings.Contains(html, want) {
			t.Errorf("nav-tree output missing %q:\n%s", want, html)
		}
	}

	if strings.Contains(html, `<details id="sub-archive" class="ui-nav-tree__subgroup" open`) {
		t.Errorf("collapsed subgroup must not emit open attribute:\n%s", html)
	}
}

func TestNavTreeSubgroupsDictAndUnsafeAttrs(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	dictOut, err := Capture(tpl, "nav-tree", map[string]any{
		"Groups": []map[string]any{
			{
				"Label":   "Data",
				"Actions": template.HTML(`<button type="button">Add</button>`),
				"Subgroups": []map[string]any{
					{
						"Label":     "Finance",
						"Count":     "2",
						"Collapsed": true,
						"Actions":   template.HTML(`<button type="button">Rename</button>`),
						"Items": []map[string]any{
							{"Label": "Invoices", "Href": "/invoices"},
						},
					},
				},
			},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	dictHTML := string(dictOut)
	for _, want := range []string{
		`<details class="ui-nav-tree__group" open>`,
		`<details class="ui-nav-tree__subgroup">`,
		`>Add</button>`,
		`>Rename</button>`,
		`href="/invoices"`,
	} {
		if !strings.Contains(dictHTML, want) {
			t.Errorf("dict nav-tree output missing %q:\n%s", want, dictHTML)
		}
	}

	// Unsafe event handler attribute on group or subgroup must be rejected.
	if _, err := Capture(tpl, "nav-tree", NavTreeArgs{
		Groups: []NavTreeGroup{
			{Label: "Bad", Attrs: map[string]string{"onclick": "alert(1)"}},
		},
	}); err == nil {
		t.Errorf("expected unsafe group Attrs onclick to be rejected")
	}
	if _, err := Capture(tpl, "nav-tree", NavTreeArgs{
		Groups: []NavTreeGroup{
			{
				Label: "Panels",
				Subgroups: []NavTreeSubgroup{
					{Label: "BadSub", Attrs: map[string]string{"onerror": "alert(1)"}},
				},
			},
		},
	}); err == nil {
		t.Errorf("expected unsafe subgroup Attrs onerror to be rejected")
	}

	// CSS token rules for nested subgroups and header actions must be bundled in ely-controls.css.
	css, err := Files.ReadFile("assets/ely-controls.css")
	if err != nil {
		t.Fatal(err)
	}
	cssText := string(css)
	for _, want := range []string{
		`.ui-nav-tree__subgroup`,
		`.ui-nav-tree__subgroups`,
		`.ui-nav-tree__summary-label`,
		`.ui-nav-tree__summary-meta`,
		`.ui-nav-tree__actions`,
		`.ui-nav-tree__section-head`,
	} {
		if !strings.Contains(cssText, want) {
			t.Errorf("ely-controls.css missing %q", want)
		}
	}
}
