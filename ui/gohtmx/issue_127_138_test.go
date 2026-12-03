package ui

import (
	"html/template"
	"os"
	"strings"
	"testing"
)

func TestIssues127To138(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// #127: ThemeTokens emits all 19 semantic tokens for light and dark.
	css := string(BrandThemeCSS(BrandGreenPalette()))
	for _, token := range []string{
		"--color-paper:", "--surface:", "--sidebar:", "--color-ink:", "--color-muted:",
		"--color-line:", "--border:", "--color-accent:", "--accent-hover:", "--accent-tint:",
		"--on-accent:", "--focus:", "--draft:", "--draft-tint:", "--approved:",
		"--approved-tint:", "--warning:", "--warning-tint:", "--error:", "--error-tint:",
	} {
		if !strings.Contains(css, token) {
			t.Fatalf("BrandThemeCSS missing token %q", token)
		}
	}

	// #128 & #129 & #130 & #132 & #133 & #134 & #137 & #138 in CSS
	controlsCSS, err := os.ReadFile("assets/ely-controls.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, selector := range []string{
		`:root[data-theme='dark'] [data-slot="badge"][data-variant="success"]`,
		`[data-slot="radio-group"][data-variant="segmented"] [data-slot="radio-item"]:has(:focus-visible)`,
		`.ui-toast[data-tone="warning"]`,
		`.ui-toast[data-tone="success"]`,
		`.ui-toast[data-tone="info"]`,
		`.ui-nav-tree__link[aria-current="page"]`,
		`.ui-nav-tree__link[aria-disabled="true"]`,
		`.ui-nav-tree__caption`,
		`[data-ui-component="tabs"][data-variant="segmented"]`,
		`@media (max-width:64rem){.ui-drawer[data-mode="inline"]`,
		`.ui-diff-row__before del`,
		`.ui-diff-row__after ins`,
		`.ui-badge__dot`,
		`.ui-skeleton`,
	} {
		if !strings.Contains(string(controlsCSS), selector) {
			t.Fatalf("ely-controls.css missing %q", selector)
		}
	}

	patternsCSS, err := os.ReadFile("assets/ely-patterns.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, selector := range []string{
		`.ui-alert[data-tone="error"]`,
		`.ui-alert[data-tone="warning"]`,
		`.ui-alert[data-tone="success"]`,
		`.ui-alert[data-tone="info"]`,
		`.ui-menu-panel [role=menuitem][data-variant=destructive]`,
		`.ui-table[data-density='compact']`,
	} {
		if !strings.Contains(string(patternsCSS), selector) {
			t.Fatalf("ely-patterns.css missing %q", selector)
		}
	}

	// #130: alert renders data-tone
	alertHTML, err := Capture(tpl, "alert", AlertArgs{Title: "Warn", Variant: "warning", Content: "Careful"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(alertHTML), `data-tone="warning"`) {
		t.Fatalf("expected data-tone=warning on alert: %s", alertHTML)
	}

	// #131: ui-controls.js + ui-client.html toast/chip helpers
	uiControlsJS, err := os.ReadFile("assets/ui-controls.js")
	if err != nil {
		t.Fatal(err)
	}
	for _, fn := range []string{`export function createToast`, `export function createChip`} {
		if !strings.Contains(string(uiControlsJS), fn) {
			t.Fatalf("ui-controls.js missing %q", fn)
		}
	}
	clientTpl, err := Capture(tpl, "ui-client-templates", nil)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(clientTpl), `data-ui-control-template="toast"`) || !strings.Contains(string(clientTpl), `data-ui-control-template="chip"`) {
		t.Fatalf("ui-client-templates missing toast or chip template: %s", clientTpl)
	}

	// #132: nav-tree caption and disabled
	navHTML, err := Capture(tpl, "nav-tree", NavTreeArgs{
		Groups: []NavTreeGroup{{
			Caption: "Workspace",
			Items:   []NavTreeItem{{Label: "Locked", Href: "/locked", Disabled: true}},
		}},
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(navHTML), `ui-nav-tree__caption`) || !strings.Contains(string(navHTML), `aria-disabled="true"`) {
		t.Fatalf("nav-tree missing caption or aria-disabled: %s", navHTML)
	}

	// #133: tabs Variant, PersistKey, Count/Badge, and app-inspector Tabs
	tabsHTML, err := Capture(tpl, "app-inspector", AppInspectorArgs{
		ID:    "insp",
		Title: "Details",
		Tabs: &TabsArgs{
			ID:         "insp-tabs",
			Variant:    "segmented",
			PersistKey: "insp-tab",
			Items:      []TabItem{{Label: "Logs", Value: "logs", Count: "12"}},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-variant="segmented"`, `data-ui-tabs-persist="insp-tab"`, `ui-tab__badge`, `12`} {
		if !strings.Contains(string(tabsHTML), want) {
			t.Fatalf("app-inspector tabs missing %q: %s", want, tabsHTML)
		}
	}

	// #134: drawer LazyURL & CloseURL
	drawerHTML, err := Capture(tpl, "drawer", DrawerArgs{ID: "drw", LazyURL: "/lazy", CloseURL: "/home"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(drawerHTML), `data-ui-drawer-lazy-url="/lazy"`) || !strings.Contains(string(drawerHTML), `data-ui-drawer-close-url="/home"`) {
		t.Fatalf("drawer missing lazy/close URLs: %s", drawerHTML)
	}

	// #135: menu Placement & destructive MenuItem
	menuHTML, err := Capture(tpl, "menu", MenuArgs{
		ID:        "acct",
		Label:     "Account",
		Placement: "top",
		Items:     []MenuItem{{Label: "Log out", Variant: "destructive"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(menuHTML), `data-placement="top"`) || !strings.Contains(string(menuHTML), `data-variant="destructive"`) {
		t.Fatalf("menu missing placement or destructive variant: %s", menuHTML)
	}

	// #136: table Compact & data-table Subrow/TableCell
	tblHTML, err := Capture(tpl, "table", TableArgs{Compact: true, Columns: []TableColumn{{Label: "Name"}}})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(tblHTML), `data-density="compact"`) {
		t.Fatalf("table missing data-density=compact: %s", tblHTML)
	}
	dtHTML, err := Capture(tpl, "data-table", DataTableArgs{
		ID:      "dt",
		Columns: []TableColumn{{Label: "Col1"}, {Label: "Col2"}},
		Rows: []DataTableRow{{
			Cells:  []any{TableCell{Text: "Span", Colspan: 2, Class: "cell-hi"}},
			Subrow: &TableSubrow{Content: "Extra details"},
		}},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`colspan="2"`, `class="cell-hi"`, `ui-table-subrow`, `Extra details`} {
		if !strings.Contains(string(dtHTML), want) {
			t.Fatalf("data-table missing %q: %s", want, dtHTML)
		}
	}

	// #137: diff-row BeforeClass / AfterClass
	diffHTML, err := Capture(tpl, "diff-row", DiffRowArgs{
		Label:       "Status",
		BeforeClass: "ghost-before",
		AfterClass:  "ghost-after",
		BeforeBody:  template.HTML("<del>old</del>"),
		AfterBody:   template.HTML("<ins>new</ins>"),
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(diffHTML), `ui-diff-row__before ghost-before`) || !strings.Contains(string(diffHTML), `ui-diff-row__after ghost-after`) {
		t.Fatalf("diff-row missing BeforeClass/AfterClass: %s", diffHTML)
	}

	// #138: skeleton, badge Dot, combobox AutoSubmit, pin-bar Leading
	skelHTML, err := Capture(tpl, "skeleton", SkeletonArgs{Lines: 3, Width: "100%"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(skelHTML), `ui-skeleton-group`) || strings.Count(string(skelHTML), `class="ui-skeleton"`) != 3 {
		t.Fatalf("skeleton unexpected output: %s", skelHTML)
	}
	badgeHTML, err := Capture(tpl, "badge", BadgeArgs{Text: "Live", Dot: true})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(badgeHTML), `ui-badge__dot`) {
		t.Fatalf("badge missing Dot: %s", badgeHTML)
	}
	cbHTML, err := Capture(tpl, "combobox", ComboboxArgs{ID: "cb", Name: "q", AutoSubmit: true})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cbHTML), `data-ui-combobox-autosubmit="true"`) {
		t.Fatalf("combobox missing AutoSubmit: %s", cbHTML)
	}
	pinHTML, err := Capture(tpl, "pin-bar", ChipGroupArgs{Leading: "Pinned:"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(pinHTML), `ui-chip-group__leading`) || !strings.Contains(string(pinHTML), `Pinned:`) {
		t.Fatalf("pin-bar missing Leading: %s", pinHTML)
	}
}
