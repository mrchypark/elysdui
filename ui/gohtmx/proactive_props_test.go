package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestProactiveShadcnProps(t *testing.T) {
	sw := renderSharedForm(t, "switch", "ID", "sw1", "Class", "custom-switch")
	if cls, _ := formAttr(formNodes(sw, "span")[0], "class"); !strings.Contains(cls, "custom-switch") {
		t.Errorf("switch class %q missing custom-switch", cls)
	}

	sl := renderSharedForm(t, "slider", "ID", "sl1", "Class", "custom-slider")
	if cls, _ := formAttr(formNodes(sl, "span")[0], "class"); !strings.Contains(cls, "custom-slider") {
		t.Errorf("slider class %q missing custom-slider", cls)
	}

	sep := renderSharedForm(t, "separator", "ID", "sep1", "Class", "my-sep", "Attrs", map[string]string{"data-sep": "1"})
	sepNode := formNodes(sep, "div")[0]
	if cls, _ := formAttr(sepNode, "class"); !strings.Contains(cls, "my-sep") {
		t.Errorf("separator class %q missing my-sep", cls)
	}
	requireFormAttr(t, sepNode, "data-sep", "1")

	kbdDoc := renderSharedForm(t, "kbd", "Class", "key-pill", "Body", template.HTML(`<span>⌘</span>K`))
	kbdNode := formNodes(kbdDoc, "kbd")[0]
	if cls, _ := formAttr(kbdNode, "class"); !strings.Contains(cls, "key-pill") {
		t.Errorf("kbd class %q missing key-pill", cls)
	}
	if len(formNodes(kbdDoc, "span")) != 1 {
		t.Fatalf("expected <span> inside kbd Body")
	}

	fl := renderSharedForm(t, "field-label", "Label", "API Key", "For", "api-key", "Required", true, "RequiredLabel", "필수", "Attrs", map[string]string{"data-lbl": "1"})
	lblNode := formNodes(fl, "label")[0]
	requireFormAttr(t, lblNode, "data-lbl", "1")
	small := formNodes(fl, "small")[0]
	if small.FirstChild == nil || small.FirstChild.Data != "필수" {
		t.Fatalf("expected localized RequiredLabel on field-label")
	}

	flHiddenOpt := renderSharedForm(t, "field-label", "Label", "Note", "HideOptional", true)
	if len(formNodes(flHiddenOpt, "small")) != 0 {
		t.Fatalf("HideOptional field-label should omit <small>Optional</small>")
	}

	fd := renderSharedForm(t, "field-description", "ID", "desc1", "Class", "help-copy", "Body", template.HTML(`See <strong>docs</strong>`), "Attrs", map[string]string{"data-help": "1"})
	pNode := formNodes(fd, "p")[0]
	requireFormAttr(t, pNode, "class", "help-copy")
	requireFormAttr(t, pNode, "data-help", "1")
	if len(formNodes(fd, "strong")) != 1 {
		t.Fatalf("expected <strong> inside field-description Body")
	}
}

func TestProactivePatternAndControlProps(t *testing.T) {
	st := renderSharedForm(t, "stack", "ID", "st1", "Class", "gap-sm", "Body", template.HTML(`<span>Item</span>`), "Attrs", map[string]string{"data-stack": "1"})
	stDiv := formNodes(st, "div")[0]
	requireFormAttr(t, stDiv, "id", "st1")
	requireFormAttr(t, stDiv, "data-stack", "1")
	if len(formNodes(st, "span")) != 1 {
		t.Fatalf("expected <span> inside stack Body")
	}

	av := renderSharedForm(t, "avatar", "ID", "av1", "Class", "sm-avatar", "Text", "CY", "Attrs", map[string]string{"data-av": "1"})
	avSpan := formNodes(av, "span")[0]
	requireFormAttr(t, avSpan, "id", "av1")
	requireFormAttr(t, avSpan, "data-av", "1")

	acc := renderSharedForm(t, "accordion", "ID", "acc1", "Class", "acc-wrap", "Attrs", map[string]string{"data-acc": "1"},
		"Items", []map[string]any{{"ID": "acc-item-1", "Class": "acc-card", "Label": "Section", "Body": template.HTML(`<em>Details</em>`), "Attrs": map[string]string{"data-item": "1"}}})
	requireFormAttr(t, formNodes(acc, "div")[0], "data-acc", "1")
	det := formNodes(acc, "details")[0]
	requireFormAttr(t, det, "id", "acc-item-1")
	requireFormAttr(t, det, "data-item", "1")
	if len(formNodes(acc, "em")) != 1 {
		t.Fatalf("expected <em> inside accordion item Body")
	}

	bc := renderSharedForm(t, "breadcrumb", "ID", "bc1", "Class", "crumbs", "Attrs", map[string]string{"data-bc": "1"},
		"Items", []map[string]any{{"Label": "Home", "Href": "/", "Attrs": map[string]string{"hx-boost": "true"}}, {"Label": "Current"}})
	requireFormAttr(t, formNodes(bc, "nav")[0], "id", "bc1")
	requireFormAttr(t, formNodes(bc, "nav")[0], "data-bc", "1")
	requireFormAttr(t, formNodes(bc, "a")[0], "hx-boost", "true")

	tbl := renderSharedForm(t, "table", "ID", "t-empty", "EmptyLabel", "비어 있음", "Attrs", map[string]string{"data-tbl": "1"})
	requireFormAttr(t, formNodes(tbl, "div")[0], "data-tbl", "1")
	if td := formNodes(tbl, "td")[0]; td.FirstChild == nil || td.FirstChild.Data != "비어 있음" {
		t.Fatalf("expected localized EmptyLabel on table")
	}

	for _, name := range []string{"clearable-input", "password-input", "date-picker", "combobox", "multi-select", "selectable-list"} {
		doc := renderSharedForm(t, name, "ID", "c-"+name, "Name", "f", "Class", "custom-ctrl")
		root := formNodes(doc, "div")[0]
		requireFormAttr(t, root, "class", "custom-ctrl")
	}
}
