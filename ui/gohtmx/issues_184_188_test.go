package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestIssue188BrandPaletteAndThemeTokens(t *testing.T) {
	// 1. Omitted optional fields remain 100% backward-compatible.
	base := BrandElyPalette()
	baseCSS := string(BrandThemeCSS(base))
	for _, absent := range []string{"--font-sans:", "--font-mono:", "--radius-sm:", "--radius-md:", "--radius-lg:", "--nav-active-bg:", "--nav-active-fg:", "--nav-active-weight:"} {
		if strings.Contains(baseCSS, absent) {
			t.Fatalf("omitted optional token %q should not be emitted: %s", absent, baseCSS)
		}
	}

	// 2. Shared typography/radius and mode-specific nav-active tokens emit cleanly.
	custom := BrandPalette{
		Name:     "operable",
		FontSans: "'Pretendard', system-ui, sans-serif",
		FontMono: "'JetBrains Mono', monospace",
		RadiusSm: "4px",
		RadiusMd: "6px",
		RadiusLg: "10px",
		Light: ThemeTokens{
			Paper:           "#f7faf8",
			NavActiveBg:     "#15803d",
			NavActiveFg:     "#ffffff",
			NavActiveWeight: "700",
		},
		Dark: ThemeTokens{
			Paper:           "#0d1410",
			NavActiveBg:     "#22c55e",
			NavActiveFg:     "#07170d",
			NavActiveWeight: "600",
		},
	}
	css := string(BrandThemeCSS(custom))
	for _, want := range []string{
		"--font-sans:'Pretendard', system-ui, sans-serif;",
		"--font-mono:'JetBrains Mono', monospace;",
		"--radius-sm:4px;",
		"--radius-md:6px;",
		"--radius-lg:10px;",
		"--nav-active-bg:#15803d;",
		"--nav-active-fg:#ffffff;",
		"--nav-active-weight:700;",
		":root[data-theme='dark']{--color-paper:#0d1410;--nav-active-bg:#22c55e;--nav-active-fg:#07170d;--nav-active-weight:600;",
		"@media (prefers-color-scheme:dark){:root:not([data-theme='light']){--color-paper:#0d1410;--nav-active-bg:#22c55e;--nav-active-fg:#07170d;--nav-active-weight:600;",
	} {
		if !strings.Contains(css, want) {
			t.Fatalf("BrandThemeCSS missing %q in:\n%s", want, css)
		}
	}

	// 3. CSS injection payloads are sanitized/dropped, including aliases (Paper/Ink/Line/Border),
	// NUL bytes, image-set/image/cross-fade, and unbalanced quotes/parens.
	hostile := BrandPalette{
		Name:     "bad",
		FontSans: "Inter; } body { display: none",
		FontMono: "url(https://evil.test/x.woff2)",
		RadiusSm: "4px /* comment */",
		RadiusMd: "@import 'evil.css'",
		RadiusLg: "expression(alert(1))",
		Light: ThemeTokens{
			Paper:           "image-set(url(a.png) 1x)",
			Ink:             "rgb(0, 0, 0",
			Line:            "'unclosed",
			Border:          "cross-fade(a, b)",
			Surface:         "image(a.png)",
			Sidebar:         "#fff\x00red",
			NavActiveBg:     "red</style><script>alert(1)</script>",
			NavActiveFg:     "white\ncolor:black",
			NavActiveWeight: "700;background:red",
		},
	}
	sanitized := string(BrandThemeCSS(hostile))
	if sanitized != "" {
		t.Fatalf("expected all hostile tokens and aliases to be dropped, got: %s", sanitized)
	}
}

