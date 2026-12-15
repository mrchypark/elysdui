package sduicatalogue

import (
	"fmt"
	ui "github.com/mrchypark/elysdui/ui/gohtmx"
	"html/template"
	"strconv"
	"testing"
)

func TestGeneratedYearDurationKeepIntegerCallerBoundsWithoutFixtureMax(t *testing.T) {
	manifest, fixtures, err := Build()
	if err != nil {
		t.Fatal(err)
	}
	seen := map[string]bool{}
	for _, contract := range manifest.Contracts {
		if contract.Name != "forms/YearPicker" && contract.Name != "forms/DurationPicker" {
			continue
		}
		bound := contract.Properties["max"]
		if bound.Type != "integer" || bound.Target != "Max" || bound.Format != "" {
			t.Fatalf("caller max contract drifted for %s: %+v", contract.Name, bound)
		}
		seen[contract.Name] = true
	}
	if len(seen) != 2 {
		t.Fatal("missing reviewed numeric alias contracts")
	}
	seenFixtures := map[string]bool{}
	for _, fixture := range fixtures {
		if !seen[fixture.Name] {
			continue
		}
		if _, exists := fixture.Props["max"]; exists {
			t.Fatalf("invalid inherited max remains in %s", fixture.Name)
		}
		seenFixtures[fixture.Name] = true
	}
	if len(seenFixtures) != 2 {
		t.Fatal("missing canonical alias fixture")
	}
}

func TestGeneratedThemeEditorAllowsFractionalSliderValuesForPrimaryAndAlias(t *testing.T) {
	manifest, _, err := Build()
	if err != nil {
		t.Fatal(err)
	}
	seen := map[string]bool{}
	for _, contract := range manifest.Contracts {
		if contract.Name != "theme/ThemeEditor" && contract.Name != "theme/ThemeProvider" {
			continue
		}
		for _, key := range []string{"radius", "fontScale"} {
			if property := contract.Properties[key]; property.Type != "number" {
				t.Errorf("%s %s = %q, want number for fractional slider values", contract.Name, key, property.Type)
			}
		}
		seen[contract.Name] = true
	}
	if len(seen) != 2 {
		t.Fatalf("missing ThemeEditor primary or alias contract: %v", seen)
	}
}

func TestGeneratedConnectionManagerAllowsItsTypedDevtoolsState(t *testing.T) {
	manifest, _, err := Build()
	if err != nil {
		t.Fatal(err)
	}
	for _, contract := range manifest.Contracts {
		if contract.Name != "devtools/ConnectionManager" {
			continue
		}
		devtools := contract.Properties["devtools"]
		if devtools.Type != "object" || devtools.AdditionalProperties != nil {
			t.Fatalf("ConnectionManager Devtools must remain a closed object: %+v", devtools)
		}
		connections := devtools.Properties["connections"]
		editing := devtools.Properties["editing"]
		if connections.Items == nil || editing.Type != "object" {
			t.Fatalf("ConnectionManager editing object missing: %+v", editing)
		}
		for key := range connections.Items.Properties {
			if _, ok := editing.Properties[key]; !ok {
				t.Errorf("editing lost connection field %q", key)
			}
		}
		test := devtools.Properties["test"]
		for key, want := range map[string]string{"state": "string", "ms": "number", "error": "string"} {
			if got := test.Properties[key].Type; got != want {
				t.Errorf("test.%s = %q, want %q", key, got, want)
			}
		}
		return
	}
	t.Fatal("missing ConnectionManager contract")
}

