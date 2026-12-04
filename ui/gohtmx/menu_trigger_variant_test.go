package ui_test

import (
	"testing"

	ui "github.com/mrchypark/elysdui/ui/gohtmx"
)

func TestMenuTriggerUsesNeutralVariant(t *testing.T) {
	tpl, err := ui.NewTemplates()
	if err != nil {
		t.Fatal(err)
	}
	markup, err := ui.Capture(tpl, "menu", ui.MenuArgs{
		ID: "language", Label: "English",
		Items: []ui.MenuItem{{Label: "English", Value: "en"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, node := range menuAliasNodes(t, string(markup)) {
		if _, trigger := node["data-ui-menu-trigger"]; trigger {
			if node["data-variant"] != "outline" {
				t.Fatalf("menu trigger variant = %q, want neutral outline", node["data-variant"])
			}
			if node["aria-haspopup"] != "menu" || node["popovertarget"] != "language-popup" {
				t.Fatal("menu trigger lost its popover semantics")
			}
			return
		}
	}
	t.Fatal("menu trigger is missing")
}
