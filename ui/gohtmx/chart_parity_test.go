package ui

import (
	"bytes"
	"strings"
	"testing"
)

func TestExtendedChartAndDashboardAliasesResolveAndRender(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatalf("NewTemplates() error = %v", err)
	}
	cases := []struct {
		chapter string
		name    string
		want    string
	}{
		{"dashboard", "MapView", `data-ui-component="map-view"`},
		{"dashboard", "GeoHeatmap", `data-ui-component="map-view"`},
		{"dashboard", "WorldMap", `data-ui-component="map-view"`},
		{"charts", "CirclePacking", `ely-data__chart`},
		{"charts", "ContourChart", `ely-data__chart`},
		{"charts", "DifferenceChart", `ely-data__chart`},
		{"charts", "HexbinChart", `ely-data__chart`},
		{"charts", "HorizonChart", `ely-data__chart`},
		{"charts", "Log", `ely-data__chart`},
		{"charts", "ParallelSetsChart", `ely-data__chart`},
		{"charts", "RadialLineChart", `ely-data__chart`},
		{"charts", "RidgelineChart", `ely-data__chart`},
		{"charts", "SurfaceChart", `ely-data__chart`},
		{"charts", "Symlog", `ely-data__chart`},
		{"charts", "AdvancedChart", `ely-data__chart`},
		{"charts", "Curves", `ely-data__chart`},
		{"charts", "GeoChart", `ely-data__chart`},
		{"charts", "PolarChart", `ely-data__chart`},
		{"charts", "Streamgraph", `ely-data__chart`},
		{"charts", "Symbols", `ely-data__chart`},
		{"charts", "TreeChart", `ely-data__chart`},
		{"charts", "Voronoi", `ely-data__chart`},
	}
	for _, tc := range cases {
		t.Run(tc.chapter+"/"+tc.name, func(t *testing.T) {
			def, err := ResolveComponent(tc.chapter, tc.name)
			if err != nil {
				t.Fatalf("ResolveComponent(%q, %q) error = %v", tc.chapter, tc.name, err)
			}
			var buf bytes.Buffer
			if err := RenderComponent(tpl, &buf, Component{Chapter: tc.chapter, Name: tc.name, ID: "parity-test", Props: map[string]any{"AriaLabel": tc.name, "Caption": tc.name}}); err != nil {
				t.Fatalf("RenderComponent(%q, %q) [template=%s] error = %v", tc.chapter, tc.name, def.Template, err)
			}
			if !strings.Contains(buf.String(), tc.want) {
				t.Fatalf("expected %q in rendered output:\n%s", tc.want, buf.String())
			}
		})
	}
}
