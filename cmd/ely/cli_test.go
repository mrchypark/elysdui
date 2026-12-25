package main

import (
	"bytes"
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestCLISearchAndComponent(t *testing.T) {
	// 1. ely search banner --json
	var out, errBuf bytes.Buffer
	code := runSearch([]string{"banner", "--json"}, &out, &errBuf)
	if code != 0 {
		t.Fatalf("runSearch failed (%d): %s", code, errBuf.String())
	}
	var searchEnv struct {
		APIVersion int    `json:"apiVersion"`
		Type       string `json:"type"`
		Data       struct {
			Query   string `json:"query"`
			Results []struct {
				Name   string `json:"name"`
				Domain string `json:"domain"`
			} `json:"results"`
		} `json:"data"`
	}
	if err := json.Unmarshal(out.Bytes(), &searchEnv); err != nil {
		t.Fatalf("invalid search JSON: %v\n%s", err, out.String())
	}
	if searchEnv.APIVersion != 1 || searchEnv.Type != "search.results" || len(searchEnv.Data.Results) == 0 || searchEnv.Data.Results[0].Name != "banner" {
		t.Fatalf("unexpected search response: %+v", searchEnv)
	}

	// 2. ely component table --detail full --json (flags after positional arg!)
	out.Reset()
	errBuf.Reset()
	code = runComponent([]string{"table", "--detail", "full", "--json"}, &out, &errBuf)
	if code != 0 {
		t.Fatalf("runComponent table failed (%d): %s", code, errBuf.String())
	}
	var compEnv struct {
		Type string `json:"type"`
		Data struct {
			Name        string `json:"name"`
			BuilderType string `json:"builderType"`
			Source      string `json:"source"`
			Fields      []any  `json:"fields"`
		} `json:"data"`
	}
	if err := json.Unmarshal(out.Bytes(), &compEnv); err != nil {
		t.Fatalf("invalid component JSON: %v", err)
	}
	if compEnv.Data.Name != "table" || compEnv.Data.BuilderType != "ui.TableArgs" || len(compEnv.Data.Fields) == 0 || !strings.Contains(compEnv.Data.Source, `{{define "table"}}`) {
		t.Fatalf("unexpected component detail: %+v", compEnv.Data)
	}

	// 3. Unknown component returns stable error code + fuzzy suggestion
	out.Reset()
	errBuf.Reset()
	code = runComponent([]string{"bannr", "--json"}, &out, &errBuf)
	if code != 1 {
		t.Fatalf("expected exit 1 for unknown component, got %d", code)
	}
	var errEnv cliErrorEnvelope
	if err := json.Unmarshal(out.Bytes(), &errEnv); err != nil {
		t.Fatalf("invalid error JSON: %v\n%s", err, out.String())
	}
	if errEnv.Code != "ERR_UNKNOWN_COMPONENT" || len(errEnv.Suggestions) == 0 || errEnv.Suggestions[0].Name != "banner" {
		t.Fatalf("unexpected error envelope: %+v", errEnv)
	}

	// 4. Multi-word query, "--" terminator, empty results as [] (not null), and --json flag parse error
	out.Reset()
	errBuf.Reset()
	if code := runSearch([]string{"alert dialog", "--json"}, &out, &errBuf); code != 0 || !strings.Contains(out.String(), `"alert-dialog"`) {
		t.Fatalf("multi-word search failed (%d): %s", code, out.String())
	}
	out.Reset()
	if code := runSearch([]string{"--json", "--", "-nonexistent-xyz"}, &out, &errBuf); code != 0 || !strings.Contains(out.String(), `"results": []`) {
		t.Fatalf("search with -- terminator failed (%d): %s %s", code, out.String(), errBuf.String())
	}
	out.Reset()
	if code := runComponent([]string{"--bogus-flag", "--json"}, &out, &errBuf); code != 2 || !strings.Contains(out.String(), `"ERR_INVALID_OPTION"`) {
		t.Fatalf("expected JSON error envelope on bad flag, got code=%d out=%s", code, out.String())
	}
}

func TestCLITemplateAndSwizzle(t *testing.T) {
	tmp := t.TempDir()

	// 1. template list --json
	var out, errBuf bytes.Buffer
	if code := runTemplate([]string{"list", "--json"}, &out, &errBuf); code != 0 {
		t.Fatalf("template list failed: %s", errBuf.String())
	}
	if !strings.Contains(out.String(), `"table-filter"`) || !strings.Contains(out.String(), `"incident-console"`) {
		t.Fatalf("template list missing expected recipes: %s", out.String())
	}

	// 2. template scaffold + overwrite refusal + -force
	dest := filepath.Join(tmp, "pages", "items.html")
	out.Reset()
	if code := runTemplate([]string{"scaffold", "table-filter", "-out", dest, "--json"}, &out, &errBuf); code != 0 {
		t.Fatalf("template scaffold failed: %s %s", out.String(), errBuf.String())
	}
	raw, err := os.ReadFile(dest)
	if err != nil || !strings.Contains(string(raw), `{{define "page-table-filter"}}`) {
		t.Fatalf("scaffolded file invalid: err=%v content=%s", err, raw)
	}
	out.Reset()
	if code := runTemplate([]string{"scaffold", "table-filter", "-out", dest, "--json"}, &out, &errBuf); code != 1 {
		t.Fatalf("expected scaffold without -force to refuse overwrite")
	}

	// 3. swizzle single template
	swizzleDir := filepath.Join(tmp, "overrides")
	out.Reset()
	errBuf.Reset()
	if code := runSwizzle([]string{"page-header", "-dir", swizzleDir, "--json"}, &out, &errBuf); code != 0 {
		t.Fatalf("swizzle failed: %s %s", out.String(), errBuf.String())
	}
	swizzled, err := os.ReadFile(filepath.Join(swizzleDir, "page-header.html"))
	if err != nil || !strings.Contains(string(swizzled), `{{define "page-header"}}`) {
		t.Fatalf("swizzled file invalid: err=%v content=%s", err, swizzled)
	}
	// Swizzle refuses overwrite without -force, succeeds with -force
	out.Reset()
	if code := runSwizzle([]string{"page-header", "-dir", swizzleDir, "--json"}, &out, &errBuf); code != 1 {
		t.Fatalf("expected swizzle overwrite refusal")
	}
	out.Reset()
	if code := runSwizzle([]string{"page-header", "-dir", swizzleDir, "-force", "--json"}, &out, &errBuf); code != 0 {
		t.Fatalf("expected swizzle -force to succeed: %s", out.String())
	}
	// Alias swizzle reports aliasOf target
	out.Reset()
	if code := runSwizzle([]string{"pager", "-dir", swizzleDir, "--json"}, &out, &errBuf); code != 0 || !strings.Contains(out.String(), `"aliasOf": "pagination"`) {
		t.Fatalf("expected alias swizzle to report aliasOf=pagination: %s", out.String())
	}
}

func TestCLIDoctorAndThemeCheck(t *testing.T) {
	// 1. Clean project passes doctor (uses ui-component-assets, hyphenated ui-button-group must NOT false-positive)
	cleanDir := t.TempDir()
	cleanHTML := `<!doctype html><html><head>{{template "ui-component-assets" .}}</head><body><div class="ui-button-group"><button data-slot="button">OK</button></div>{{template "drawer" .}}</body></html>`
	if err := os.WriteFile(filepath.Join(cleanDir, "layout.html"), []byte(cleanHTML), 0644); err != nil {
		t.Fatal(err)
	}
	var out, errBuf bytes.Buffer
	if code := runDoctor([]string{cleanDir, "-preset", "ely", "-strict", "--json"}, &out, &errBuf); code != 0 {
		t.Fatalf("clean project should pass strict doctor: %s", out.String())
	}

	// 2. Broken project catches unsafe hx-on/hx-trigger filter, multi-line legacy .button clash, missing communication wrapper, missing core assets, and bad theme contrast
	badDir := t.TempDir()
	badHTML := "<div class=\"ely-messenger-shell\">\n<button\n  class=\"button secondary\"\n  data-slot=\"button\"\n  hx-trigger=\"click[alert(1)]\">Boom</button>\n</div>"
	if err := os.WriteFile(filepath.Join(badDir, "bad.html"), []byte(badHTML), 0644); err != nil {
		t.Fatal(err)
	}
	badTheme := filepath.Join(badDir, "theme.json")
	if err := os.WriteFile(badTheme, []byte(`{"name":"bad","light":{"color-paper":"#ffffff","color-ink":"#dddddd"}}`), 0644); err != nil {
		t.Fatal(err)
	}
	emptyTheme := filepath.Join(badDir, "empty.json")
	if err := os.WriteFile(emptyTheme, []byte(`{"name":"empty"}`), 0644); err != nil {
		t.Fatal(err)
	}

	out.Reset()
	errBuf.Reset()
	if code := runDoctor([]string{badDir, "-theme-file", badTheme, "--json"}, &out, &errBuf); code != 1 {
		t.Fatalf("expected doctor exit 1 on broken project, got %d:\n%s", code, out.String())
	}
	report := out.String()
	for _, want := range []string{"DOCTOR_UNSAFE_HTMX_ATTR", "DOCTOR_LEGACY_BUTTON_CLASS", "DOCTOR_MISSING_FAMILY_WRAPPER", "DOCTOR_THEME_CONTRAST"} {
		if !strings.Contains(report, want) {
			t.Fatalf("doctor report missing %q:\n%s", want, report)
		}
	}

	// 3. ely theme check -preset green passes; bad JSON and 0-pair JSON fail
	out.Reset()
	if code := runTheme([]string{"check", "-preset", "green", "--json"}, &out, &errBuf); code != 0 {
		t.Fatalf("theme check green failed: %s", out.String())
	}
	out.Reset()
	if code := runTheme([]string{"check", "-file", badTheme, "--json"}, &out, &errBuf); code != 1 {
		t.Fatalf("expected theme check to fail on low-contrast ElyTheme JSON: %s", out.String())
	}
	out.Reset()
	if code := runTheme([]string{"check", "-file", emptyTheme, "--json"}, &out, &errBuf); code != 1 || !strings.Contains(out.String(), `"ERR_EMPTY_PALETTE"`) {
		t.Fatalf("expected theme check to fail with ERR_EMPTY_PALETTE on 0-pair JSON: %s", out.String())
	}
}
