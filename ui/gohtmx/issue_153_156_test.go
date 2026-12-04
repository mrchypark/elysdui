package ui

import (
	"html/template"
	"os"
	"strings"
	"testing"
)

func TestIssues153To156(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// #153: description-list Compact / Dense / Layout
	dlHTML, err := Capture(tpl, "description-list", DescriptionListArgs{
		ID:      "profile-dl",
		Layout:  "auto-1fr",
		Compact: true,
		Items:   []DescriptionItem{{Label: "Role", Value: "Admin"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-density="compact"`, `data-layout="auto-1fr"`} {
		if !strings.Contains(string(dlHTML), want) {
			t.Fatalf("description-list missing %q: %s", want, dlHTML)
		}
	}

	// #154: popover & dialog Placement / Size + @starting-style CSS
	dlgHTML, err := Capture(tpl, "dialog", DialogArgs{ID: "dlg1", Title: "Info", Placement: "top", Size: "sm"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(dlgHTML), `data-placement="top"`) || !strings.Contains(string(dlgHTML), `data-size="sm"`) {
		t.Fatalf("dialog missing placement/size: %s", dlgHTML)
	}
	popHTML, err := Capture(tpl, "popover", PopoverArgs{ID: "pop2", TriggerLabel: "Open", Placement: "bottom-end", Size: "md"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(popHTML), `data-placement="bottom-end"`) || !strings.Contains(string(popHTML), `data-size="md"`) {
		t.Fatalf("popover missing placement/size: %s", popHTML)
	}

	// #155: drawer HeaderActions, Width/Size, Floating
	drwHTML, err := Capture(tpl, "drawer", DrawerArgs{
		ID:            "alert-drawer",
		Title:         "Alerts",
		Width:         "22rem",
		Floating:      true,
		HeaderActions: template.HTML(`<button type="button">Clear</button>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-variant="floating"`, `--ui-drawer-w:22rem`, `ui-drawer__actions`, `Clear`} {
		if !strings.Contains(string(drwHTML), want) {
			t.Fatalf("drawer missing %q: %s", want, drwHTML)
		}
	}

	// #156: app-toolbar Modes & MobileBrand + app-shell MobileBrand
	tbHTML, err := Capture(tpl, "app-toolbar", AppToolbarArgs{
		ID:          "tb",
		MobileBrand: template.HTML(`<span>Brand</span>`),
		Modes: &TabsArgs{
			ID:      "topbar-modes",
			Variant: "segmented",
			Items:   []TabItem{{Label: "Workspace", Href: "/"}, {Label: "Studio", Href: "/studio"}},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`ely-app-toolbar__mobile-brand`, `ely-app-toolbar__modes`, `data-variant="segmented"`} {
		if !strings.Contains(string(tbHTML), want) {
			t.Fatalf("app-toolbar missing %q: %s", want, tbHTML)
		}
	}

	controlsCSS, err := os.ReadFile("assets/ely-controls.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`@starting-style`, `prefers-reduced-motion:no-preference`, `.ui-drawer[data-variant="floating"]`, `.ui-dl[data-layout="auto-1fr"]`} {
		if !strings.Contains(string(controlsCSS), want) {
			t.Fatalf("ely-controls.css missing %q", want)
		}
	}
}
