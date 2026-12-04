package conformance_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// TestCrossRendererPatternAlignment verifies that shared pattern names added to
// ui/gohtmx also have matching basic/* handlers in adapters/gpui/src/catalogue.rs.
func TestCrossRendererPatternAlignment(t *testing.T) {
	root := filepath.Join("..", "..")
	gpuiCatalogue, err := os.ReadFile(filepath.Join(root, "adapters", "gpui", "src", "catalogue.rs"))
	if err != nil {
		t.Fatal(err)
	}
	gpuiSrc := string(gpuiCatalogue)

	patternsRaw, err := os.ReadFile(filepath.Join(root, "ui", "gohtmx", "templates", "ely-patterns.html"))
	if err != nil {
		t.Fatal(err)
	}
	controlsRaw, err := os.ReadFile(filepath.Join(root, "ui", "gohtmx", "templates", "ely-controls.html"))
	if err != nil {
		t.Fatal(err)
	}
	gohtmxTemplates := string(patternsRaw) + "\n" + string(controlsRaw)

	sharedPatterns := []string{
		"description-list",
		"dl",
		"chip-group",
		"pin-bar",
		"action-bar",
		"sticky-footer",
		"pagination",
		"pager",
		"stepper",
		"drawer",
		"stat-card",
		"kpi-card",
		"diff",
		"diff-row",
		"skeleton",
		"workbench",
		"studio-layout",
		"timeline",
		"graph",
		"node-graph",
		"menu",
		"nav-tree",
		"sidebar-tree",
	}

	for _, name := range sharedPatterns {
		if !strings.Contains(gohtmxTemplates, `{{define "`+name+`"}}`) {
			t.Errorf("ui/gohtmx missing template %q", name)
		}
		if !strings.Contains(gpuiSrc, `"basic/`+name+`"`) {
			t.Errorf("adapters/gpui/src/catalogue.rs missing handler for \"basic/%s\"", name)
		}
	}
}
