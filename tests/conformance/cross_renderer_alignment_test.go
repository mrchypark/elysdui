package conformance_test

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var definePattern = regexp.MustCompile(`\{\{define "([^"]+)"\}\}`)

// TestCrossRendererPatternAlignment automatically discovers every public
// template in ui/gohtmx/templates/ely-{patterns,controls}.html and verifies
// that adapters/gpui/src/catalogue.rs handles its corresponding basic/<name>.
func TestCrossRendererPatternAlignment(t *testing.T) {
	root := filepath.Join("..", "..")
	gpuiCatalogue, err := os.ReadFile(filepath.Join(root, "adapters", "gpui", "src", "catalogue.rs"))
	if err != nil {
		t.Fatal(err)
	}
	gpuiSrc := string(gpuiCatalogue)

	internalHelpers := map[string]bool{
		"card-inner":         true,
		"data-table-toolbar": true,
		"data-table-cell":    true,
		"nav-tree-item":      true,
	}

	files := []string{
		filepath.Join("ui", "gohtmx", "templates", "ely-patterns.html"),
		filepath.Join("ui", "gohtmx", "templates", "ely-controls.html"),
	}
	shadcnFiles, err := filepath.Glob(filepath.Join(root, "ui", "gohtmx", "templates", "shadcn-*.html"))
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range shadcnFiles {
		rel, err := filepath.Rel(root, f)
		if err != nil {
			t.Fatal(err)
		}
		files = append(files, rel)
	}

	seen := map[string]bool{}
	for _, rel := range files {
		raw, err := os.ReadFile(filepath.Join(root, rel))
		if err != nil {
			t.Fatal(err)
		}
		for _, match := range definePattern.FindAllStringSubmatch(string(raw), -1) {
			name := match[1]
			if internalHelpers[name] || seen[name] {
				continue
			}
			seen[name] = true
			if !strings.Contains(gpuiSrc, `"basic/`+name+`"`) {
				t.Errorf("adapters/gpui/src/catalogue.rs missing handler for \"basic/%s\" (defined in %s)", name, rel)
			}
		}
	}
	if len(seen) < 55 {
		t.Fatalf("expected at least 55 public templates discovered, got %d", len(seen))
	}
}

// TestSemanticToneAndThemeParity verifies that semantic tone tokens and
// [data-theme='dark'] selectors stay aligned across CSS and theme builders.
func TestSemanticToneAndThemeParity(t *testing.T) {
	root := filepath.Join("..", "..")
	controlsCSS, err := os.ReadFile(filepath.Join(root, "ui", "gohtmx", "assets", "ely-controls.css"))
	if err != nil {
		t.Fatal(err)
	}
	patternsCSS, err := os.ReadFile(filepath.Join(root, "ui", "gohtmx", "assets", "ely-patterns.css"))
	if err != nil {
		t.Fatal(err)
	}
	themeGo, err := os.ReadFile(filepath.Join(root, "ui", "gohtmx", "theme.go"))
	if err != nil {
		t.Fatal(err)
	}

	for _, want := range []string{
		`:root[data-theme='dark'] [data-slot="badge"][data-variant="success"]`,
		`:root[data-theme='dark'] [data-slot="badge"][data-variant="warning"]`,
		`:root[data-theme='dark'] [data-slot="badge"][data-variant="info"]`,
		`:root[data-theme='dark'] [data-slot="badge"][data-variant="destructive"]`,
		`.ui-toast[data-tone="warning"]`,
		`.ui-toast[data-tone="success"]`,
		`.ui-toast[data-tone="info"]`,
		`.ui-stepper__step[data-status="waiting"]`,
		`.ui-stepper__step[data-status="failed"]`,
	} {
		if !strings.Contains(string(controlsCSS), want) {
			t.Errorf("ui/gohtmx/assets/ely-controls.css missing semantic rule %q", want)
		}
	}

	for _, want := range []string{
		`.ui-alert[data-tone="error"]`,
		`.ui-alert[data-tone="warning"]`,
		`.ui-alert[data-tone="success"]`,
		`.ui-alert[data-tone="info"]`,
		`.ui-timeline li[data-status="running"]`,
		`.ui-timeline li[data-status="waiting"]`,
		`.ui-timeline li[data-status="succeeded"]`,
		`.ui-timeline li[data-status="failed"]`,
	} {
		if !strings.Contains(string(patternsCSS), want) {
			t.Errorf("ui/gohtmx/assets/ely-patterns.css missing semantic rule %q", want)
		}
	}

	for _, token := range []string{
		"--color-paper", "--surface", "--sidebar", "--color-ink", "--color-muted",
		"--color-line", "--border", "--color-accent", "--accent-hover", "--accent-tint",
		"--on-accent", "--focus", "--draft", "--draft-tint", "--approved",
		"--approved-tint", "--warning", "--warning-tint", "--error", "--error-tint",
	} {
		if !strings.Contains(string(themeGo), token) {
			t.Errorf("ui/gohtmx/theme.go missing semantic token %q", token)
		}
	}
}