func TestGeneratedTableStructureEditorKeepsEditableFieldPropertiesClosed(t *testing.T) {
	manifest, _, err := Build()
	if err != nil {
		t.Fatal(err)
	}
	for _, contract := range manifest.Contracts {
		if contract.Name != "devtools/TableStructureEditor" {
			continue
		}
		devtools := contract.Properties["devtools"]
		if devtools.Type != "object" || devtools.AdditionalProperties != nil {
			t.Fatalf("TableStructureEditor Devtools must remain a closed object: %+v", devtools)
		}
		fields := devtools.Properties["fields"]
		if fields.Type != "array" || fields.Items == nil || fields.Items.Type != "object" || fields.Items.AdditionalProperties != nil {
			t.Fatalf("TableStructureEditor fields must remain closed objects: %+v", fields)
		}
		for key, want := range map[string]string{"nullable": "boolean", "default": "string"} {
			if got := fields.Items.Properties[key].Type; got != want {
				t.Errorf("fields.*.%s = %q, want %q", key, got, want)
			}
		}
		return
	}
	t.Fatal("missing TableStructureEditor contract")
}

func TestGeneratedWhiteboardKeepsRoundTrippableShapeGeometryClosed(t *testing.T) {
	manifest, _, err := Build()
	if err != nil {
		t.Fatal(err)
	}
	for _, contract := range manifest.Contracts {
		if contract.Name != "canvas/Whiteboard" {
			continue
		}
		scene := contract.Properties["canvasScene"]
		if scene.Type != "object" || scene.AdditionalProperties != nil {
			t.Fatalf("Whiteboard canvasScene must remain a closed object: %+v", scene)
		}
		shapes := scene.Properties["shapes"]
		if shapes.Type != "array" || shapes.Items == nil || shapes.Items.Type != "object" || shapes.Items.AdditionalProperties != nil {
			t.Fatalf("Whiteboard shapes must remain closed objects: %+v", shapes)
		}
		for key, want := range map[string]string{"stroke": "number", "hidden": "boolean", "locked": "boolean"} {
			if got := shapes.Items.Properties[key].Type; got != want {
				t.Errorf("shapes.*.%s = %q, want %q", key, got, want)
			}
		}
		for key := range map[string]struct{}{"x": {}, "y": {}, "w": {}, "h": {}} {
			if got := shapes.Items.Properties[key].Type; got != "number" {
				t.Errorf("shapes.*.%s = %q, want number", key, got)
			}
		}
		points := shapes.Items.Properties["points"]
		if points.Type != "array" || points.Items == nil || points.Items.Type != "object" || points.Items.AdditionalProperties != nil {
			t.Fatalf("Whiteboard shape points must remain closed objects: %+v", points)
		}
		for key := range map[string]struct{}{"x": {}, "y": {}} {
			if got := points.Items.Properties[key].Type; got != "number" {
				t.Errorf("points.*.%s = %q, want number", key, got)
			}
		}
		view := scene.Properties["view"]
		if view.Type != "object" || view.AdditionalProperties != nil {
			t.Fatalf("Whiteboard view must remain a closed object: %+v", view)
		}
		for key := range map[string]struct{}{"x": {}, "y": {}, "zoom": {}} {
			if got := view.Properties[key].Type; got != "number" {
				t.Errorf("view.%s = %q, want number", key, got)
			}
		}
		return
	}
	t.Fatal("missing Whiteboard contract")
}

func TestGeneratedStepperAndStateFixtureValues(t *testing.T) {
	manifest, fixtures, err := Build()
	if err != nil {
		t.Fatal(err)
	}
	if manifest.QualifiedNames != 1313 {
		t.Fatalf("qualified inventory = %d, want 1313", manifest.QualifiedNames)
	}
	steppers, dirty, formError := 0, false, false
	for _, fixture := range fixtures {
		switch fixture.Name {
		case "forms/Stepper":
			steppers++
			value := fmt.Sprint(fixture.Props["value"])
			if _, err := strconv.ParseFloat(value, 64); err != nil {
				t.Errorf("generated Stepper %s has invalid numeric value %q", fixture.Source, value)
			}
		case "forms/DirtyIndicator":
			dirty = dirty || fixture.Props["dirty"] == true
		case "forms/FormError":
			formError = formError || fixture.Props["error"] == "Example: email could not be saved."
		}
	}
	if steppers == 0 || !dirty || !formError {
		t.Fatalf("missing generated target fixtures: Stepper=%d dirty=%t error=%t", steppers, dirty, formError)
	}
}

