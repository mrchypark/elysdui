package ui

import (
	"bytes"
	"strings"
	"testing"
)

func TestBrandThemeAliasesAndOSDarkMode(t *testing.T) {
	css := string(BrandThemeCSS(BrandGreenPalette()))
	for _, want := range []string{
		"--border:#6b7d73;",
		"--line:var(--color-line);",
		"--ink:var(--color-ink);",
		"--paper:var(--color-paper);",
		"@media (prefers-color-scheme:dark){:root:not([data-theme='light']){",
	} {
		if !strings.Contains(css, want) {
			t.Errorf("BrandThemeCSS missing %q:\n%s", want, css)
		}
	}
	fallbackCSS := string(BrandThemeCSS(BrandPalette{Light: ThemeTokens{Line: "#767676"}}))
	if !strings.Contains(fallbackCSS, "--border:var(--color-line);") {
		t.Errorf("BrandThemeCSS missing --border fallback when Border omitted:\n%s", fallbackCSS)
	}
}

func TestRemainingCompositeAndPatternBuilders(t *testing.T) {
	tpl, err := NewTemplatesForLocale("ko")
	if err != nil {
		t.Fatal(err)
	}

	cases := []struct {
		name string
		args any
		want string
	}{
		{"clearable-input", ClearableInputArgs{ID: "ci", Name: "q", Label: "Search"}, `data-ui-component="clearable-input"`},
		{"password-input", PasswordInputArgs{ID: "pw", Name: "pw", Label: "Password"}, `type="password"`},
		{"pin-input", PinInputArgs{ID: "pin", Name: "pin", Items: []any{1, 2, 3, 4}}, `data-ui-component="pin-input"`},
		{"tag-input", TagInputArgs{ID: "ti", Name: "tags", Value: "a,b"}, `data-ui-component="tag-input"`},
		{"key-value-input", KeyValueInputArgs{ID: "kv", Name: "env", Items: []KeyValueItem{{Key: "K", Value: "V"}}}, `>추가</button>`},
		{"file-dropzone", FileDropzoneArgs{ID: "fdz", Name: "file", DropZone: true}, `>찾아보기</button>`},
		{"date-picker", DatePickerArgs{ID: "dp", Name: "date", Value: "2026-12-03"}, `type="date"`},
		{"color-picker", ColorPickerArgs{ID: "cp", Name: "color", Value: "#15803d"}, `type="color"`},
		{"hotkey-input", HotkeyInputArgs{ID: "hk", Name: "key", Glyph: true}, `⌘`},
		{"signature-pad", SignaturePadArgs{ID: "sp", Name: "sig"}, `>0획</output>`},
		{"combobox", ComboboxArgs{ID: "cb", Name: "model", Options: []Option{{Value: "a", Label: "Alpha"}}}, `role="combobox"`},
		{"multi-select", MultiSelectArgs{ID: "ms", Name: "roles", Options: []Option{{Value: "r1", Label: "R1", Selected: true}}}, `data-ui-component="multi-select"`},
		{"selectable-list", SelectableListArgs{ID: "sl", Name: "list", Size: 4, Options: []Option{{Value: "1", Label: "One"}}}, `size="4"`},
		{"data-table", DataTableArgs{ID: "dt", Compact: true, Columns: []TableColumn{{Label: "Name"}}, Rows: []DataTableRow{{Cells: []any{"Alice"}}}}, `ely-data__compact-table`},
		{"chart", ChartArgs{Label: "Latency", Type: "bar", Points: []ChartPoint{{X: 10, Y: 20, Width: 12, Height: 80, Label: "p95"}}}, `<rect`},
		{"calendar", CalendarArgs{ID: "cal", Name: "day", Value: "2026-12-03"}, `data-ui-component="calendar"`},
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

	var palOut bytes.Buffer
	comp := NewSearchPaletteComponent(SearchPaletteArgs{
		ID:          "omni-typed",
		HideTrigger: true,
		Placeholder: "Search...",
		Items:       []SearchPaletteItem{{Group: "Views", Label: "Runs", Value: "runs", Href: "/runs"}},
	})
	if err := RenderComponent(tpl, &palOut, comp); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(palOut.String(), `ely-interaction__palette-trigger`) || !strings.Contains(palOut.String(), `href="/runs"`) {
		t.Errorf("NewSearchPaletteComponent output unexpected:\n%s", palOut.String())
	}
}
