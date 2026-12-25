package ui

import (
	"bytes"
	"html/template"
	"strings"
	"testing"
)

func TestPhase1CoreComponents(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// 1. alert-dialog (typed + CSRF HiddenFields + empty ID safety)
	alertDlg, err := Capture(tpl, "alert-dialog", AlertDialogArgs{
		ID:           "confirm-delete",
		Title:        "Delete API Key?",
		Description:  "Applications using this key will immediately fail.",
		ConfirmLabel: "Delete Key",
		FormAction:   "/keys/1/delete",
		HiddenFields: map[string]string{"csrf_token": "tok123"},
		Size:         "sm",
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`id="confirm-delete"`,
		`data-ui-component="alert-dialog"`,
		`role="alertdialog"`,
		`aria-modal="true"`,
		`closedby="closerequest"`,
		`aria-labelledby="confirm-delete-title"`,
		`aria-describedby="confirm-delete-desc"`,
		`action="/keys/1/delete"`,
		`name="csrf_token" value="tok123"`,
		`data-variant="destructive"`,
	} {
		if !strings.Contains(string(alertDlg), want) {
			t.Fatalf("alert-dialog missing %q:\n%s", want, alertDlg)
		}
	}
	noIDAlert, err := Capture(tpl, "alert-dialog", AlertDialogArgs{Title: "Sure?", Content: "Confirm action."})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(noIDAlert), `id="-title"`) || strings.Contains(string(noIDAlert), `id="-desc"`) {
		t.Fatalf("alert-dialog with empty ID must not emit -title/-desc IDs:\n%s", noIDAlert)
	}

	// 2. banner
	bannerHTML, err := Capture(tpl, "banner", BannerArgs{
		ID:          "maint-banner",
		Title:       "Scheduled maintenance",
		Tone:        "warning",
		Content:     "Window starts at 02:00 UTC.",
		Dismissible: true,
		Actions:     template.HTML(`<a href="/status" data-slot="button" data-variant="outline" data-size="sm">Status</a>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`class="ui-banner"`,
		`data-ui-component="banner"`,
		`data-tone="warning"`,
		`role="status"`,
		`data-ui-banner-close`,
		`class="ui-banner__actions"`,
	} {
		if !strings.Contains(string(bannerHTML), want) {
			t.Fatalf("banner missing %q:\n%s", want, bannerHTML)
		}
	}

	// 3. button-group
	btnGroupHTML, err := Capture(tpl, "button-group", ButtonGroupArgs{
		AriaLabel:   "View mode",
		Attached:    true,
		Orientation: "horizontal",
		Body:        template.HTML(`<button type="button" data-slot="button">List</button><button type="button" data-slot="button">Grid</button>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-button-group"`, `role="group"`, `aria-label="View mode"`, `data-attached="true"`} {
		if !strings.Contains(string(btnGroupHTML), want) {
			t.Fatalf("button-group missing %q:\n%s", want, btnGroupHTML)
		}
	}

	// 4. input-group
	inGroupHTML, err := Capture(tpl, "input-group", InputGroupArgs{
		Prefix: "https://",
		Suffix: ".example.com",
		Body:   template.HTML(`<input type="text" data-slot="input" name="subdomain">`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-input-group"`, `data-ui-component="input-group"`, `ui-input-group__addon--start`, `https://`, `.example.com`, `ui-input-group__control`} {
		if !strings.Contains(string(inGroupHTML), want) {
			t.Fatalf("input-group missing %q:\n%s", want, inGroupHTML)
		}
	}

	// 5. segmented-control
	segHTML, err := Capture(tpl, "segmented-control", SegmentedControlArgs{
		ID:        "period",
		Name:      "period",
		Value:     "7d",
		AriaLabel: "Time range",
		FullWidth: true,
		Options: []Option{
			{Value: "24h", Label: "24h"},
			{Value: "7d", Label: "7d"},
			{Value: "30d", Label: "30d"},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-ui-component="segmented-control"`, `data-variant="segmented"`, `data-full-width="true"`, `role="radiogroup"`, `value="7d" checked`} {
		if !strings.Contains(string(segHTML), want) {
			t.Fatalf("segmented-control missing %q:\n%s", want, segHTML)
		}
	}

	// 6. selectable-card & selectable-card-group (radio + checkbox Required + dict Badge + negative Columns)
	cardGroupHTML, err := Capture(tpl, "selectable-card-group", SelectableCardGroupArgs{
		Name:      "tier",
		Value:     "pro",
		Type:      "radio",
		Columns:   2,
		AriaLabel: "Choose plan",
		Options: []Option{
			{Value: "free", Label: "Free", Description: "Personal projects", Note: "$0"},
			{Value: "pro", Label: "Pro", Description: "Production teams", Note: "$20"},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-selectable-card-group"`, `data-columns="2"`, `class="ui-selectable-card"`, `value="pro" checked`, `$20`} {
		if !strings.Contains(string(cardGroupHTML), want) {
			t.Fatalf("selectable-card-group missing %q:\n%s", want, cardGroupHTML)
		}
	}
	cbGroupHTML, err := Capture(tpl, "selectable-card-group", map[string]any{
		"Name":     "scopes",
		"Type":     "checkbox",
		"Required": true,
		"Columns":  -2,
		"Options": []map[string]any{
			{"Value": "read", "Label": "Read", "Badge": "Safe"},
			{"Value": "write", "Label": "Write"},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cbGroupHTML), `data-ui-required`) || strings.Contains(string(cbGroupHTML), ` required`) {
		t.Fatalf("checkbox selectable-card-group should use data-ui-required instead of per-input required:\n%s", cbGroupHTML)
	}
	if !strings.Contains(string(cbGroupHTML), `Safe`) || strings.Contains(string(cbGroupHTML), `data-columns=`) {
		t.Fatalf("checkbox selectable-card-group should render Badge and ignore negative Columns:\n%s", cbGroupHTML)
	}

	// 7. spinner
	spinHTML, err := Capture(tpl, "spinner", SpinnerArgs{
		Size:   "sm",
		Label:  "Saving...",
		Inline: true,
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-spinner"`, `role="status"`, `data-size="sm"`, `data-inline="true"`, `Saving...`} {
		if !strings.Contains(string(spinHTML), want) {
			t.Fatalf("spinner missing %q:\n%s", want, spinHTML)
		}
	}

	// 8. avatar-group with Max overflow
	avatarGroupHTML, err := Capture(tpl, "avatar-group", AvatarGroupArgs{
		Size: "sm",
		Max:  2,
		Items: []AvatarArgs{
			{Text: "AL", Label: "Alice"},
			{Text: "BO", Label: "Bob"},
			{Text: "CH", Label: "Charlie"},
			{Text: "DA", Label: "Dana"},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-avatar-group"`, `data-size="sm"`, `AL`, `BO`, `ui-avatar-group__overflow`, `+2`} {
		if !strings.Contains(string(avatarGroupHTML), want) {
			t.Fatalf("avatar-group missing %q:\n%s", want, avatarGroupHTML)
		}
	}
	if strings.Contains(string(avatarGroupHTML), "Charlie") {
		t.Fatalf("avatar-group should cap rendered items at Max=2:\n%s", avatarGroupHTML)
	}
	// dict/JSON/negative edge cases for avatar-group
	for _, tc := range []map[string]any{
		{"Items": []AvatarArgs{{Text: "A"}}},
		{"Max": -1, "Items": []AvatarArgs{{Text: "A"}}},
		{"Max": float64(1), "Overflow": float64(2), "Items": []map[string]any{{"Text": "A"}, {"Text": "B"}}},
		{"Max": 2},
	} {
		if _, err := Capture(tpl, "avatar-group", tc); err != nil {
			t.Fatalf("avatar-group failed on map input %+v: %v", tc, err)
		}
	}

	// 9. status-dot
	dotHTML, err := Capture(tpl, "status-dot", StatusDotArgs{
		Status: "online",
		Label:  "Healthy",
		Pulse:  true,
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`class="ui-status-dot"`, `data-status="online"`, `data-pulse="true"`, `Healthy`} {
		if !strings.Contains(string(dotHTML), want) {
			t.Fatalf("status-dot missing %q:\n%s", want, dotHTML)
		}
	}

	// 10. drawer side="bottom"
	bottomDrawer, err := Capture(tpl, "drawer", DrawerArgs{
		ID:    "mobile-sheet",
		Title: "Runbook",
		Side:  "bottom",
		Open:  true,
		Body:  template.HTML(`<p>Steps</p>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(bottomDrawer), `data-side="bottom"`) {
		t.Fatalf("bottom drawer missing data-side=\"bottom\":\n%s", bottomDrawer)
	}
}

func TestPhase2IntrospectionAndPageRecipes(t *testing.T) {
	specs, err := TemplateSpecs()
	if err != nil {
		t.Fatal(err)
	}
	if len(specs) < 60 {
		t.Fatalf("expected at least 60 public template specs, got %d", len(specs))
	}

	for _, name := range []string{
		"alert-dialog", "banner", "button-group", "input-group",
		"segmented-control", "selectable-card", "selectable-card-group",
		"spinner", "avatar-group", "status-dot", "page-container", "table",
	} {
		spec, ok, err := LookupTemplateSpec(name)
		if err != nil {
			t.Fatal(err)
		}
		if !ok {
			t.Fatalf("LookupTemplateSpec(%q) not found", name)
		}
		if spec.BuilderType == "" || len(spec.Fields) == 0 {
			t.Fatalf("expected reflection-derived BuilderType and Fields for %q, got %+v", name, spec)
		}
	}

	// Every curated PageRecipe must parse and execute cleanly against ui.NewTemplates().
	recipes := PageRecipes()
	if len(recipes) < 8 {
		t.Fatalf("expected at least 8 page recipes, got %d", len(recipes))
	}
	for _, r := range recipes {
		tpl, err := NewTemplates()
		if err != nil {
			t.Fatal(err)
		}
		if _, err := tpl.Parse(r.Template); err != nil {
			t.Fatalf("recipe %q failed to parse: %v", r.Name, err)
		}
		defineName := listDefineNames(r.Template)[0]
		var buf bytes.Buffer
		if err := tpl.ExecuteTemplate(&buf, defineName, map[string]any{}); err != nil {
			t.Fatalf("recipe %q failed to execute with empty data: %v", r.Name, err)
		}
		if buf.Len() == 0 {
			t.Fatalf("recipe %q rendered empty HTML", r.Name)
		}
	}
}

func TestPhase3ContrastAndSwizzleExtraction(t *testing.T) {
	// 1. ContrastRatio math
	if r, ok := ContrastRatio("#000000", "#ffffff"); !ok || r != 21.0 {
		t.Fatalf("expected 21:1 for black on white, got %.2f (ok=%v)", r, ok)
	}
	if r, ok := ContrastRatio("#767676", "#fff"); !ok || r < 4.5 {
		t.Fatalf("expected >=4.5 for #767676 on #fff, got %.2f (ok=%v)", r, ok)
	}
	if r, ok := ContrastRatio("rgb(24, 22, 19)", "rgb(252, 250, 247)"); !ok || r < 15.0 {
		t.Fatalf("expected high contrast for rgb(), got %.2f (ok=%v)", r, ok)
	}
	if _, ok := ContrastRatio("var(--color-ink)", "#ffffff"); ok {
		t.Fatalf("var(...) should not be treated as concrete color")
	}
	for _, badColor := range []string{"rgb(NaN, 0, 0)", "rgba(0, 0, 0, NaN)", "rgb(255 / 0 / 0)", "rgb(255, 0, 0 / 0.5)", "rgb(Infinity, 0, 0)"} {
		if _, ok := ContrastRatio(badColor, "#ffffff"); ok {
			t.Fatalf("malformed/NaN color %q must not parse", badColor)
		}
	}
	// ParseBrandPaletteJSON supports ElyTheme kebab-case exports and rejects empty/unknown JSON
	elyThemeJSON := `{"id":"custom","name":"Custom","light":{"color-paper":"#fcfaf7","surface":"#ffffff","color-ink":"#181613","color-muted":"#605d5a","border":"#82807d"},"dark":{"color-paper":"#252525","surface":"#2c2c2c","color-ink":"#f3f1f0"}}`
	parsed, err := ParseBrandPaletteJSON([]byte(elyThemeJSON))
	if err != nil {
		t.Fatalf("ParseBrandPaletteJSON failed on ElyTheme JSON: %v", err)
	}
	if checked, issues := ValidateBrandPaletteReport(parsed); checked == 0 || len(issues) > 0 {
		t.Fatalf("expected valid ElyTheme JSON to evaluate pairs with 0 issues, got checked=%d issues=%+v", checked, issues)
	}
	if _, err := ParseBrandPaletteJSON([]byte(`{}`)); err == nil {
		t.Fatalf("empty palette JSON should error")
	}
	if _, err := ParseBrandPaletteJSON([]byte(`{"light":{"unknown-key":"#fff"}}`)); err == nil {
		t.Fatalf("unknown token key should error")
	}
	// Border fallback to low-contrast Line is caught
	lineFallback := BrandPalette{Light: ThemeTokens{Surface: "#ffffff", Line: "#eeeeee"}}
	if issues := ValidateBrandPalette(lineFallback); len(issues) == 0 {
		t.Fatalf("expected Border(fallback:Line) low contrast issue")
	}

	// Scanner edge cases: no-space if(, rune escape '\'', backtick define
	if block, ok := extractDefineBlock("{{define `demo`}}{{if(eq .A '\\'')}}ok{{end}}{{end}}", "demo"); !ok || !strings.HasSuffix(block, "{{end}}{{end}}") {
		t.Fatalf("extractDefineBlock failed on edge case syntax: ok=%v block=%q", ok, block)
	}

	// 2. Built-in presets pass WCAG contrast validation
	for _, presetName := range []string{"ely", "green"} {
		p, ok := BrandPreset(presetName)
		if !ok {
			t.Fatalf("preset %q missing", presetName)
		}
		if issues := ValidateBrandPalette(p); len(issues) > 0 {
			t.Fatalf("built-in preset %q has WCAG contrast issues: %+v", presetName, issues)
		}
	}

	// 3. Low-contrast custom palette reports exact failures
	bad := BrandPalette{
		Name: "low-contrast",
		Light: ThemeTokens{
			Paper:       "#ffffff",
			Surface:     "#ffffff",
			Ink:         "#cccccc",
			NavActiveBg: "#e0e0e0",
			NavActiveFg: "#f5f5f5",
			Border:      "#eeeeee",
		},
	}
	issues := ValidateBrandPalette(bad)
	if len(issues) < 3 {
		t.Fatalf("expected at least 3 contrast issues for low-contrast palette, got %d: %+v", len(issues), issues)
	}

	// 4. Swizzle extraction parses cleanly for EVERY public template in TemplateSpecs
	specs, err := TemplateSpecs()
	if err != nil {
		t.Fatal(err)
	}
	for _, s := range specs {
		src, file, err := ExtractTemplateSource(s.Name)
		if err != nil {
			t.Fatalf("ExtractTemplateSource(%q) failed: %v", s.Name, err)
		}
		if file != s.File {
			t.Fatalf("ExtractTemplateSource(%q) file = %q, want %q", s.Name, file, s.File)
		}
		if _, err := template.New("").Funcs(Funcs()).Parse(src); err != nil {
			t.Fatalf("extracted source for %q failed to parse:\n%s\nerr: %v", s.Name, src, err)
		}
	}
	if _, _, err := ExtractTemplateSource("../secret"); err == nil {
		t.Fatalf("expected path traversal rejection")
	}
}