func TestIssues184To186LayoutAndTablePatterns(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// #184: page-container & page-header
	pageHTML, err := Capture(tpl, "page-container", PageContainerArgs{
		ID:    "settings-page",
		Width: "narrow",
		Body:  template.HTML("<p>Body</p>"),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`id="settings-page"`, `class="ui-page"`, `data-width="narrow"`, `<p>Body</p>`} {
		if !strings.Contains(string(pageHTML), want) {
			t.Fatalf("page-container missing %q: %s", want, pageHTML)
		}
	}

	headerHTML, err := Capture(tpl, "page-header", PageHeaderArgs{
		Title:   "Settings <admin>",
		Badge:   template.HTML(`<span data-slot="badge">Beta</span>`),
		Meta:    template.HTML(`<span>Updated today</span>`),
		Actions: template.HTML(`<button type="button" data-slot="button">Save</button>`),
		Tabs:    template.HTML(`<nav>Tabs</nav>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`class="ui-page-header"`,
		`<h1 class="ui-page-header__title">Settings &lt;admin&gt;</h1>`,
		`class="ui-page-header__badge"`,
		`class="ui-page-header__meta"`,
		`class="ui-page-header__actions"`,
		`class="ui-page-header__tabs"`,
	} {
		if !strings.Contains(string(headerHTML), want) {
			t.Fatalf("page-header missing %q: %s", want, headerHTML)
		}
	}

	// #185: filter-bar & form-grid
	filterFormHTML, err := Capture(tpl, "filter-bar", FilterBarArgs{
		ID:        "audit-filters",
		Action:    "/audit",
		AriaLabel: "Filter audit logs",
		Body:      template.HTML(`<input type="search" name="q">`),
		Actions:   template.HTML(`<button type="submit">Apply</button>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`<form `, `class="ui-filter-bar"`, `role="search"`, `aria-label="Filter audit logs"`, `action="/audit"`, `method="get"`} {
		if !strings.Contains(string(filterFormHTML), want) {
			t.Fatalf("filter-bar form missing %q: %s", want, filterFormHTML)
		}
	}

	formGridHTML, err := Capture(tpl, "form-grid", FormGridArgs{
		Columns: 2,
		Layout:  "inline-label",
		Body:    template.HTML(`<div class="ui-form-field"><label>Name</label><input type="text"></div>`),
		Actions: template.HTML(`<button type="submit">Save</button>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-form-grid"`, `data-columns="2"`, `data-layout="inline-label"`, `class="ui-form-grid__actions"`} {
		if !strings.Contains(string(formGridHTML), want) {
			t.Fatalf("form-grid missing %q: %s", want, formGridHTML)
		}
	}

	// #186: table ghost-diff proposal states and highlight mode
	tableHTML, err := Capture(tpl, "table", TableArgs{
		ID:             "proposals-tbl",
		GhostHighlight: true,
		Columns:        []TableColumn{{Label: "Field"}, {Label: "Value"}},
		Rows: []TableRow{
			{
				ID: "row-1",
				Cells: []any{
					TableCell{Text: "Status", GhostState: "update"},
					map[string]any{"Text": "Owner", "GhostState": "fill"},
				},
				Subrow: &TableSubrow{Content: "Proposed by agent"},
			},
			{
				ID:       "row-2",
				GhostRow: "insert",
				Cells:    []any{"New Row", "Added"},
			},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`data-ghost-highlight="true"`,
		`data-ghost-state="update"`,
		`data-ghost-state="fill"`,
		`data-ghost-row="insert"`,
		`class="ui-table-subrow"`,
	} {
		if !strings.Contains(string(tableHTML), want) {
			t.Fatalf("table ghost-diff missing %q: %s", want, tableHTML)
		}
	}

	// Edge cases: map/dict calls, empty page-header title, div filter-bar, string "2" columns, and DataTableRow in table.
	emptyHeaderHTML, err := Capture(tpl, "page-header", map[string]any{
		"Actions": template.HTML(`<button type="button">New</button>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(emptyHeaderHTML), "<h1") {
		t.Fatalf("empty page-header title should not emit empty <h1>: %s", emptyHeaderHTML)
	}

	divFilterHTML, err := Capture(tpl, "filter-bar", map[string]any{
		"Body": template.HTML(`<input type="search">`),
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(divFilterHTML), `<div class="ui-filter-bar" role="search">`) {
		t.Fatalf("filter-bar without Action/Method should render <div>: %s", divFilterHTML)
	}

	strColsGridHTML, err := Capture(tpl, "form-grid", map[string]any{
		"Columns": "2",
		"Body":    template.HTML(`<div class="ui-field"><label>X</label><input></div>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(strColsGridHTML), `data-columns="2"`) {
		t.Fatalf("form-grid with string Columns \"2\" should set data-columns=\"2\": %s", strColsGridHTML)
	}

	compatTableHTML, err := Capture(tpl, "table", map[string]any{
		"Columns": []TableColumn{{Label: "Name"}},
		"Rows":    []DataTableRow{{ID: "dt-1", Cells: []any{"Alpha"}}},
	})
	if err != nil {
		t.Fatalf("table should accept DataTableRow without failing on missing GhostRow: %v", err)
	}
	if !strings.Contains(string(compatTableHTML), `id="dt-1"`) {
		t.Fatalf("compat table missing row id: %s", compatTableHTML)
	}
}
