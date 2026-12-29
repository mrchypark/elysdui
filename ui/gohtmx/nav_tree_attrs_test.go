package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestNavTreeItemAttachesAttrsToLink(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	out, err := Capture(tpl, "nav-tree", NavTreeArgs{
		Items: []NavTreeItem{
			{
				ID:        "item-docs",
				Class:     "custom-row",
				Label:     "Docs",
				Href:      "/w/demo/docs",
				Depth:     1,
				Current:   true,
				Attrs:     map[string]string{"hx-get": "/w/demo/docs", "hx-target": "#shell-content", "hx-swap": "outerHTML", "hx-push-url": "true"},
				ItemAttrs: map[string]string{"data-row-id": "docs-row"},
				Trailing:  template.HTML(`<button type="button">Pin</button>`),
			},
			{
				Label:    "Disabled",
				Href:     "/w/demo/locked",
				Disabled: true,
				Attrs:    map[string]string{"hx-get": "/w/demo/locked"},
			},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	html := string(out)

	liStart := strings.Index(html, `<li id="item-docs"`)
	if liStart < 0 {
		t.Fatalf("missing item-docs <li> in:\n%s", html)
	}
	liTagEnd := strings.Index(html[liStart:], ">")
	liTag := html[liStart : liStart+liTagEnd+1]
	for _, want := range []string{`class="ui-nav-tree__item custom-row"`, `data-depth="1"`, `style="--ui-nav-depth:1"`, `data-row-id="docs-row"`} {
		if !strings.Contains(liTag, want) {
			t.Errorf("<li> tag missing %q: %s", want, liTag)
		}
	}
	if strings.Contains(liTag, "hx-get") || strings.Contains(liTag, "hx-target") {
		t.Errorf("<li> tag must not contain link Attrs: %s", liTag)
	}

	aStart := strings.Index(html[liStart:], `<a class="ui-nav-tree__link"`)
	if aStart < 0 {
		t.Fatalf("missing <a> link in:\n%s", html)
	}
	aSub := html[liStart+aStart:]
	aTag := aSub[:strings.Index(aSub, ">")+1]
	for _, want := range []string{`href="/w/demo/docs"`, `hx-get="/w/demo/docs"`, `hx-target="#shell-content"`, `hx-swap="outerHTML"`, `hx-push-url="true"`, `aria-current="page"`} {
		if !strings.Contains(aTag, want) {
			t.Errorf("<a> tag missing %q: %s", want, aTag)
		}
	}
	if strings.Contains(aTag, "data-row-id") {
		t.Errorf("<a> tag must not contain ItemAttrs: %s", aTag)
	}

	disabledIdx := strings.Index(html, `aria-disabled="true"`)
	if disabledIdx < 0 {
		t.Fatalf("missing disabled item:\n%s", html)
	}
	disabledSub := html[disabledIdx:]
	if strings.Contains(disabledSub, `href="/w/demo/locked"`) || strings.Contains(disabledSub, `hx-get="/w/demo/locked"`) {
		t.Errorf("disabled item must omit href and Attrs:\n%s", disabledSub)
	}

	dictOut, err := Capture(tpl, "nav-tree", map[string]any{
		"Items": []map[string]any{
			{
				"Label":     "Map Item",
				"Href":      "/map",
				"Attrs":     map[string]any{"hx-get": "/map"},
				"ItemAttrs": map[string]any{"data-item": "map"},
			},
			{
				"Label": "Static",
				"Attrs": map[string]any{"data-static": "1"},
			},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	dictHTML := string(dictOut)
	if !strings.Contains(dictHTML, `data-item="map"`) || !strings.Contains(dictHTML, `<a class="ui-nav-tree__link" href="/map" hx-get="/map">`) || !strings.Contains(dictHTML, `<span class="ui-nav-tree__link" data-static="1">`) {
		t.Fatalf("unexpected dict nav-tree output:\n%s", dictHTML)
	}
}
