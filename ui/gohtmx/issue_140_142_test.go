package ui

import (
	"html/template"
	"os"
	"strings"
	"testing"
)

func TestIssues140To142(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// #140: workbench / studio-layout 3-column workspace
	wbHTML, err := Capture(tpl, "workbench", WorkbenchArgs{
		ID:        "wb",
		AriaLabel: "Rule Studio",
		List:      template.HTML("<nav>Rules</nav>"),
		Stage:     template.HTML("<main>Canvas</main>"),
		Inspector: template.HTML("<aside>Inspector</aside>"),
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`ui-workbench`, `ui-workbench__list`, `ui-workbench__stage`, `ui-workbench__inspector`} {
		if !strings.Contains(string(wbHTML), want) {
			t.Fatalf("workbench missing %q: %s", want, wbHTML)
		}
	}
	studioHTML, err := Capture(tpl, "studio-layout", WorkbenchArgs{ID: "st", Stage: template.HTML("<p>Stage</p>")})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(studioHTML), `ui-workbench`) {
		t.Fatalf("studio-layout did not render workbench: %s", studioHTML)
	}

	// #141: timeline Marker & status-toned step cards
	tlHTML, err := Capture(tpl, "timeline", TimelineArgs{
		ID:     "tl",
		Marker: true,
		Items: []TimelineItem{
			{Label: "Fetch", Status: "succeeded"},
			{Label: "Analyze", Status: "running", Active: true},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`ui-timeline--markers`, `data-markers="true"`, `ui-timeline__marker`, `ui-timeline__card`, `data-status="running"`, `data-active="true"`, `aria-current="step"`} {
		if !strings.Contains(string(tlHTML), want) {
			t.Fatalf("timeline missing %q: %s", want, tlHTML)
		}
	}

	// #142: graph / node-graph SVG pattern
	gHTML, err := Capture(tpl, "node-graph", GraphArgs{
		ID:      "onto",
		Label:   "Knowledge Graph",
		ViewBox: "0 0 400 200",
		Nodes: []GraphNode{
			{ID: "n1", Label: "Concept", Kind: "entity", X: 80, Y: 100, Active: true},
			{ID: "n2", Label: "Rule", Kind: "rule", X: 280, Y: 100, Dimmed: true},
		},
		Edges: []GraphEdge{
			{From: "n1", To: "n2", Label: "governs", X1: 80, Y1: 100, X2: 280, Y2: 100, Active: true},
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`ui-graph__svg`, `viewBox="0 0 400 200"`, `ui-graph__edge`, `ui-graph__node`, `data-node-id="n1"`, `data-kind="entity"`, `data-active="true"`, `data-dimmed="true"`, `<title>governs</title>`} {
		if !strings.Contains(string(gHTML), want) {
			t.Fatalf("node-graph missing %q: %s", want, gHTML)
		}
	}

	patternsCSS, err := os.ReadFile("assets/ely-patterns.css")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`.ui-workbench`, `.ui-timeline--markers`, `.ui-graph__svg`} {
		if !strings.Contains(string(patternsCSS), want) {
			t.Fatalf("ely-patterns.css missing %q", want)
		}
	}
}
