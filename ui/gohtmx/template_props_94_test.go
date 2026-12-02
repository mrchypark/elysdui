package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestProgressSupportsClassHiddenAndAttrs(t *testing.T) {
	doc := renderSharedForm(t, "progress",
		"ID", "raw-upload-progress",
		"Class", "upload-bar",
		"Hidden", true,
		"Attrs", map[string]string{"data-state": "idle"},
	)
	bars := formNodes(doc, "progress")
	if len(bars) != 1 {
		t.Fatalf("expected 1 <progress>, got %d", len(bars))
	}
	requireFormAttr(t, bars[0], "id", "raw-upload-progress")
	requireFormAttr(t, bars[0], "class", "upload-bar")
	requireFormAttr(t, bars[0], "hidden", "")
	requireFormAttr(t, bars[0], "data-state", "idle")
}

func TestBadgeSupportsTagClassAndBody(t *testing.T) {
	linkDoc := renderSharedForm(t, "badge",
		"Tag", "a",
		"Href", "/alerts",
		"Class", "has-pending",
		"Body", template.HTML(`Pending <strong>3</strong>`),
		"Attrs", map[string]string{"hx-get": "/alerts"},
	)
	links := formNodes(linkDoc, "a")
	if len(links) != 1 {
		t.Fatalf("expected 1 <a> badge, got %d", len(links))
	}
	if len(formNodes(linkDoc, "span")) != 0 {
		t.Fatalf("did not expect <span> when Tag=a")
	}
	requireFormAttr(t, links[0], "href", "/alerts")
	requireFormAttr(t, links[0], "hx-get", "/alerts")
	cls, _ := formAttr(links[0], "class")
	if !strings.Contains(cls, "has-pending") {
		t.Errorf("badge class %q missing has-pending", cls)
	}
	if len(formNodes(linkDoc, "strong")) != 1 {
		t.Errorf("expected <strong> child inside badge Body")
	}

	btnDoc := renderSharedForm(t, "badge", "Tag", "button", "Text", "Filter")
	btns := formNodes(btnDoc, "button")
	if len(btns) != 1 {
		t.Fatalf("expected 1 <button> badge, got %d", len(btns))
	}
	requireFormAttr(t, btns[0], "type", "button")

	escapedDoc := renderSharedForm(t, "badge", "Body", `<strong>3</strong>`)
	if len(formNodes(escapedDoc, "strong")) != 0 {
		t.Fatalf("plain string Body on badge must stay auto-escaped")
	}
}

func TestAlertSupportsIDClassAndAttrs(t *testing.T) {
	doc := renderSharedForm(t, "alert",
		"ID", "banner-alert",
		"Class", "is-inline",
		"Title", "Notice",
		"Content", "Saved",
		"Urgent", true,
		"Attrs", map[string]string{"data-banner": "1"},
	)
	asides := formNodes(doc, "aside")
	if len(asides) != 1 {
		t.Fatalf("expected 1 <aside>, got %d", len(asides))
	}
	requireFormAttr(t, asides[0], "id", "banner-alert")
	requireFormAttr(t, asides[0], "role", "alert")
	requireFormAttr(t, asides[0], "data-banner", "1")
	cls, _ := formAttr(asides[0], "class")
	if !strings.Contains(cls, "ui-alert") || !strings.Contains(cls, "is-inline") {
		t.Errorf("alert class %q missing ui-alert or is-inline", cls)
	}
}

func TestRadioGroupSupportsClassAndOptionBody(t *testing.T) {
	doc := renderSharedForm(t, "radio-group",
		"ID", "plan-group",
		"Name", "plan",
		"Value", "pro",
		"Class", "plan-cards",
		"AriaLabel", "Plan",
		"Attrs", map[string]string{"data-layout": "cards"},
		"Options", []Option{
			{Value: "free", Class: "card-opt", Body: template.HTML(`<strong>Free</strong><span>$0</span>`)},
			{Value: "pro", Label: "Pro"},
		},
	)
	groups := formNodes(doc, "div")
	if len(groups) != 1 {
		t.Fatalf("expected 1 radio-group <div>, got %d", len(groups))
	}
	requireFormAttr(t, groups[0], "id", "plan-group")
	requireFormAttr(t, groups[0], "class", "plan-cards")
	requireFormAttr(t, groups[0], "data-layout", "cards")

	labels := formNodes(doc, "label")
	if len(labels) != 2 {
		t.Fatalf("expected 2 radio <label>s, got %d", len(labels))
	}
	requireFormAttr(t, labels[0], "class", "card-opt")
	if len(formNodes(doc, "strong")) != 1 {
		t.Errorf("expected <strong> in radio option Body")
	}

	escapedDoc := renderSharedForm(t, "radio-group",
		"Name", "x",
		"Options", []map[string]any{{"Value": "a", "Body": "<strong>Raw</strong>"}},
	)
	if len(formNodes(escapedDoc, "strong")) != 0 {
		t.Fatalf("plain string Body on radio option must stay auto-escaped")
	}
}
