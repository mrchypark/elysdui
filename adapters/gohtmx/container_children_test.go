package gohtmx

import (
	"bytes"
	"strings"
	"testing"
)

func TestCatalogueCompositionContainersRenderChildren(t *testing.T) {
	registry, err := CatalogueRegistry()
	if err != nil {
		t.Fatal(err)
	}
	containers := []string{
		"basic/card", "basic/grid", "basic/stack",
		"layout/Card", "layout/Fieldset", "layout/Frame", "layout/Group",
		"layout/HStack", "layout/Masonry", "layout/Panel", "layout/Section",
		"layout/SimpleGrid", "layout/Stack", "layout/VStack", "layout/Well",
	}
	for _, name := range containers {
		t.Run(name, func(t *testing.T) {
			screen := Screen{
				Version: Version,
				ID:      "container-screen",
				Root: Node{ID: "root", Type: "region", Children: []Node{
					{ID: "container", Type: name, Children: []Node{
						{ID: "child", Type: "text", Props: map[string]any{"text": "Nested child"}},
					}},
				}},
			}
			plan, err := Compile(screen, registry)
			if err != nil {
				t.Fatal(err)
			}
			var output bytes.Buffer
			if err := plan.Render(&output, RenderContext{}); err != nil {
				t.Fatal(err)
			}
			rendered := output.String()
			if !strings.Contains(rendered, "Nested child") || !strings.Contains(rendered, `id="child"`) {
				t.Fatalf("rendered output omitted the nested child: %s", rendered)
			}
			checkUniqueDOMIDs(t, rendered)
		})
	}
}

func TestCatalogueCompositionContainerKeepsProps(t *testing.T) {
	registry, err := CatalogueRegistry()
	if err != nil {
		t.Fatal(err)
	}
	screen := Screen{
		Version: Version,
		ID:      "card-screen",
		Root: Node{ID: "root", Type: "region", Children: []Node{
			{ID: "card", Type: "layout/Card", Props: map[string]any{"title": "Card title"}, Children: []Node{
				{ID: "child", Type: "text", Props: map[string]any{"text": "Card child"}},
			}},
		}},
	}
	plan, err := Compile(screen, registry)
	if err != nil {
		t.Fatal(err)
	}
	var output bytes.Buffer
	if err := plan.Render(&output, RenderContext{}); err != nil {
		t.Fatal(err)
	}
	rendered := output.String()
	if !strings.Contains(rendered, "Card title") || !strings.Contains(rendered, "Card child") {
		t.Fatalf("container lost its props or children: %s", rendered)
	}
}

func TestCatalogueLeafStillRejectsChildren(t *testing.T) {
	registry, err := CatalogueRegistry()
	if err != nil {
		t.Fatal(err)
	}
	screen := Screen{
		Version: Version,
		ID:      "leaf-screen",
		Root: Node{ID: "root", Type: "region", Children: []Node{
			{ID: "leaf", Type: "layout/Accordion", Children: []Node{
				{ID: "child", Type: "text", Props: map[string]any{"text": "Invalid child"}},
			}},
		}},
	}
	if _, err := Compile(screen, registry); err == nil || !strings.Contains(err.Error(), "cannot contain children") {
		t.Fatalf("leaf accepted children: %v", err)
	}
}
