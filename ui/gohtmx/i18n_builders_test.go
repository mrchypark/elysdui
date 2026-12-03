package ui

import (
	"bytes"
	"html/template"
	"strings"
	"testing"
)

func TestNewTemplatesForLocaleAndPerCallLocale(t *testing.T) {
	koTpl, err := NewTemplatesForLocale("ko")
	if err != nil {
		t.Fatal(err)
	}

	dlg, err := Capture(koTpl, "dialog", DialogArgs{ID: "d-ko", Title: "확인"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(dlg), ">닫기</button>") {
		t.Errorf("expected Korean close button in NewTemplatesForLocale(\"ko\"), got:\n%s", dlg)
	}

	tbl, err := Capture(koTpl, "table", TableArgs{ID: "t-ko", Columns: []TableColumn{{Label: "이름"}}})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(tbl), ">데이터가 없습니다</td>") {
		t.Errorf("expected Korean empty label in table, got:\n%s", tbl)
	}

	dz, err := Capture(koTpl, "file-dropzone", map[string]any{"ID": "dz-ko", "DropZone": true})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(dz), ">찾아보기</button>") {
		t.Errorf("expected Korean browse button in file-dropzone, got:\n%s", dz)
	}

	// Default NewTemplates() still uses English unless Locale is passed per call.
	enTpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}
	dlgPerCall, err := Capture(enTpl, "dialog", DialogArgs{ID: "d-per", Locale: "ko-KR"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(dlgPerCall), ">닫기</button>") {
		t.Errorf("expected Korean close button with DialogArgs{Locale: \"ko-KR\"}, got:\n%s", dlgPerCall)
	}
}

func TestCaptureAndTypedBuilders(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	actionBtn, err := Capture(tpl, "button", ButtonArgs{
		Label:   "Save",
		Variant: "primary",
		Size:    "sm",
		Attrs:   map[string]string{"hx-post": "/save"},
	})
	if err != nil {
		t.Fatal(err)
	}

	cardHTML, err := Capture(tpl, "card", CardArgs{
		ID:    "summary-card",
		Tag:   "section",
		Class: "p-4",
		Title: "Summary",
		Body:  template.HTML("<div class=\"actions\">") + actionBtn + template.HTML("</div>"),
	})
	if err != nil {
		t.Fatal(err)
	}
	s := string(cardHTML)
	for _, want := range []string{`<section class="ui-card p-4" id="summary-card">`, `<h3>Summary</h3>`, `hx-post="/save"`, `>Save</button>`, `</div></section>`} {
		if !strings.Contains(s, want) {
			t.Errorf("composed card missing %q in:\n%s", want, s)
		}
	}

	var stackOut bytes.Buffer
	if err := tpl.ExecuteTemplate(&stackOut, "toast-stack", ToastStackArgs{
		ID:       "toasts",
		Position: "top-right",
		Items: []ToastArgs{
			{ID: "t1", Title: "Done", Variant: "success", Content: "Saved", Duration: 3000},
		},
	}); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(stackOut.String(), `data-position="top-right"`) || !strings.Contains(stackOut.String(), `data-tone="success"`) {
		t.Errorf("ToastStackArgs output unexpected:\n%s", stackOut.String())
	}

	var tabsOut bytes.Buffer
	if err := tpl.ExecuteTemplate(&tabsOut, "tabs", TabsArgs{
		ID:    "nav",
		Value: "runs",
		Items: []TabItem{
			{Label: "Overview", Value: "overview", Href: "/overview"},
			{Label: "Runs", Value: "runs", Href: "/runs"},
		},
	}); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(tabsOut.String(), `aria-current="page"`) {
		t.Errorf("TabsArgs link mode missing aria-current:\n%s", tabsOut.String())
	}
}
