package ui

import (
	"bytes"
	"html/template"
	"strings"
	"testing"
)

func TestTableSupportsHTMLCellsAttrsAndSubrows(t *testing.T) {
	doc := renderSharedForm(t, "table",
		"ID", "entity-ghost-table",
		"Class", "dense-table",
		"Caption", "Entities",
		"Columns", []map[string]any{{"Label": "Name"}, {"Label": "Actions"}},
		"Rows", []TableRow{
			{
				ID:    "row-1",
				Class: "is-flagged",
				Attrs: map[string]string{"data-row": "1"},
				Cells: []any{
					"Alpha",
					TableCell{Class: "actions", Body: template.HTML(`<button type="button">Inspect</button>`)},
				},
				Subrow: &TableSubrow{
					ID:     "sub-1",
					Class:  "detail-row",
					Hidden: true,
					Attrs:  map[string]string{"data-subrow": "1"},
					Body:   template.HTML(`<em>Extra info</em>`),
				},
			},
			{
				Cells: []any{
					map[string]any{"Body": `<script>alert(1)</script>`, "Colspan": 2},
				},
			},
		},
	)

	rows := formNodes(doc, "tr")
	if len(rows) != 4 {
		t.Fatalf("expected 4 <tr> (header + row1 + subrow + row2), got %d", len(rows))
	}
	requireFormAttr(t, rows[1], "id", "row-1")
	requireFormAttr(t, rows[1], "class", "is-flagged")
	requireFormAttr(t, rows[1], "data-row", "1")
	if len(formNodes(doc, "button")) != 1 {
		t.Fatalf("expected <button> inside trusted TableCell.Body")
	}

	requireFormAttr(t, rows[2], "id", "sub-1")
	requireFormAttr(t, rows[2], "hidden", "")
	requireFormAttr(t, rows[2], "data-subrow", "1")
	if len(formNodes(doc, "em")) != 1 {
		t.Fatalf("expected <em> inside TableSubrow.Body")
	}

	if len(formNodes(doc, "script")) != 0 {
		t.Fatalf("plain string Body in table cell must stay auto-escaped")
	}
	tds := formNodes(doc, "td")
	requireFormAttr(t, tds[len(tds)-1], "colspan", "2")
}

func TestDialogAndSearchPaletteSupportCloseLabel(t *testing.T) {
	dlg := renderSharedForm(t, "dialog", "ID", "d1", "Class", "custom-dlg", "CloseLabel", "닫기")
	dialogs := formNodes(dlg, "dialog")
	if len(dialogs) != 1 {
		t.Fatalf("expected 1 <dialog>")
	}
	requireFormAttr(t, dialogs[0], "class", "custom-dlg")
	btns := formNodes(dlg, "button")
	if len(btns) != 1 || btns[0].FirstChild == nil || btns[0].FirstChild.Data != "닫기" {
		t.Fatalf("expected localized close button label on dialog")
	}

	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}
	var paletteOut bytes.Buffer
	if err := RenderComponent(tpl, &paletteOut, Component{
		Chapter: "navigation",
		Name:    "SearchPalette",
		ID:      "sp1",
		Props:   map[string]any{"CloseLabel": "닫기"},
	}); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(paletteOut.String(), `class="ely-interaction__palette-close" data-interaction-close>닫기</button>`) {
		t.Fatalf("expected SearchPalette close button to use CloseLabel, got:\n%s", paletteOut.String())
	}
}

func TestDrawerAndToastStackRender(t *testing.T) {
	drawerDoc := renderSharedForm(t, "drawer",
		"ID", "alert-drawer",
		"Title", "Alerts",
		"Side", "right",
		"Open", true,
		"CloseLabel", "닫기",
		"Body", template.HTML(`<p>Alert list</p>`),
		"Footer", template.HTML(`<button type="button">Clear</button>`),
	)
	asides := formNodes(drawerDoc, "aside")
	if len(asides) != 1 {
		t.Fatalf("expected 1 drawer <aside>")
	}
	requireFormAttr(t, asides[0], "id", "alert-drawer")
	requireFormAttr(t, asides[0], "data-side", "right")
	if _, hasHidden := formAttr(asides[0], "hidden"); hasHidden {
		t.Fatalf("open drawer should not have hidden attribute")
	}

	stackDoc := renderSharedForm(t, "toast-stack",
		"ID", "alert-toast-stack",
		"Position", "top-right",
		"Items", []map[string]any{
			{"ID": "t1", "Title": "Saved", "Variant": "success", "Body": template.HTML(`<strong>OK</strong>`), "Duration": 4000, "CloseLabel": "닫기"},
		},
	)
	toasts := formNodes(stackDoc, "article")
	if len(toasts) != 1 {
		t.Fatalf("expected 1 toast <article>")
	}
	requireFormAttr(t, toasts[0], "data-tone", "success")
	requireFormAttr(t, toasts[0], "data-ui-toast-duration", "4000")
	if len(formNodes(stackDoc, "strong")) < 2 {
		t.Fatalf("expected toast title and trusted Body <strong>")
	}
}
