// Package gohtmx adapts semantic SDUI plans to the standalone Go HTML/HTMX UI.
package gohtmx

import (
	"fmt"
	"github.com/mrchypark/elysdui/sdui"
	ui "github.com/mrchypark/elysdui/ui/gohtmx"
	"html/template"
	"sort"
	"strings"
	"sync"
	"text/template/parse"
)

// Definition binds a semantic contract to one reviewed HTML renderer. These
// trusted host selectors can never be supplied by a screen document.
type Definition struct {
	Name         string                    `json:"name"`
	Template     string                    `json:"template,omitempty"`
	Chapter      string                    `json:"chapter,omitempty"`
	Component    string                    `json:"component,omitempty"`
	Family       string                    `json:"family,omitempty"`
	Container    ContainerKind             `json:"container,omitempty"`
	Properties   map[string]Property       `json:"properties,omitempty"`
	Events       []string                  `json:"events,omitempty"`
	Assets       []string                  `json:"assets,omitempty"`
	ContainsForm bool                      `json:"containsForm,omitempty"`
	Slots        map[string]SlotDefinition `json:"slots,omitempty"`
	// SandboxHTML grants the reviewed, fixed sandbox="" iframe srcdoc sink of
	// misc/WebView and misc/IframeEmbed. It never marks input as trusted HTML.
	SandboxHTML bool `json:"sandboxHTML,omitempty"`
}

type Registry struct {
	mu          sync.RWMutex
	templates   *template.Template
	definitions map[string]Definition
	core        *sdui.Registry
	urlPolicy   URLPolicy
	locale      string
}
type RegistryOption func(*Registry)

func WithURLPolicy(policy URLPolicy) RegistryOption {
	return func(r *Registry) { r.urlPolicy = policy }
}

// WithLocale configures the document language (<html lang>) for compiled plans
// and localizes built-in ui/gohtmx templates (e.g. "ko", "zh") when used with
// DefaultRegistryWithOptions or CatalogueRegistry.
func WithLocale(locale string) RegistryOption {
	return func(r *Registry) { r.locale = strings.ReplaceAll(strings.TrimSpace(locale), "_", "-") }
}
func NewRegistry(tpl *template.Template, options ...RegistryOption) *Registry {
	r := &Registry{templates: tpl, definitions: map[string]Definition{}}
	for _, option := range options {
		if option != nil {
			option(r)
		}
	}
	r.core = sdui.NewRegistry(sdui.WithURLPolicy(r.urlPolicy))
	return r
}

var knownFamilies = map[string]bool{"foundation": true, "interaction": true, "data": true, "workspace": true, "communication": true, "native": true, "forms": true}

func resolveComponent(d Definition) (bool, error) {
	if d.Component == "" {
		return false, nil
	}
	component, err := ui.ResolveComponent(d.Chapter, d.Component)
	return component.Chapter == "devtools", err
}
func withSemantic(d Definition, core sdui.Definition) Definition {
	properties := map[string]Property{}
	for key, p := range core.Properties {
		properties[key] = rendererProperty(d.Properties[key], p, key)
	}
	d.Properties = properties
	d.Events = core.Events
	slots := map[string]SlotDefinition{}
	for key, s := range core.Slots {
		target := d.Slots[key].Target
		if target == "" {
			target = key
		}
		slots[key] = SlotDefinition{Target: target, Required: s.Required, AllowedTypes: s.AllowedTypes, MaxNodes: s.MaxNodes}
	}
	d.Slots = slots
	d.Assets = append([]string(nil), d.Assets...)
	return d
}

// Register validates renderer selection and the entire semantic contract, then
// publishes a copied definition atomically. Existing plans retain their snapshot.
func (r *Registry) Register(d Definition) error {
	if r == nil || r.templates == nil {
		return fmt.Errorf("sdui: registry requires templates")
	}
	r.mu.Lock()
	defer r.mu.Unlock()
	stage := r.core.Clone(sdui.WithURLPolicy(r.urlPolicy))
	rendered, err := registerInto(r.templates, r.urlPolicy, stage, d)
	if err != nil {
		return err
	}
	r.core = stage
	r.definitions[d.Name] = rendered
	return nil
}

