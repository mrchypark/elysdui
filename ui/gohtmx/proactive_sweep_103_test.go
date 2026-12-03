package ui

import (
	"bytes"
	"html/template"
	"strings"
	"testing"
)

func TestGlobalTitleHiddenDownloadAttrs(t *testing.T) {
	btnDoc := renderSharedForm(t, "button", "Label", "Tip", "Title", "Tooltip", "Hidden", true)
	btn := formNodes(btnDoc, "button")[0]
	requireFormAttr(t, btn, "title", "Tooltip")
	requireFormAttr(t, btn, "hidden", "")

	dlDoc := renderSharedForm(t, "button", "Label", "Export", "Href", "/export.csv", "Download", "export.csv", "Title", "Download CSV")
	a := formNodes(dlDoc, "a")[0]
	requireFormAttr(t, a, "download", "export.csv")
	requireFormAttr(t, a, "title", "Download CSV")

	for _, tc := range []struct {
		name string
		tag  string
	}{
		{"input", "input"},
		{"textarea", "textarea"},
		{"select", "select"},
		{"checkbox", "input"},
		{"switch", "input"},
	} {
		doc := renderSharedForm(t, tc.name, "ID", "g-"+tc.name, "Title", "Help", "Hidden", true)
		node := formNodes(doc, tc.tag)[0]
		requireFormAttr(t, node, "title", "Help")
		requireFormAttr(t, node, "hidden", "")
	}
}

func TestCompositeControlsAndDashboardI18nAndSlots(t *testing.T) {
	clr := renderSharedForm(t, "clearable-input", "ID", "ci1", "ClearLabel", "지우기", "ClearAriaLabel", "값 지우기")
	btn := formNodes(clr, "button")[0]
	requireFormAttr(t, btn, "aria-label", "값 지우기")
	if btn.FirstChild == nil || btn.FirstChild.Data != "지우기" {
		t.Fatalf("expected localized ClearLabel on clearable-input")
	}

	dz := renderSharedForm(t, "file-dropzone", "ID", "dz1", "DropZone", true, "BrowseLabel", "찾아보기", "DropSingleLabel", "파일 놓기")
	if dzBtn := formNodes(dz, "button")[0]; dzBtn.FirstChild == nil || dzBtn.FirstChild.Data != "찾아보기" {
		t.Fatalf("expected localized BrowseLabel on file-dropzone")
	}

	insp := renderSharedForm(t, "app-inspector", "ID", "insp1", "Title", "Inspector", "CloseLabel", "인스펙터 닫기")
	requireFormAttr(t, formNodes(insp, "button")[0], "aria-label", "인스펙터 닫기")

	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}
	var dashOut bytes.Buffer
	if err := RenderComponent(tpl, &dashOut, Component{
		Chapter: "dashboard",
		Name:    "Dashboard Grid",
		ID:      "ops-dash",
		Props: map[string]any{
			"Class":         "custom-grid",
			"RefreshAction": "refresh-ops",
			"RefreshLabel":  "새로고침",
			"Widgets": []map[string]any{
				{"Key": "w1", "Label": "CPU", "Body": template.HTML(`<div class="custom-widget">42%</div>`)},
			},
		},
	}); err != nil {
		t.Fatal(err)
	}
	s := dashOut.String()
	for _, want := range []string{`class="ely-data__dashboard custom-grid"`, `>새로고침</button>`, `<div class="custom-widget">42%</div>`} {
		if !strings.Contains(s, want) {
			t.Errorf("dashboard output missing %q\n%s", want, s)
		}
	}

	var alertOut bytes.Buffer
	if err := RenderComponent(tpl, &alertOut, Component{
		Chapter: "dashboard",
		Name:    "AlertList",
		ID:      "ops-alerts",
		Props: map[string]any{
			"AcknowledgeLabel": "확인",
			"FiringLabel":      "발생 중",
			"Items":            []map[string]any{{"Key": "a1", "Label": "High CPU", "Severity": "high"}},
		},
	}); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(alertOut.String(), `>발생 중</output>`) || !strings.Contains(alertOut.String(), `>확인</button>`) {
		t.Errorf("AlertList missing localized labels:\n%s", alertOut.String())
	}
}

func TestIssue102CardTagsRoleDraggableColumnsAndDisabledTabLinks(t *testing.T) {
	for _, tag := range []string{"aside", "li", "main", "dl"} {
		doc := renderSharedForm(t, "card", "Tag", tag, "Title", "T", "Attrs", map[string]string{"role": "region", "draggable": "true"})
		nodes := formNodes(doc, tag)
		if len(nodes) != 1 {
			t.Fatalf("expected 1 <%s> card, got %d", tag, len(nodes))
		}
		requireFormAttr(t, nodes[0], "role", "region")
		requireFormAttr(t, nodes[0], "draggable", "true")
	}

	tbl := renderSharedForm(t, "table",
		"Columns", []TableColumn{
			{Label: "Name", Class: "sr-only", Attrs: map[string]string{"data-col": "name"}},
			{Body: template.HTML(`<span>Actions</span>`)},
		},
		"Rows", []TableRow{{Cells: []any{"Row 1", "Edit"}}},
	)
	ths := formNodes(tbl, "th")
	if len(ths) != 2 {
		t.Fatalf("expected 2 <th>, got %d", len(ths))
	}
	requireFormAttr(t, ths[0], "class", "sr-only")
	requireFormAttr(t, ths[0], "data-col", "name")
	if len(formNodes(tbl, "span")) != 1 {
		t.Fatalf("expected <span> inside TableColumn.Body")
	}

	tabDoc := renderSharedForm(t, "tabs",
		"ID", "t-links",
		"Items", []map[string]any{
			{"Label": "Active", "Value": "a", "Href": "/a"},
			{"Label": "DisabledLink", "Value": "b", "Href": "/b", "Disabled": true},
			{"Label": "AriaDisabledLink", "Value": "c", "Href": "/c", "AriaDisabled": true},
		},
	)
	links := formNodes(tabDoc, "a")
	if len(links) != 3 {
		t.Fatalf("expected 3 <a> link tabs, got %d", len(links))
	}
	if _, hasHref := formAttr(links[1], "href"); hasHref {
		t.Fatalf("disabled link tab should omit href")
	}
	requireFormAttr(t, links[1], "aria-disabled", "true")
	requireFormAttr(t, links[2], "aria-disabled", "true")
	requireFormAttr(t, links[2], "tabindex", "0")
}
