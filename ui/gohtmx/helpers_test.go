package ui

import (
	"bytes"
	"html/template"
	"strings"
	"testing"
)

func TestHelpersAttrsSlotAndTags(t *testing.T) {
	tpl, err := template.New("h").Funcs(Funcs()).Parse(
		`{{openTag .Tag "div" (attrs . "base")}}{{slot . "Body" "Content" "Label"}}{{closeTag .Tag "div"}}`,
	)
	if err != nil {
		t.Fatal(err)
	}

	var out bytes.Buffer
	if err := tpl.Execute(&out, map[string]any{
		"Tag":       "aside",
		"ID":        "box-1",
		"Class":     "extra",
		"TitleAttr": "Hint",
		"Hidden":    true,
		"Attrs":     map[string]string{"role": "region", "draggable": "true", "lang": "ko", "data-x": "1"},
		"Body":      template.HTML(`<strong>Hi</strong>`),
	}); err != nil {
		t.Fatal(err)
	}
	got := out.String()
	for _, want := range []string{`<aside `, `id="box-1"`, `class="base extra"`, `title="Hint"`, `hidden`, `data-x="1"`, `draggable="true"`, `lang="ko"`, `role="region"`, `><strong>Hi</strong></aside>`} {
		if !strings.Contains(got, want) {
			t.Errorf("missing %q in %s", want, got)
		}
	}

	// Unsafe tag falls back to default, and plain string Body is auto-escaped.
	out.Reset()
	if err := tpl.Execute(&out, map[string]any{
		"Tag":  "script",
		"Body": `<script>alert(1)</script>`,
	}); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(out.String(), "<script>") {
		t.Fatalf("unsafe tag or unescaped string leaked: %s", out.String())
	}

	// Unsafe Attrs key is rejected.
	out.Reset()
	if err := tpl.Execute(&out, map[string]any{
		"Attrs": map[string]string{"onclick": "alert(1)"},
	}); err == nil {
		t.Fatalf("expected error for unsafe attribute key")
	}
}
