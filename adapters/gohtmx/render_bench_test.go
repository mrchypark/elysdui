package gohtmx_test

import (
	"bytes"
	"strings"
	"testing"

	sdui "github.com/mrchypark/elysdui/adapters/gohtmx"
)

func benchmarkPlan(b *testing.B) (*sdui.Plan, map[string]any) {
	b.Helper()
	registry, err := sdui.CatalogueRegistry()
	if err != nil {
		b.Fatal(err)
	}
	schema := `{
		"version": "1",
		"id": "bench-screen",
		"root": {
			"id": "bench-region",
			"type": "region",
			"props": {"label": "Bench"},
			"children": [
				{
					"id": "bench-form",
					"type": "form",
					"event": {"on": "submit", "action": "save", "target": "bench-region"},
					"children": [
						{
							"id": "bench-stack",
							"type": "stack",
							"props": {"direction": "column", "gap": "sm"},
							"children": [
								{
									"id": "row-item",
									"type": "input",
									"repeat": {"items": "/@data/items", "as": "item", "key": "/id"},
									"props": {"name": "field"},
									"bindings": {"label": "/@vars/item/label", "value": "/@vars/item/value"}
								},
								{
									"id": "bench-save",
									"type": "button",
									"props": {"type": "submit", "label": "Save"}
								}
							]
						}
					]
				}
			]
		}
	}`
	screen, err := sdui.Decode(strings.NewReader(schema))
	if err != nil {
		b.Fatal(err)
	}
	plan, err := sdui.Compile(screen, registry)
	if err != nil {
		b.Fatal(err)
	}
	items := make([]any, 20)
	for i := range items {
		items[i] = map[string]any{"id": i + 1, "label": "Item", "value": "val"}
	}
	return plan, map[string]any{"items": items}
}

func BenchmarkPlanRender(b *testing.B) {
	plan, data := benchmarkPlan(b)
	ctx := sdui.RenderContext{Data: data, CSRF: "token-123", Endpoint: "/bench", Revision: "1-abc"}
	var buf bytes.Buffer
	buf.Grow(16 << 10)
	b.ReportAllocs()
	b.ResetTimer()
	for range b.N {
		buf.Reset()
		if err := plan.Render(&buf, ctx); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkPlanRenderRegion(b *testing.B) {
	plan, data := benchmarkPlan(b)
	ctx := sdui.RenderContext{Data: data, CSRF: "token-123", Endpoint: "/bench", Revision: "1-abc"}
	var buf bytes.Buffer
	buf.Grow(16 << 10)
	b.ReportAllocs()
	b.ResetTimer()
	for range b.N {
		buf.Reset()
		if err := plan.RenderRegion(&buf, "bench-region", ctx); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkCatalogueRegistry(b *testing.B) {
	b.ReportAllocs()
	for range b.N {
		r, err := sdui.CatalogueRegistry()
		if err != nil {
			b.Fatal(err)
		}
		if len(r.Definitions()) == 0 {
			b.Fatal("empty registry")
		}
	}
}