func registerInto(templates *template.Template, urlPolicy URLPolicy, stage *sdui.Registry, d Definition) (Definition, error) {
	renderers := 0
	if d.Template != "" {
		renderers++
	}
	if d.Component != "" {
		renderers++
	}
	if renderers > 1 {
		return Definition{}, fmt.Errorf("sdui: definition %q must select at most one renderer", d.Name)
	}
	if d.Container != "" && d.Container != Stack && renderers > 0 {
		return Definition{}, fmt.Errorf("sdui: definition %q cannot combine container %q with a renderer", d.Name, d.Container)
	}
	if renderers == 0 && d.Container == "" {
		return Definition{}, fmt.Errorf("sdui: definition %q requires a renderer or container", d.Name)
	}
	for key, p := range d.Properties {
		target := p.Target
		if target == "" {
			target = key
		}
		if target == nodeContentProp {
			return Definition{}, fmt.Errorf("sdui: definition %q uses reserved property target %q", d.Name, nodeContentProp)
		}
	}
	for key, slot := range d.Slots {
		target := slot.Target
		if target == "" {
			target = key
		}
		if target == nodeContentProp {
			return Definition{}, fmt.Errorf("sdui: definition %q uses reserved slot target %q", d.Name, nodeContentProp)
		}
	}
	if d.Template != "" && templates.Lookup(d.Template) == nil {
		return Definition{}, fmt.Errorf("sdui: unknown template %q", d.Template)
	}
	if d.Container == Stack && (d.Template != "" || d.Component != "") {
		templateName := d.Template
		if d.Component != "" {
			component, err := ui.ResolveComponent(d.Chapter, d.Component)
			if err != nil {
				return Definition{}, fmt.Errorf("sdui: %w", err)
			}
			templateName = component.Template
		}
		if templateName == "" || !templateProvidesNodeContent(templates, templateName) {
			return Definition{}, fmt.Errorf("sdui: definition %q is a composition container but its renderer has no child slot", d.Name)
		}
	}
	if d.Component != "" {
		component, err := ui.ResolveComponent(d.Chapter, d.Component)
		if err != nil {
			return Definition{}, fmt.Errorf("sdui: %w", err)
		}
		if d.Family != "" && d.Family != component.Family {
			return Definition{}, fmt.Errorf("sdui: component family mismatch")
		}
		d.Family = component.Family
	}
	if d.Family != "" && !knownFamilies[d.Family] {
		return Definition{}, fmt.Errorf("sdui: unknown asset family %q", d.Family)
	}
	if d.SandboxHTML {
		component, err := ui.ResolveComponent(d.Chapter, d.Component)
		if err != nil || component.Chapter != "misc" || (component.Name != "WebView" && component.Name != "IframeEmbed") {
			return Definition{}, fmt.Errorf("sdui: sandbox-html requires a reviewed sandboxed document component")
		}
	}
	seenAssets := map[string]bool{}
	for _, asset := range d.Assets {
		if asset != "map" || seenAssets[asset] {
			return Definition{}, fmt.Errorf("sdui: unsupported or duplicate asset %q", asset)
		}
		seenAssets[asset] = true
	}
	semantic, err := semanticDefinition(d, false)
	if err != nil {
		return Definition{}, err
	}
	targets, err := semanticDefinition(d, true)
	if err != nil {
		return Definition{}, err
	}
	formats := formatsForDefinition(d)
	if err := sdui.ValidateDefinitionWithFormats(targets, urlPolicy, formats); err != nil {
		return Definition{}, err
	}
	// Validate defaults and copy all metadata before mutating the live registry.
	if err := stage.RegisterWithFormats(semantic, formats); err != nil {
		return Definition{}, err
	}
	core, _ := stage.Definition(d.Name)
	rendered := withSemantic(d, core)
	for _, p := range rendered.Properties {
		if p.Default != nil {
			if _, err := remapValue(p, p.Default); err != nil {
				return Definition{}, err
			}
		}
	}
	return rendered, nil
}

