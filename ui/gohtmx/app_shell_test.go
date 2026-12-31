package ui

import (
	"bytes"
	"html/template"
	"strings"
	"testing"
)

func TestComposableAppShellTemplates(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatalf("NewTemplates() error = %v", err)
	}

	t.Run("app-shell with toolbar, sidebar, inspector, and escaping", func(t *testing.T) {
		var toolbar, sidebar, inspector, shell bytes.Buffer
		if err := tpl.ExecuteTemplate(&toolbar, "app-toolbar", map[string]any{
			"Leading":  template.HTML(`<button type="button" data-ely-shell-toggle="sidebar" aria-expanded="true">Nav</button>`),
			"Trailing": template.HTML(`<button type="button" data-ely-shell-toggle="inspector" aria-expanded="false">Info</button>`),
		}); err != nil {
			t.Fatalf("app-toolbar error = %v", err)
		}
		if err := tpl.ExecuteTemplate(&sidebar, "app-sidebar", map[string]any{
			"Label":   "Workspace nav",
			"Header":  "Project A",
			"Content": template.HTML(`<a href="/runs">Runs</a>`),
			"Footer":  "user@example.com",
		}); err != nil {
			t.Fatalf("app-sidebar error = %v", err)
		}
		if err := tpl.ExecuteTemplate(&inspector, "app-inspector", map[string]any{
			"Title":   "Details",
			"Content": "<script>alert(1)</script>",
		}); err != nil {
			t.Fatalf("app-inspector error = %v", err)
		}
		if err := tpl.ExecuteTemplate(&shell, "app-shell", map[string]any{
			"ID":                 "main-shell",
			"MainID":             "shell-main",
			"Header":             template.HTML(toolbar.String()),
			"Sidebar":            template.HTML(sidebar.String()),
			"Main":               template.HTML(`<p>Main body</p>`),
			"Inspector":          template.HTML(inspector.String()),
			"InspectorCollapsed": true,
			"Footer":             "Ready",
		}); err != nil {
			t.Fatalf("app-shell error = %v", err)
		}
		out := shell.String()
		for _, want := range []string{
			`id="main-shell"`,
			`data-ui-component="app-shell"`,
			`data-has-sidebar="true"`,
			`data-has-inspector="true"`,
			`data-inspector-collapsed="true"`,
			`data-ely-shell-resizer="sidebar"`,
			`id="shell-main" class="ely-app-shell__main"`,
			`class="ely-app-toolbar"`,
			`class="ely-app-sidebar"`,
			`class="ely-app-inspector"`,
			`&lt;script&gt;alert(1)&lt;/script&gt;`,
		} {
			if !strings.Contains(out, want) {
				t.Fatalf("expected %q in app-shell output:\n%s", want, out)
			}
		}
	})

	t.Run("foundation AppShell and Sidebar slot props", func(t *testing.T) {
		var appOut, sideOut bytes.Buffer
		if err := RenderComponent(tpl, &appOut, Component{
			Chapter: "layout", Name: "AppShell", ID: "slot-shell",
			Props: map[string]any{
				"Header":  template.HTML(`<strong>Custom Header</strong>`),
				"Sidebar": template.HTML(`<a href="/a">A</a>`),
				"Main":    template.HTML(`<p>Slot main</p>`),
				"Footer":  "Status ok",
			},
		}); err != nil {
			t.Fatalf("RenderComponent(AppShell) error = %v", err)
		}
		if !strings.Contains(appOut.String(), `<strong>Custom Header</strong>`) || !strings.Contains(appOut.String(), `<p>Slot main</p>`) {
			t.Fatalf("expected slot HTML in AppShell:\n%s", appOut.String())
		}

		if err := RenderComponent(tpl, &sideOut, Component{
			Chapter: "layout", Name: "Sidebar", ID: "slot-sidebar",
			Props: map[string]any{
				"Sidebar": template.HTML(`<a href="/x">X</a>`),
				"Main":    template.HTML(`<div>Detail</div>`),
			},
		}); err != nil {
			t.Fatalf("RenderComponent(Sidebar) error = %v", err)
		}
		if !strings.Contains(sideOut.String(), `<a href="/x">X</a>`) || !strings.Contains(sideOut.String(), `<div>Detail</div>`) {
			t.Fatalf("expected slot HTML in Sidebar:\n%s", sideOut.String())
		}
	})

	t.Run("issue #218 InspectorOverlay, sidebar-context-header, and detail-subbar", func(t *testing.T) {
		var shellBuf, ctxBuf, subBuf bytes.Buffer
		if err := tpl.ExecuteTemplate(&shellBuf, "app-shell", map[string]any{
			"ID":               "overlay-shell",
			"InspectorOverlay": "auto",
			"Sidebar":          template.HTML(`<nav>Nav</nav>`),
			"Main":             template.HTML(`<p>Main</p>`),
			"Inspector":        template.HTML(`<section>Info</section>`),
		}); err != nil {
			t.Fatalf("app-shell InspectorOverlay error = %v", err)
		}
		if !strings.Contains(shellBuf.String(), `data-inspector-overlay="auto"`) {
			t.Fatalf("missing data-inspector-overlay:\n%s", shellBuf.String())
		}

		if err := tpl.ExecuteTemplate(&ctxBuf, "sidebar-context-header", map[string]any{
			"BackHref":  "/w/demo/studio",
			"BackLabel": "←",
			"Title":     "문서",
			"Actions":   template.HTML(`<button type="button">+</button>`),
		}); err != nil {
			t.Fatalf("sidebar-context-header error = %v", err)
		}
		for _, want := range []string{`data-ui-component="sidebar-context-header"`, `href="/w/demo/studio"`, `문서`, `<button type="button">+</button>`} {
			if !strings.Contains(ctxBuf.String(), want) {
				t.Fatalf("sidebar-context-header missing %q:\n%s", want, ctxBuf.String())
			}
		}

		if err := tpl.ExecuteTemplate(&subBuf, "detail-subbar", map[string]any{
			"BackHref":  "/w/demo/decisions",
			"BackLabel": "목록",
			"Title":     "결정 #42",
			"Meta":      "확정",
			"PrevHref":  "/w/demo/decisions/41",
			"NextHref":  "/w/demo/decisions/43",
		}); err != nil {
			t.Fatalf("detail-subbar error = %v", err)
		}
		for _, want := range []string{`data-ui-component="detail-subbar"`, `href="/w/demo/decisions"`, `결정 #42`, `href="/w/demo/decisions/41"`, `href="/w/demo/decisions/43"`} {
			if !strings.Contains(subBuf.String(), want) {
				t.Fatalf("detail-subbar missing %q:\n%s", want, subBuf.String())
			}
		}
	})
}
