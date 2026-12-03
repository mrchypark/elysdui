package ui

import (
	"bytes"
	"html/template"
	"io/fs"
	"regexp"
	"strings"
	"testing"
)

func TestIssue107PaginationStepperPopoverFieldAndVariants(t *testing.T) {
	tpl, err := NewTemplatesForLocale("ko")
	if err != nil {
		t.Fatal(err)
	}

	pgHTML, err := Capture(tpl, "pagination", PaginationArgs{
		ID:       "runs-pager",
		Summary:  "1-20 / 42",
		PrevHref: "/runs?page=1",
		NextHref: "/runs?page=3",
		Items: []PaginationItem{
			{Label: "1", Href: "/runs?page=1"},
			{Label: "2", Href: "/runs?page=2", Current: true},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-ui-component="pagination"`, `>이전</a>`, `>다음</a>`, `aria-current="page"`, `1-20 / 42`} {
		if !strings.Contains(string(pgHTML), want) {
			t.Errorf("pagination missing %q in:\n%s", want, pgHTML)
		}
	}

	pagerHTML, err := Capture(tpl, "pager", PaginationArgs{ID: "p2", PrevDisabled: true, NextHref: "/next"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(pagerHTML), `data-ui-component="pagination"`) {
		t.Errorf("pager alias did not render pagination")
	}

	stepHTML, err := Capture(tpl, "stepper", StepperArgs{
		ID:          "wf-steps",
		Orientation: "vertical",
		Steps: []StepItem{
			{Label: "Upload", Status: "completed"},
			{Label: "Verify", Status: "current", Description: "Running checks"},
			{Label: "Publish", Status: "pending"},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-orientation="vertical"`, `data-status="completed"`, `aria-current="step"`, `Running checks`} {
		if !strings.Contains(string(stepHTML), want) {
			t.Errorf("stepper missing %q in:\n%s", want, stepHTML)
		}
	}

	popHTML, err := Capture(tpl, "popover", PopoverArgs{
		ID:           "info-pop",
		TriggerLabel: "Details",
		Label:        "Details popover",
		Body:         template.HTML(`<p>Popover body</p>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`popovertarget="info-pop-panel"`, `id="info-pop-panel"`, `popover="auto"`, `<p>Popover body</p>`} {
		if !strings.Contains(string(popHTML), want) {
			t.Errorf("popover missing %q in:\n%s", want, popHTML)
		}
	}

	fieldHTML, err := Capture(tpl, "field", FieldArgs{
		ID:          "f-email",
		For:         "email",
		Label:       "Email",
		Required:    true,
		Description: "Work email",
		Error:       "Invalid email",
		Body:        template.HTML(`<input id="email" name="email" type="email">`),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`data-slot="field"`, `for="email"`, `<small>필수</small>`, `role="alert"`, `Invalid email`} {
		if !strings.Contains(string(fieldHTML), want) {
			t.Errorf("field missing %q in:\n%s", want, fieldHTML)
		}
	}

	// EmptyState TitleTag / HeadingLevel & Table Class on <table>
	emptyDoc := renderSharedForm(t, "empty-state", "Title", "No runs", "TitleTag", "h2")
	if len(formNodes(emptyDoc, "h2")) != 1 || len(formNodes(emptyDoc, "h3")) != 0 {
		t.Fatalf("empty-state TitleTag=h2 should render <h2> instead of <h3>")
	}
	emptyLvlDoc := renderSharedForm(t, "empty-state", "Title", "Top", "HeadingLevel", 2)
	if len(formNodes(emptyLvlDoc, "h2")) != 1 {
		t.Fatalf("empty-state HeadingLevel=2 should render <h2>")
	}

	tblDoc := renderSharedForm(t, "table", "Class", "custom-table", "WrapClass", "wrap-only")
	tbls := formNodes(tblDoc, "table")
	if cls, _ := formAttr(tbls[0], "class"); !strings.Contains(cls, "custom-table") {
		t.Errorf("table class %q missing custom-table", cls)
	}
	wraps := formNodes(tblDoc, "div")
	if cls, _ := formAttr(wraps[0], "class"); !strings.Contains(cls, "wrap-only") {
		t.Errorf("table wrap class %q missing wrap-only", cls)
	}

	// Badge semantic variants
	for _, variant := range []string{"success", "warning", "info"} {
		bDoc := renderSharedForm(t, "badge", "Text", variant, "Variant", variant)
		requireFormAttr(t, formNodes(bDoc, "span")[0], "data-variant", variant)
	}
}

func TestKoreanLabelsCoversTemplateTrKeysAndMapControls(t *testing.T) {
	ko := KoreanLabels()
	trRe := regexp.MustCompile(`tr\s+\.\s+"[^"]+"\s+"([^"]+)"`)
	files := []string{
		"templates/ely-map.html",
		"templates/ely-patterns.html",
		"templates/ely-controls.html",
		"templates/shadcn-field.html",
		"templates/ely-api-data.html",
	}
	for _, path := range files {
		raw, err := fs.ReadFile(Files, path)
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range trRe.FindAllStringSubmatch(string(raw), -1) {
			key := m[1]
			if ko[key] == "" {
				t.Errorf("%s uses tr key %q missing from KoreanLabels()", path, key)
			}
		}
	}

	tpl, err := NewTemplatesForLocale("ko")
	if err != nil {
		t.Fatal(err)
	}
	var mapOut bytes.Buffer
	if err := tpl.ExecuteTemplate(&mapOut, "map-view", map[string]any{"ID": "m1", "ShowReset": true, "ShowLocate": true}); err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`aria-label="지도 컨트롤"`, `aria-label="확대"`, `aria-label="축소"`} {
		if !strings.Contains(mapOut.String(), want) {
			t.Errorf("localized map-view missing %q", want)
		}
	}
}
