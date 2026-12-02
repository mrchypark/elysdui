package ui

import (
	"html/template"
	"testing"
)

func TestElyButtonVariantsRetainSharedStyles(t *testing.T) {
	for alias, shared := range map[string]string{"primary": "default", "danger": "destructive", "subtle": "secondary"} {
		for _, href := range []string{"", "/components"} {
			aliasDoc := renderSharedForm(t, "button", "Label", "Save", "Variant", alias, "Href", href, "Disabled", true)
			sharedDoc := renderSharedForm(t, "button", "Label", "Save", "Variant", shared, "Href", href, "Disabled", true)
			tag := "button"
			if href != "" {
				tag = "a"
			}
			aliasNodes, sharedNodes := formNodes(aliasDoc, tag), formNodes(sharedDoc, tag)
			if len(aliasNodes) != 1 || len(sharedNodes) != 1 {
				t.Fatalf("%s did not render one %s", alias, tag)
			}
			got, _ := formAttr(aliasNodes[0], "class")
			want, _ := formAttr(sharedNodes[0], "class")
			if got != want {
				t.Errorf("%s lost shared %s styling", alias, shared)
			}
			requireFormAttr(t, aliasNodes[0], "data-variant", alias)
			if tag == "button" {
				requireFormAttr(t, aliasNodes[0], "disabled", "")
			}
		}
	}
}

func TestElyButtonLinkTargetAndRel(t *testing.T) {
	blankDoc := renderSharedForm(t, "button", "Label", "Docs", "Href", "https://example.com", "Target", "_blank")
	blankLinks := formNodes(blankDoc, "a")
	if len(blankLinks) != 1 {
		t.Fatalf("expected 1 <a>, got %d", len(blankLinks))
	}
	requireFormAttr(t, blankLinks[0], "href", "https://example.com")
	requireFormAttr(t, blankLinks[0], "target", "_blank")
	requireFormAttr(t, blankLinks[0], "rel", "noopener noreferrer")

	customDoc := renderSharedForm(t, "button", "Label", "Ext", "Href", "https://example.com", "Target", "_blank", "Rel", "noopener")
	customLinks := formNodes(customDoc, "a")
	requireFormAttr(t, customLinks[0], "rel", "noopener")

	disabledDoc := renderSharedForm(t, "button", "Label", "Off", "Href", "https://example.com", "Target", "_blank", "Disabled", true)
	disabledLinks := formNodes(disabledDoc, "a")
	for _, attr := range []string{"href", "target", "rel"} {
		if _, ok := formAttr(disabledLinks[0], attr); ok {
			t.Errorf("disabled link button should omit %q", attr)
		}
	}
}

func TestElyButtonBodySlot(t *testing.T) {
	btnDoc := renderSharedForm(t, "button", "Label", "Fallback", "Body", template.HTML(`Alerts <strong>3</strong>`))
	if len(formNodes(btnDoc, "button")) != 1 {
		t.Fatalf("expected 1 <button>")
	}
	if len(formNodes(btnDoc, "strong")) != 1 {
		t.Fatalf("expected <strong> child inside <button> when Body is template.HTML")
	}

	linkDoc := renderSharedForm(t, "button", "Href", "/files", "Body", template.HTML(`<span class="name">doc.pdf</span><span class="mime">application/pdf</span>`))
	if len(formNodes(linkDoc, "a")) != 1 {
		t.Fatalf("expected 1 <a> in link mode")
	}
	if len(formNodes(linkDoc, "span")) != 2 {
		t.Fatalf("expected 2 <span> children inside <a> when Body is template.HTML")
	}

	escapedDoc := renderSharedForm(t, "button", "Body", `<strong>3</strong>`)
	if len(formNodes(escapedDoc, "strong")) != 0 {
		t.Fatalf("plain string Body must stay auto-escaped")
	}
}