func TestASTSelectsRendererBranchesAndMapsHelperFields(t *testing.T) {
	tpl, err := template.New("test").Funcs(ui.Funcs()).Parse(`{{define "component"}}{{if eq .Kind "One"}}{{template "helper" (dict "Heading" .Title "Rows" .Rows)}}{{else}}{{.Unrelated}}{{end}}{{if .Optional}}{{.Optional}}{{else}}{{.Fallback}}{{end}}{{end}}{{define "helper"}}<h2>{{or .Heading "Fallback title"}}</h2>{{range $i,$row := .Rows}}{{$row.Label}}{{range $row.Cells}}{{.}}{{end}}{{end}}{{end}}`)
	if err != nil {
		t.Fatal(err)
	}
	a := analyze(tpl, "component", map[string]any{"Kind": "One", "ID": "host-id"})
	for _, path := range []string{"Title", "Rows", "Rows.*.Label", "Rows.*.Cells", "Rows.*.Cells.*", "Optional", "Fallback"} {
		if a.refs[path] == nil {
			t.Errorf("missed caller path %s", path)
		}
	}
	for _, path := range []string{"Kind", "Heading", "Unrelated"} {
		if a.refs[path] != nil {
			t.Errorf("exposed non-caller path %s", path)
		}
	}
}
func TestRecursiveInferenceUnionsAndWireTargets(t *testing.T) {
	value, err := canonicalValue(map[string]any{"Rows": []any{map[string]any{"ID": "one", "Value": 1, "Selected": true}, map[string]any{"ID": "two", "Value": "unknown"}}, "URL": "/local"})
	if err != nil {
		t.Fatal(err)
	}
	full := infer(value)
	a := &analysis{refs: map[string]*access{"Rows": {hints: map[string]bool{"array": true}}, "Rows.*": {whole: true}, "URL": {whole: true}}, fixed: map[string]any{}}
	props, _, err := schemaFor(full, a, false)
	if err != nil {
		t.Fatal(err)
	}
	row := props["rows"].Items
	if row.Properties["id"].Target != "ID" || props["url"].Target != "URL" {
		t.Fatal("nested acronym targets lost")
	}
	if row.Properties["selected"].Required {
		t.Fatal("fixture presence must not imply required")
	}
	if len(row.Properties["value"].OneOf) != 2 {
		t.Fatal("heterogeneous scalar values lost")
	}
	projected, _, err := project(Property{Type: "object", Properties: props}, value, "")
	if err != nil {
		t.Fatal(err)
	}
	if projected.(map[string]any)["rows"].([]any)[0].(map[string]any)["id"] != "one" {
		t.Fatal("recursive fixture projection lost ID")
	}
	for input, want := range map[string]string{"URL": "url", "ID": "id", "AriaLabel": "ariaLabel", "AvatarURL": "avatarURL", "GeoJSON": "geoJSON"} {
		if got := wireKey(input); got != want {
			t.Errorf("wireKey(%s)=%s want%s", input, got, want)
		}
	}
}

func TestBasicTemplateExcludesLinkTarget(t *testing.T) {
	value, err := canonicalValue(map[string]any{"Label": "Docs", "Href": "/docs", "Target": "_blank", "Rel": "noopener"})
	if err != nil {
		t.Fatal(err)
	}
	full := infer(value)
	a := &analysis{refs: map[string]*access{"Label": {whole: true}, "Href": {whole: true}, "Target": {whole: true}, "Rel": {whole: true}}, fixed: map[string]any{}}
	props, excluded, err := schemaFor(full, a, false)
	if err != nil {
		t.Fatal(err)
	}
	if _, exists := props["target"]; exists {
		t.Fatal("basic template must not expose reserved target property")
	}
	if _, exists := props["rel"]; !exists {
		t.Fatal("expected rel property on basic link template")
	}
	found := false
	for _, ex := range excluded {
		if ex.Path == "Target" {
			found = true
			break
		}
	}
	if !found {
		t.Fatal("expected Target exclusion entry for basic template")
	}
}
