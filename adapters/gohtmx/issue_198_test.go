package gohtmx

import (
	"bytes"
	"context"
	"errors"
	"net/http"
	"net/http/httptest"
	"regexp"
	"strings"
	"testing"

	"github.com/mrchypark/elysdui/sdui"
)

func TestIssue198LocalizedRegistryAndVisibleInputLabels(t *testing.T) {
	// 1. DefaultRegistryWithOptions(WithLocale("ko")) renders visible <label for="..."> linked to <input id="..."> with localized Required badge
	regKo, err := DefaultRegistryWithOptions(WithLocale("ko"))
	if err != nil {
		t.Fatal(err)
	}
	screen := Screen{
		Version: Version,
		ID:      "profile-screen",
		Root: Node{
			ID:   "profile-form",
			Type: "form",
			Children: []Node{
				{ID: "display-name", Type: "input", Props: map[string]any{"name": "displayName", "label": "표시 이름", "required": true}},
				{ID: "search-only", Type: "input", Props: map[string]any{"name": "q", "label": "검색", "visibleLabel": false}},
				{ID: "empty-label", Type: "input", Props: map[string]any{"name": "empty", "label": ""}},
				{ID: "secret-id", Type: "input", Props: map[string]any{"name": "id", "label": "ID", "type": "hidden", "value": "42"}},
			},
		},
	}
	plan, err := Compile(screen, regKo)
	if err != nil {
		t.Fatal(err)
	}
	if got := plan.Locale(); got != "ko" {
		t.Fatalf("plan.Locale() = %q, want ko", got)
	}
	var buf bytes.Buffer
	if err := plan.Render(&buf, RenderContext{Endpoint: "/sdui/action"}); err != nil {
		t.Fatal(err)
	}
	html := buf.String()
	m := regexp.MustCompile(`<label data-slot="field-label" for="([^"]+)">표시 이름 <small>필수</small></label>`).FindStringSubmatch(html)
	if len(m) != 2 {
		t.Fatalf("expected visible localized <label for=...> for display-name:\n%s", html)
	}
	controlID := m[1]
	for _, want := range []string{
		`data-slot="field"`,
		`id="` + controlID + `" name="displayName"`,
		`aria-label="검색"`,
	} {
		if !strings.Contains(html, want) {
			t.Fatalf("localized form HTML missing %q:\n%s", want, html)
		}
	}
	// When visible <label for="id"> is rendered, input must not shadow it with redundant aria-label
	if strings.Contains(html, `aria-label="표시 이름"`) {
		t.Fatalf("visible-labeled input must not emit redundant aria-label overriding <label for>:\n%s", html)
	}
	// visibleLabel: false, label: "", and type: "hidden" must not emit visible <label>
	if strings.Count(html, `<label data-slot="field-label"`) != 1 {
		t.Fatalf("expected exactly 1 visible <label>:\n%s", html)
	}

	// Handler.page emits <html lang="ko"> matching plan.Locale()
	h, err := NewHandler(plan, Config{
		Endpoint:     "/sdui/action",
		Authenticate: func(*http.Request) (string, error) { return "user-1", nil },
		Authorize:    func(context.Context, string) error { return nil },
		CSRF:         func(*http.Request) (string, error) { return "csrf-token", nil },
	})
	if err != nil {
		t.Fatal(err)
	}
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, httptest.NewRequest(http.MethodGet, "/sdui", nil))
	if rec.Code != http.StatusOK || !strings.Contains(rec.Body.String(), `<html lang="ko">`) {
		t.Fatalf("expected <html lang=\"ko\"> in full-page Handler response (status=%d):\n%s", rec.Code, rec.Body.String())
	}

	// Native projection strips default visibleLabel=true for v1 wire compatibility and fails closed on visibleLabel=false
	coreReg, err := sdui.DefaultRegistry()
	if err != nil {
		t.Fatal(err)
	}
	caps := []string{"region", "form", "input"}
	corePlan, err := sdui.Compile(sdui.Screen{
		Version: sdui.Version,
		ID:      "native-check",
		Root: sdui.Node{
			ID:   "main",
			Type: "region",
			Children: []sdui.Node{
				{
					ID:   "f",
					Type: "form",
					Children: []sdui.Node{
						{ID: "ok", Type: "input", Props: map[string]any{"name": "n", "label": "Name"}},
					},
				},
			},
		},
	}, coreReg)
	if err != nil {
		t.Fatal(err)
	}
	nativeRegion, err := corePlan.ResolveNative("main", sdui.ResolveContext{}, caps)
	if err != nil {
		t.Fatal(err)
	}
	if _, leaked := nativeRegion.Children[0].Children[0].Props["visibleLabel"]; leaked {
		t.Fatalf("native v1 wire props must not emit visibleLabel: %+v", nativeRegion.Children[0].Children[0].Props)
	}
	hiddenLabelPlan, err := sdui.Compile(sdui.Screen{
		Version: sdui.Version,
		ID:      "native-hidden-label",
		Root: sdui.Node{
			ID:   "main",
			Type: "region",
			Children: []sdui.Node{
				{
					ID:   "f",
					Type: "form",
					Children: []sdui.Node{
						{ID: "bad", Type: "input", Props: map[string]any{"name": "n", "label": "Name", "visibleLabel": false}},
					},
				},
			},
		},
	}, coreReg)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := hiddenLabelPlan.ResolveNative("main", sdui.ResolveContext{}, caps); !errors.Is(err, sdui.ErrUnsupportedNative) {
		t.Fatalf("expected ErrUnsupportedNative for input visibleLabel=false, got %v", err)
	}

	// 2. CatalogueRegistry(WithLocale("ko")) localizes empty basic/table AND supports emptyLabel override
	catKo, err := CatalogueRegistry(WithLocale("ko"))
	if err != nil {
		t.Fatal(err)
	}
	tableScreen := Screen{
		Version: Version,
		ID:      "tables-screen",
		Root: Node{
			ID:   "root",
			Type: "stack",
			Children: []Node{
				{
					ID:   "ko-default-empty",
					Type: "basic/table",
					Props: map[string]any{
						"columns": []any{map[string]any{"label": "이름"}},
						"rows":    []any{},
					},
				},
				{
					ID:   "custom-empty",
					Type: "basic/table",
					Props: map[string]any{
						"columns":    []any{map[string]any{"label": "이름"}},
						"rows":       []any{},
						"emptyLabel": "등록된 항목이 없습니다",
					},
				},
			},
		},
	}
	tablePlan, err := Compile(tableScreen, catKo)
	if err != nil {
		t.Fatal(err)
	}
	buf.Reset()
	if err := tablePlan.Render(&buf, RenderContext{Endpoint: "/sdui/action"}); err != nil {
		t.Fatal(err)
	}
	tableHTML := buf.String()
	if !strings.Contains(tableHTML, "데이터가 없습니다") {
		t.Fatalf("localized empty basic/table should render Korean fallback:\n%s", tableHTML)
	}
	if !strings.Contains(tableHTML, "등록된 항목이 없습니다") {
		t.Fatalf("basic/table emptyLabel override missing:\n%s", tableHTML)
	}
}