func templateProvidesNodeContent(templates *template.Template, root string) bool {
	seen := map[string]bool{}
	var walkTemplate func(string) bool
	var walkNode func(parse.Node) bool
	walkPipe := func(pipe *parse.PipeNode) bool {
		if pipe == nil {
			return false
		}
		for _, command := range pipe.Cmds {
			if len(command.Args) < 3 {
				continue
			}
			name, nameOK := command.Args[0].(*parse.IdentifierNode)
			value, valueOK := command.Args[2].(*parse.StringNode)
			if nameOK && valueOK && name.Ident == "slot" && value.Text == nodeContentProp {
				return true
			}
		}
		return false
	}
	walkNode = func(node parse.Node) bool {
		if node == nil {
			return false
		}
		switch value := node.(type) {
		case *parse.ListNode:
			if value == nil {
				return false
			}
			for _, child := range value.Nodes {
				if walkNode(child) {
					return true
				}
			}
		case *parse.ActionNode:
			return walkPipe(value.Pipe)
		case *parse.IfNode:
			return walkPipe(value.Pipe) || walkNode(value.List) || walkNode(value.ElseList)
		case *parse.RangeNode:
			return walkPipe(value.Pipe) || walkNode(value.List) || walkNode(value.ElseList)
		case *parse.WithNode:
			return walkPipe(value.Pipe) || walkNode(value.List) || walkNode(value.ElseList)
		case *parse.TemplateNode:
			return walkTemplate(value.Name)
		}
		return false
	}
	walkTemplate = func(name string) bool {
		if seen[name] {
			return false
		}
		seen[name] = true
		tpl := templates.Lookup(name)
		if tpl == nil || tpl.Tree == nil {
			return false
		}
		return walkNode(tpl.Tree.Root)
	}
	return walkTemplate(root)
}

func (r *Registry) Definitions() []Definition {
	if r == nil {
		return nil
	}
	r.mu.RLock()
	defer r.mu.RUnlock()
	result := make([]Definition, 0, len(r.definitions))
	for _, core := range r.core.Definitions() {
		result = append(result, withSemantic(r.definitions[core.Name], core))
	}
	return result
}

var defaultParamFormats = formatsForDefinition(Definition{})

// Compile validates all semantic branches and snapshots the matching renderers.
func Compile(screen Screen, r *Registry) (*Plan, error) {
	if r == nil || r.templates == nil {
		return nil, fmt.Errorf("sdui: registry requires templates")
	}
	r.mu.RLock()
	defer r.mu.RUnlock()
	count := 0
	var check func(Node, int) error
	check = func(node Node, depth int) error {
		count++
		if depth > MaxDepth || count > MaxNodes*3 {
			return fmt.Errorf("sdui: screen source exceeds complexity limit")
		}
		if d, ok := r.definitions[node.Type]; ok {
			for name, value := range node.Props {
				if p, ok := d.Properties[name]; ok {
					if err := checkTargetKeys(p, value, 1); err != nil {
						return err
					}
				}
			}
		}
		for _, child := range node.Children {
			if err := check(child, depth+1); err != nil {
				return err
			}
		}
		for _, children := range node.Slots {
			for _, child := range children {
				if err := check(child, depth+1); err != nil {
					return err
				}
			}
		}
		return nil
	}
	if err := check(screen.Root, 1); err != nil {
		return nil, err
	}
	for _, definition := range screen.Templates {
		if err := check(definition.Root, 1); err != nil {
			return nil, err
		}
	}
	// Parameter schemas may use ordinary renderer data formats, never the
	// per-component sandbox or inert-document capabilities.
	core, err := sdui.Compile(screen, r.core.Clone(sdui.WithFormats(defaultParamFormats)))
	if err != nil {
		return nil, err
	}
	p := &Plan{core: core, templates: r.templates, definitions: map[string]Definition{}, locale: r.locale}
	families, assets := map[string]bool{}, map[string]bool{}
	for _, definition := range core.Definitions() {
		d := withSemantic(r.definitions[definition.Name], definition)
		p.definitions[d.Name] = d
		if d.Family != "" {
			families[d.Family] = true
		}
		for _, asset := range d.Assets {
			assets[asset] = true
		}
	}
	for family := range families {
		p.families = append(p.families, family)
	}
	sort.Strings(p.families)
	for asset := range assets {
		p.assets = append(p.assets, asset)
	}
	sort.Strings(p.assets)
	return p, nil
}

// DefaultRegistry is a small safe surface, not an implicit catalogue import.
func DefaultRegistry() (*Registry, error) {
	return DefaultRegistryWithOptions()
}

