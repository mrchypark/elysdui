package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestTabsLinkModeAndPanelAttrs(t *testing.T) {
	linkDoc := renderSharedForm(t, "tabs",
		"ID", "nav-tabs",
		"Class", "rail-tabs",
		"Value", "runs",
		"Items", []map[string]any{
			{"Label": "Overview", "Value": "overview", "Href": "/overview"},
			{"Label": "Runs", "Value": "runs", "Href": "/runs", "Attrs": map[string]string{"hx-get": "/runs", "hx-target": "#main"}},
		},
	)
	links := formNodes(linkDoc, "a")
	if len(links) != 2 {
		t.Fatalf("expected 2 <a> link tabs, got %d", len(links))
	}
	requireFormAttr(t, links[1], "href", "/runs")
	requireFormAttr(t, links[1], "aria-current", "page")
	requireFormAttr(t, links[1], "hx-get", "/runs")

	panelDoc := renderSharedForm(t, "tabs",
		"ID", "live-tabs",
		"Value", "logs",
		"Items", []map[string]any{
			{"Label": "Logs", "Value": "logs", "PanelClass": "live-pane", "PanelAttrs": map[string]string{"hx-get": "/logs", "hx-trigger": "every 2s"}, "Content": "Streaming"},
		},
	)
	sections := formNodes(panelDoc, "section")
	if len(sections) != 1 {
		t.Fatalf("expected 1 tabpanel <section>, got %d", len(sections))
	}
	requireFormAttr(t, sections[0], "class", "live-pane")
	requireFormAttr(t, sections[0], "hx-get", "/logs")
	requireFormAttr(t, sections[0], "hx-trigger", "every 2s")
}

func TestCardEmptyStateTimelineCodeBlock(t *testing.T) {
	cardDoc := renderSharedForm(t, "card", "ID", "c1", "Href", "/items/1", "Class", "clickable", "Title", "Item 1", "Attrs", map[string]string{"hx-boost": "true"})
	cards := formNodes(cardDoc, "a")
	if len(cards) != 1 {
		t.Fatalf("expected <a> card when Href is set")
	}
	requireFormAttr(t, cards[0], "href", "/items/1")
	requireFormAttr(t, cards[0], "hx-boost", "true")

	hdrDoc := renderSharedForm(t, "card", "Tag", "header", "Title", "Top")
	if len(formNodes(hdrDoc, "header")) != 1 {
		t.Fatalf("expected <header> card when Tag=header")
	}

	emptyDoc := renderSharedForm(t, "empty-state", "Class", "compact-empty", "Title", "Nothing", "Attrs", map[string]string{"data-empty": "1"})
	if len(formNodes(emptyDoc, "p")) != 0 {
		t.Fatalf("empty-state should omit <p> when Description is empty")
	}
	requireFormAttr(t, formNodes(emptyDoc, "section")[0], "data-empty", "1")

	tlDoc := renderSharedForm(t, "timeline",
		"ID", "ledger",
		"Items", []map[string]any{
			{"ID": "n1", "Class": "ledger-node", "Attrs": map[string]string{"data-node": "1"}, "Time": "12:00", "Label": "Step", "Body": template.HTML(`<div class="node-card">Detail</div>`)},
		},
	)
	lis := formNodes(tlDoc, "li")
	if len(lis) != 1 {
		t.Fatalf("expected 1 timeline <li>")
	}
	requireFormAttr(t, lis[0], "id", "n1")
	requireFormAttr(t, lis[0], "class", "ledger-node")
	requireFormAttr(t, lis[0], "data-node", "1")
	if len(formNodes(tlDoc, "p")) != 0 {
		t.Fatalf("timeline item without Content should omit <p>")
	}
	if len(formNodes(tlDoc, "div")) != 1 {
		t.Fatalf("timeline item Body should render trusted HTML")
	}

	cbDoc := renderSharedForm(t, "code-block", "ID", "rt-step-input", "Class", "raw-text-preview", "Content", "hello")
	pres := formNodes(cbDoc, "pre")
	requireFormAttr(t, pres[0], "id", "rt-step-input")
	cls, _ := formAttr(pres[0], "class")
	if !strings.Contains(cls, "raw-text-preview") {
		t.Errorf("code-block class %q missing raw-text-preview", cls)
	}
}

func TestDialogTitleFooterHideCloseAndFieldHelpers(t *testing.T) {
	dlgDoc := renderSharedForm(t, "dialog",
		"ID", "confirm-dlg",
		"Title", "Delete item?",
		"Body", template.HTML(`<p>Are you sure?</p>`),
		"Footer", template.HTML(`<button type="button">Confirm</button>`),
		"HideClose", true,
	)
	if len(formNodes(dlgDoc, "h2")) != 1 || len(formNodes(dlgDoc, "footer")) != 1 {
		t.Fatalf("expected dialog Title <h2> and <footer>")
	}
	if len(formNodes(dlgDoc, "form")) != 0 {
		t.Fatalf("HideClose dialog should omit default <form method=\"dialog\">")
	}

	lblDoc := renderSharedForm(t, "field-label", "Label", "Email", "For", "email-input", "Required", true)
	labels := formNodes(lblDoc, "label")
	if len(labels) != 1 {
		t.Fatalf("expected <label> when For is set")
	}
	requireFormAttr(t, labels[0], "for", "email-input")

	dlDoc := renderSharedForm(t, "datalist",
		"ID", "models",
		"Options", []map[string]any{
			{"Value": "gpt-4o", "Label": "GPT-4o"},
			{"Value": "claude"},
		},
	)
	opts := formNodes(dlDoc, "option")
	if len(opts) != 2 {
		t.Fatalf("expected 2 datalist <option>s, got %d", len(opts))
	}
	requireFormAttr(t, opts[0], "value", "gpt-4o")
	requireFormAttr(t, opts[0], "label", "GPT-4o")
}