// DefaultRegistryWithOptions returns the default safe SDUI registry configured
// with RegistryOption values such as WithLocale and WithURLPolicy.
func DefaultRegistryWithOptions(options ...RegistryOption) (*Registry, error) {
	r := &Registry{definitions: map[string]Definition{}}
	for _, option := range options {
		if option != nil {
			option(r)
		}
	}
	var (
		tpl *template.Template
		err error
	)
	if r.locale != "" {
		tpl, err = ui.NewTemplatesForLocale(r.locale)
	} else {
		tpl, err = ui.NewTemplates()
	}
	if err != nil {
		return nil, err
	}
	tpl, err = tpl.Parse(`{{define "sdui-text"}}<p>{{.Text}}</p>{{end}}{{define "sdui-input"}}{{if and .VisibleLabel .AriaLabel (ne .Type "hidden")}}<div class="ui-field" data-slot="field">{{template "field-label" (dict "Label" .AriaLabel "For" .ID "Required" .Required "HideOptional" true)}}{{if .ID}}{{template "input" (withProps . "AriaLabel" "")}}{{else}}{{template "input" .}}{{end}}</div>{{else}}{{template "input" .}}{{end}}{{end}}`)
	if err != nil {
		return nil, err
	}
	r.templates = tpl
	r.core = sdui.NewRegistry(sdui.WithURLPolicy(r.urlPolicy))
	str := func(target string, required bool) Property {
		return Property{Type: String, Target: target, Required: required}
	}
	boolean := func(target string) Property { return Property{Type: Boolean, Target: target, Default: false} }
	booleanDefaultTrue := func(target string) Property { return Property{Type: Boolean, Target: target, Default: true} }
	enum := func(target, def string, values ...string) Property {
		return Property{Type: String, Target: target, Default: def, Enum: values}
	}
	// Options use the same reviewed HTML template targets; native projection
	// restores lower-camel wire names after normalization.
	selectionOptions := Property{Type: Array, Target: "Options", Required: true, MaxItems: 64,
		Items: &Property{Type: Object, Properties: map[string]Property{
			"value": str("Value", true), "label": str("Label", true),
		}}}
	definitions := []Definition{
		{Name: "stack", Container: Stack, Properties: map[string]Property{"gap": enum("Gap", "md", "none", "xs", "sm", "md", "lg"), "direction": enum("Direction", "column", "column", "row"), "align": enum("Align", "stretch", "start", "center", "end", "stretch")}},
		{Name: "region", Container: Region, Properties: map[string]Property{"label": str("Label", false)}},
		{Name: "form", Container: Form, Events: []string{"submit"}, Properties: map[string]Property{"label": str("Label", false)}},
		{Name: "text", Template: "sdui-text", Properties: map[string]Property{"text": str("Text", true)}},
		{Name: "notice", Template: "alert", Properties: map[string]Property{"text": str("Content", true), "title": str("Title", false), "urgent": boolean("Urgent")}},
		{Name: "input", Template: "sdui-input", Events: []string{"change"}, Properties: map[string]Property{"name": str("Name", true), "value": str("Value", false), "label": str("AriaLabel", true), "visibleLabel": booleanDefaultTrue("VisibleLabel"), "placeholder": str("Placeholder", false), "type": enum("Type", "text", "text", "email", "search", "tel", "number", "password", "date", "file", "hidden"), "required": boolean("Required"), "disabled": boolean("Disabled"), "readonly": boolean("Readonly"), "multiple": boolean("Multiple")}},
		{Name: "button", Template: "button", Events: []string{"click"}, Properties: map[string]Property{"label": str("Label", true), "type": enum("Type", "button", "button", "submit", "reset"), "variant": enum("Variant", "default", "default", "primary", "secondary", "outline", "ghost", "destructive"), "size": enum("Size", "default", "default", "xs", "sm", "lg"), "name": str("Name", false), "value": str("Value", false), "disabled": boolean("Disabled")}},
		{Name: "checkbox", Template: "checkbox", Events: []string{"change"}, Properties: map[string]Property{"name": str("Name", true), "label": str("AriaLabel", true), "value": str("Value", false), "checked": boolean("Checked"), "disabled": boolean("Disabled")}},
		{Name: "select", Template: "select", Events: []string{"change"}, Properties: map[string]Property{"name": str("Name", true), "label": str("AriaLabel", true), "value": str("Value", false), "disabled": boolean("Disabled"), "options": selectionOptions}},
		{Name: "switch", Chapter: "forms", Component: "Switch", Events: []string{"change", "ely:change"}, Properties: map[string]Property{"label": str("Label", true), "name": str("Name", true), "value": str("Value", false), "checked": boolean("Checked"), "disabled": boolean("Disabled")}},
	}
	for _, definition := range definitions {
		if err := r.Register(definition); err != nil {
			return nil, err
		}
	}
	return r, nil
}
