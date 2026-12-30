package ui

import (
	"fmt"
	"io/fs"
	"path"
	"reflect"
	"sort"
	"strconv"
	"strings"
	"sync"
)

// FieldSpec describes an exported field of a typed Go builder Args struct.
type FieldSpec struct {
	Name string `json:"name"`
	Type string `json:"type"`
}

// TemplateSpec describes a public Go/HTMX template in ui/gohtmx.
type TemplateSpec struct {
	Name        string      `json:"name"`
	Category    string      `json:"category"`
	File        string      `json:"file"`
	Summary     string      `json:"summary"`
	BuilderType string      `json:"builderType,omitempty"`
	Fields      []FieldSpec `json:"fields,omitempty"`
	Assets      string      `json:"assets"`
	CSSFiles    []string    `json:"cssFiles,omitempty"`
	JSFiles     []string    `json:"jsFiles,omitempty"`
	Aliases     []string    `json:"aliases,omitempty"`
}

// PageRecipe describes a ready-to-use multi-component Go/HTMX page template.
type PageRecipe struct {
	Name       string   `json:"name"`
	Title      string   `json:"title"`
	Summary    string   `json:"summary"`
	Components []string `json:"components"`
	Assets     []string `json:"assets"`
	Template   string   `json:"template"`
}

type builderEntry struct {
	typ     reflect.Type
	summary string
	aliases []string
}

var templateBuilderRegistry = map[string]builderEntry{
	"badge":                 {reflect.TypeOf(BadgeArgs{}), "Inline status or category pill badge.", nil},
	"button":                {reflect.TypeOf(ButtonArgs{}), "Action button or styled link supporting variants, sizes, and HTMX attributes.", nil},
	"checkbox":              {reflect.TypeOf(CheckboxArgs{}), "Boolean checkbox control.", nil},
	"field":                 {reflect.TypeOf(FieldArgs{}), "Form field wrapper with label, description, control slot, and validation error.", nil},
	"field-label":           {reflect.TypeOf(FieldLabelArgs{}), "Form field label with optional required/optional badge.", nil},
	"field-description":     {reflect.TypeOf(FieldDescriptionArgs{}), "Muted helper text beneath a form control.", nil},
	"datalist":              {reflect.TypeOf(DatalistArgs{}), "Native HTML datalist options for autocomplete inputs.", nil},
	"input":                 {reflect.TypeOf(InputArgs{}), "Single-line text, search, email, number, date, or file input.", nil},
	"kbd":                   {reflect.TypeOf(KbdArgs{}), "Keyboard key cap indicator.", nil},
	"kbd-group":             {reflect.TypeOf(KbdGroupArgs{}), "Grouped keyboard shortcut sequence.", nil},
	"progress":              {reflect.TypeOf(ProgressArgs{}), "Native progress bar for determinate or indeterminate tasks.", nil},
	"radio-group":           {reflect.TypeOf(RadioGroupArgs{}), "Native radio button group with default, segmented, or card variants.", nil},
	"select":                {reflect.TypeOf(SelectArgs{}), "Native select dropdown with Ely styling and single chevron.", nil},
	"separator":             {reflect.TypeOf(SeparatorArgs{}), "Horizontal or vertical visual divider.", nil},
	"slider":                {reflect.TypeOf(SliderArgs{}), "Range slider input control.", nil},
	"switch":                {reflect.TypeOf(SwitchArgs{}), "Toggle switch control.", nil},
	"textarea":              {reflect.TypeOf(TextareaArgs{}), "Multi-line text input.", nil},
	"clearable-input":       {reflect.TypeOf(ClearableInputArgs{}), "Text input with inline clear button.", nil},
	"password-input":        {reflect.TypeOf(PasswordInputArgs{}), "Password input with show/hide toggle.", nil},
	"pin-input":             {reflect.TypeOf(PinInputArgs{}), "Segmented OTP / PIN code input.", nil},
	"tag-input":             {reflect.TypeOf(TagInputArgs{}), "Interactive token/tag list input.", nil},
	"key-value-input":       {reflect.TypeOf(KeyValueInputArgs{}), "Dynamic key/value pair editor.", nil},
	"file-dropzone":         {reflect.TypeOf(FileDropzoneArgs{}), "File picker with drag-and-drop dropzone mode.", nil},
	"date-picker":           {reflect.TypeOf(DatePickerArgs{}), "Date selection input wrapper.", nil},
	"color-picker":          {reflect.TypeOf(ColorPickerArgs{}), "Native color input wrapper.", nil},
	"hotkey-input":          {reflect.TypeOf(HotkeyInputArgs{}), "Keyboard shortcut capture input.", nil},
	"signature-pad":         {reflect.TypeOf(SignaturePadArgs{}), "Canvas signature capture with typed fallback.", nil},
	"combobox":              {reflect.TypeOf(ComboboxArgs{}), "Searchable combobox with listbox and noscript select fallback.", nil},
	"multi-select":          {reflect.TypeOf(MultiSelectArgs{}), "Multi-choice checkbox group control.", nil},
	"selectable-list":       {reflect.TypeOf(SelectableListArgs{}), "Multi-row selectable list control.", nil},
	"dialog":                {reflect.TypeOf(DialogArgs{}), "Native modal <dialog> with optional title, body, and footer.", nil},
	"alert-dialog":          {reflect.TypeOf(AlertDialogArgs{}), "Destructive or high-impact confirmation <dialog role=alertdialog>.", nil},
	"input-group":           {reflect.TypeOf(InputGroupArgs{}), "Input/select wrapper with leading/trailing text or button addons.", nil},
	"segmented-control":     {reflect.TypeOf(SegmentedControlArgs{}), "Zero-JS segmented single-choice radio control.", nil},
	"selectable-card":       {reflect.TypeOf(SelectableCardArgs{}), "Single selectable radio or checkbox option card.", nil},
	"selectable-card-group": {reflect.TypeOf(SelectableCardGroupArgs{}), "Responsive grid of selectable radio or checkbox cards.", nil},
	"spinner":               {reflect.TypeOf(SpinnerArgs{}), "Accessible CSS loading spinner compatible with htmx-indicator.", nil},
	"tabs":                  {reflect.TypeOf(TabsArgs{}), "Tab strip supporting panel switching, links, pills, and segmented variants.", nil},
	"popover":               {reflect.TypeOf(PopoverArgs{}), "Native Popover API trigger and anchored panel.", nil},
	"chip":                  {reflect.TypeOf(ChipArgs{}), "Toggleable, linkable, or dismissible filter chip.", nil},
	"chip-group":            {reflect.TypeOf(ChipGroupArgs{}), "Row of chips with optional leading label and empty state.", []string{"pin-bar"}},
	"skeleton":              {reflect.TypeOf(SkeletonArgs{}), "Loading skeleton placeholder block or multi-line stack.", nil},
	"card":                  {reflect.TypeOf(CardArgs{}), "Surface container card supporting article, section, link, and heading slots.", nil},
	"stack":                 {reflect.TypeOf(StackArgs{}), "Vertical or horizontal flex stack with standard gap.", nil},
	"grid":                  {reflect.TypeOf(GridArgs{}), "Responsive 2-column CSS grid collapsing to 1 column on mobile.", nil},
	"code-block":            {reflect.TypeOf(CodeBlockArgs{}), "Scrollable monospaced code block region.", nil},
	"avatar":                {reflect.TypeOf(AvatarArgs{}), "Circular user image or initials avatar.", nil},
	"avatar-group":          {reflect.TypeOf(AvatarGroupArgs{}), "Overlapping stack of avatars with automatic +N overflow indicator.", nil},
	"status-dot":            {reflect.TypeOf(StatusDotArgs{}), "Presence or health status dot with optional label and reduced-motion pulse.", nil},
	"alert":                 {reflect.TypeOf(AlertArgs{}), "Contextual status or urgent alert box.", nil},
	"banner":                {reflect.TypeOf(BannerArgs{}), "Full-width inline/top chrome announcement or warning bar with optional actions and dismiss button.", nil},
	"button-group":          {reflect.TypeOf(ButtonGroupArgs{}), "Cluster of related buttons with optional attached borders and vertical orientation.", nil},
	"empty-state":           {reflect.TypeOf(EmptyStateArgs{}), "Centered empty state callout with title, description, and CTA slot.", nil},
	"accordion":             {reflect.TypeOf(AccordionArgs{}), "Stacked native <details>/<summary> disclosure cards.", nil},
	"breadcrumb":            {reflect.TypeOf(BreadcrumbArgs{}), "Hierarchical breadcrumb navigation trail.", nil},
	"timeline":              {reflect.TypeOf(TimelineArgs{}), "Chronological timeline with optional status markers and cards.", nil},
	"menu":                  {reflect.TypeOf(MenuArgs{}), "Popover action menu supporting buttons, links, and POST forms.", nil},
	"table":                 {reflect.TypeOf(TableArgs{}), "Data table with compact density, expandable subrows, and ghost-diff highlight states.", nil},
	"data-table":            {reflect.TypeOf(DataTableArgs{}), "Interactive client-sortable, filterable, column-toggleable data table.", nil},
	"chart":                 {reflect.TypeOf(ChartArgs{}), "Lightweight inline SVG bar or line chart.", nil},
	"calendar":              {reflect.TypeOf(CalendarArgs{}), "Interactive month calendar synced with a native date input.", nil},
	"app-shell":             {reflect.TypeOf(AppShellArgs{}), "Application layout shell with header, resizable sidebar, main, inspector, and footer.", nil},
	"app-toolbar":           {reflect.TypeOf(AppToolbarArgs{}), "Top application toolbar with leading, modes, center, and trailing slots.", nil},
	"app-sidebar":           {reflect.TypeOf(AppSidebarArgs{}), "Structured sidebar navigation container with header, scrollable body, and footer.", nil},
	"app-inspector":         {reflect.TypeOf(AppInspectorArgs{}), "Right-hand detail inspector panel with optional tabs and close button.", nil},
	"drawer":                {reflect.TypeOf(DrawerArgs{}), "Slide-over or bottom sheet drawer (side=right|left|bottom, overlay|inline, HTMX lazy load).", nil},
	"toast":                 {reflect.TypeOf(ToastArgs{}), "Transient notification toast with tone, auto-dismiss duration, and close button.", nil},
	"toast-stack":           {reflect.TypeOf(ToastStackArgs{}), "Fixed viewport stack container for toasts.", nil},
	"pagination":            {reflect.TypeOf(PaginationArgs{}), "Page navigation bar with summary, previous/next, and numbered page buttons.", []string{"pager"}},
	"stepper":               {reflect.TypeOf(StepperArgs{}), "Horizontal or vertical multi-step progress indicator.", nil},
	"diff-row":              {reflect.TypeOf(DiffRowArgs{}), "Single field before/after diff row with optional exclusion checkbox.", nil},
	"diff":                  {reflect.TypeOf(DiffArgs{}), "Structured proposal/change diff card.", nil},
	"stat-card":             {reflect.TypeOf(StatCardArgs{}), "KPI metric card with value, delta, tone, and compact pill variant.", []string{"kpi-card"}},
	"description-list":      {reflect.TypeOf(DescriptionListArgs{}), "Key/value metadata grid with tabular numbers and inline layout options.", []string{"dl"}},
	"action-bar":            {reflect.TypeOf(ActionBarArgs{}), "Sticky footer action bar with leading slot, summary, and trailing actions.", []string{"sticky-footer"}},
	"nav-tree":              {reflect.TypeOf(NavTreeArgs{}), "Grouped collapsible sidebar navigation tree with optional 1-level nested subgroups, header action slots, and active state tokens.", []string{"sidebar-tree"}},
	"workbench":             {reflect.TypeOf(WorkbenchArgs{}), "Three-column list/stage/inspector workbench layout.", []string{"studio-layout"}},
	"graph":                 {reflect.TypeOf(GraphArgs{}), "Interactive SVG node-and-edge graph.", []string{"node-graph"}},
	"page-container":        {reflect.TypeOf(PageContainerArgs{}), "Centered page content wrapper supporting narrow (840px), standard (1080px), and wide (100%) widths.", nil},
	"page-header":           {reflect.TypeOf(PageHeaderArgs{}), "Page title header with badge, metadata, actions, and bottom tabs.", nil},
	"filter-bar":            {reflect.TypeOf(FilterBarArgs{}), "Search/filter toolbar rendering a <form> or <div> with responsive mobile stacking.", nil},
	"form-grid":             {reflect.TypeOf(FormGridArgs{}), "1- or 2-column responsive form layout supporting stacked and inline-label modes.", nil},
}

var internalHelperTemplates = map[string]bool{
	"card-inner":         true,
	"data-table-toolbar": true,
	"data-table-cell":    true,
	"nav-tree-item":      true,
	"nav-tree-subgroup":  true,
}

func structFields(t reflect.Type) []FieldSpec {
	if t == nil || t.Kind() != reflect.Struct {
		return nil
	}
	out := make([]FieldSpec, 0, t.NumField())
	for i := 0; i < t.NumField(); i++ {
		f := t.Field(i)
		if !f.IsExported() {
			continue
		}
		out = append(out, FieldSpec{Name: f.Name, Type: f.Type.String()})
	}
	return out
}

func categoryAndAssets(file string) (category, assets string, css, js []string) {
	base := path.Base(file)
	switch {
	case strings.HasPrefix(base, "shadcn-"):
		return "shadcn", "ui-component-assets", []string{"app.css", "ely-controls.css"}, []string{"ely-controls.js"}
	case base == "ely-controls.html":
		return "controls", "ui-component-assets", []string{"app.css", "ely-controls.css"}, []string{"ely-controls.js"}
	case base == "ely-patterns.html":
		return "patterns", "ui-component-assets", []string{"app.css", "ely-controls.css", "ely-patterns.css"}, []string{"ely-controls.js", "ely-patterns.js"}
	case base == "ely-map.html":
		return "map", "ui-map-assets", []string{"ely-map.css"}, []string{"ely-map.js"}
	default:
		return "advanced", "ui-advanced-family-assets", []string{"ely-api.css"}, []string{"ely-api.js"}
	}
}

var nonComponentTemplateFiles = map[string]bool{
	"ui.html":              true,
	"ui-client.html":       true,
	"ui-chart-assets.html": true,
}

var cachedTemplateSpecs = sync.OnceValues(loadTemplateSpecs)

// TemplateSpecs discovers all public Go/HTMX UI component templates from
// embedded ui.Files and enriches them with reflection-derived builder fields.
func TemplateSpecs() ([]TemplateSpec, error) {
	specs, err := cachedTemplateSpecs()
	if err != nil {
		return nil, err
	}
	out := make([]TemplateSpec, len(specs))
	copy(out, specs)
	return out, nil
}

func loadTemplateSpecs() ([]TemplateSpec, error) {
	entries, err := fs.ReadDir(Files, "templates")
	if err != nil {
		return nil, err
	}
	aliasTargets := map[string]string{}
	for name, entry := range templateBuilderRegistry {
		for _, alias := range entry.aliases {
			aliasTargets[alias] = name
		}
	}

	var specs []TemplateSpec
	seen := map[string]bool{}
	for _, entry := range entries {
		if entry.IsDir() || !strings.HasSuffix(entry.Name(), ".html") {
			continue
		}
		// Keep first-class shadcn/controls/patterns/map templates in TemplateSpecs;
		// advanced family recipes live in Catalogue(), and asset/branding partials are omitted.
		if strings.HasPrefix(entry.Name(), "ely-api") || nonComponentTemplateFiles[entry.Name()] {
			continue
		}
		rel := "templates/" + entry.Name()
		raw, err := Files.ReadFile(rel)
		if err != nil {
			return nil, err
		}
		names := listDefineNames(string(raw))
		cat, assets, css, js := categoryAndAssets(rel)
		for _, name := range names {
			if internalHelperTemplates[name] || seen[name] {
				continue
			}
			seen[name] = true
			spec := TemplateSpec{
				Name:     name,
				Category: cat,
				File:     rel,
				Assets:   assets,
				CSSFiles: css,
				JSFiles:  js,
			}
			if b, ok := templateBuilderRegistry[name]; ok {
				spec.Summary = b.summary
				spec.Aliases = b.aliases
				if b.typ != nil {
					spec.BuilderType = "ui." + b.typ.Name()
					spec.Fields = structFields(b.typ)
				}
			} else if target, ok := aliasTargets[name]; ok {
				if b, ok2 := templateBuilderRegistry[target]; ok2 {
					spec.Summary = fmt.Sprintf("Alias for %q. %s", target, b.summary)
					if b.typ != nil {
						spec.BuilderType = "ui." + b.typ.Name()
						spec.Fields = structFields(b.typ)
					}
				}
			} else {
				spec.Summary = fmt.Sprintf("Embedded %s template %q.", cat, name)
			}
			specs = append(specs, spec)
		}
	}
	sort.Slice(specs, func(i, j int) bool {
		if specs[i].Category != specs[j].Category {
			return specs[i].Category < specs[j].Category
		}
		return specs[i].Name < specs[j].Name
	})
	return specs, nil
}

// LookupTemplateSpec returns the TemplateSpec for a public template name.
func LookupTemplateSpec(name string) (TemplateSpec, bool, error) {
	specs, err := TemplateSpecs()
	if err != nil {
		return TemplateSpec{}, false, err
	}
	want := strings.TrimSpace(name)
	for _, s := range specs {
		if s.Name == want {
			return s, true, nil
		}
	}
	return TemplateSpec{}, false, nil
}

// ExtractTemplateSource returns the exact verbatim {{define "<name>"}}...{{end}}
// block and its source file path from embedded ui.Files.
func ExtractTemplateSource(name string) (source string, file string, err error) {
	want := strings.TrimSpace(name)
	if want == "" || strings.ContainsAny(want, "/\\") || strings.Contains(want, "..") {
		return "", "", fmt.Errorf("invalid template name %q", name)
	}
	entries, err := fs.ReadDir(Files, "templates")
	if err != nil {
		return "", "", err
	}
	for _, entry := range entries {
		if entry.IsDir() || !strings.HasSuffix(entry.Name(), ".html") {
			continue
		}
		rel := "templates/" + entry.Name()
		raw, err := Files.ReadFile(rel)
		if err != nil {
			return "", "", err
		}
		if block, ok := extractDefineBlock(string(raw), want); ok {
			return block, rel, nil
		}
	}
	return "", "", fmt.Errorf("template %q not found", name)
}

type templateAction struct {
	start int
	end   int
	body  string
}

func scanTemplateActions(src string) []templateAction {
	var actions []templateAction
	i := 0
	for i < len(src) {
		idx := strings.Index(src[i:], "{{")
		if idx < 0 {
			break
		}
		start := i + idx
		pos := start + 2
		if pos < len(src) && src[pos] == '-' {
			pos++
		}
		// Skip whitespace before checking for comment.
		ws := pos
		for ws < len(src) && (src[ws] == ' ' || src[ws] == '\t' || src[ws] == '\r' || src[ws] == '\n') {
			ws++
		}
		if strings.HasPrefix(src[ws:], "/*") {
			endComment := strings.Index(src[ws+2:], "*/")
			if endComment < 0 {
				break
			}
			afterComment := ws + 2 + endComment + 2
			closeIdx := strings.Index(src[afterComment:], "}}")
			if closeIdx < 0 {
				break
			}
			i = afterComment + closeIdx + 2
			continue
		}
		// Scan until matching }} outside quoted/raw string literals.
		var inQuote byte
		escaped := false
		end := -1
		for j := start + 2; j < len(src); j++ {
			ch := src[j]
			if inQuote != 0 {
				if (inQuote == '"' || inQuote == '\'') && escaped {
					escaped = false
					continue
				}
				if (inQuote == '"' || inQuote == '\'') && ch == '\\' {
					escaped = true
					continue
				}
				if ch == inQuote {
					inQuote = 0
				}
				continue
			}
			if ch == '"' || ch == '`' || ch == '\'' {
				inQuote = ch
				continue
			}
			if ch == '}' && j+1 < len(src) && src[j+1] == '}' {
				end = j + 2
				break
			}
		}
		if end < 0 {
			break
		}
		body := strings.TrimSpace(src[start+2 : end-2])
		body = strings.TrimPrefix(body, "-")
		body = strings.TrimSuffix(body, "-")
		body = strings.TrimSpace(body)
		actions = append(actions, templateAction{start: start, end: end, body: body})
		i = end
	}
	return actions
}

func actionKeyword(body string) string {
	end := 0
	for end < len(body) {
		ch := body[end]
		if (ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z') {
			end++
			continue
		}
		break
	}
	return body[:end]
}

func defineNameFromBody(body string) (string, bool) {
	if actionKeyword(body) != "define" {
		return "", false
	}
	rest := strings.TrimSpace(body[len("define"):])
	if len(rest) < 2 || (rest[0] != '"' && rest[0] != '`') {
		return "", false
	}
	name, err := strconv.Unquote(rest)
	if err != nil {
		return "", false
	}
	return name, true
}

func listDefineNames(src string) []string {
	var names []string
	for _, a := range scanTemplateActions(src) {
		if name, ok := defineNameFromBody(a.body); ok {
			names = append(names, name)
		}
	}
	return names
}

func extractDefineBlock(src, want string) (string, bool) {
	actions := scanTemplateActions(src)
	for idx, a := range actions {
		name, ok := defineNameFromBody(a.body)
		if !ok || name != want {
			continue
		}
		depth := 1
		for j := idx + 1; j < len(actions); j++ {
			switch actionKeyword(actions[j].body) {
			case "if", "range", "with", "block", "define":
				depth++
			case "end":
				depth--
				if depth == 0 {
					return src[a.start:actions[j].end], true
				}
			}
		}
	}
	return "", false
}

// PageRecipes returns curated, runnable Go/HTMX page templates built from
// first-class ui/gohtmx patterns and controls.
func PageRecipes() []PageRecipe {
	return []PageRecipe{
		{
			Name:       "table-filter",
			Title:      "Filterable Table + Detail Drawer",
			Summary:    "List page with page-header, filter-bar, ghost-capable table, pagination, and slide-over detail drawer.",
			Components: []string{"page-container", "page-header", "filter-bar", "table", "pagination", "drawer", "button", "input", "select", "badge"},
			Assets:     []string{"ui-component-assets"},
			Template: `{{define "page-table-filter"}}
<div class="ui-page" data-width="wide">
  {{template "page-header" (dict
    "Title" (or .Title "Items")
    "Badge" .Badge
    "Meta" .Meta
    "Actions" .HeaderActions
  )}}
  {{template "filter-bar" (dict
    "ID" "items-filter"
    "Action" (or .FilterAction "/items")
    "AriaLabel" "Filter items"
    "Body" .FilterControls
    "Actions" .FilterActions
  )}}
  {{template "table" (dict
    "ID" "items-table"
    "Caption" (or .Caption "Items")
    "Columns" .Columns
    "Rows" .Rows
  )}}
  {{if .Pagination}}{{template "pagination" .Pagination}}{{end}}
  {{template "drawer" (dict
    "ID" "item-detail-drawer"
    "Title" (or .DrawerTitle "Details")
    "Side" "right"
    "Body" .DrawerBody
  )}}
</div>
{{end}}`,
		},
		{
			Name:       "settings-sidebar",
			Title:      "Settings with Sidebar Navigation",
			Summary:    "AppShell with nav-tree sidebar, narrow page-container, 2-column form-grid, and sticky action-bar.",
			Components: []string{"app-shell", "app-sidebar", "nav-tree", "page-container", "page-header", "form-grid", "action-bar", "field", "input", "switch"},
			Assets:     []string{"ui-component-assets"},
			Template: `{{define "page-settings-sidebar"}}
<div class="ely-app-shell" data-ui-component="app-shell" data-has-sidebar="true">
  <aside class="ely-app-shell__sidebar" aria-label="Settings navigation">
    {{template "nav-tree" (dict "AriaLabel" "Settings sections" "Groups" .NavGroups "Items" .NavItems)}}
  </aside>
  <main class="ely-app-shell__main">
    <div class="ui-page" data-width="narrow">
      {{template "page-header" (dict "Title" (or .Title "Settings") "Meta" .Meta "Actions" .HeaderActions)}}
      <form method="post" action="{{or .Action "/settings"}}">
        {{template "form-grid" (dict "Columns" 2 "Layout" "stacked" "Body" .FormFields)}}
        {{template "action-bar" (dict "Summary" (or .Summary "Unsaved changes") "Actions" .FormActions)}}
      </form>
    </div>
  </main>
</div>
{{end}}`,
		},
		{
			Name:       "detail-page",
			Title:      "Entity Detail Page",
			Summary:    "Breadcrumb, page-header with badge and actions, description-list metadata, timeline, and destructive alert-dialog.",
			Components: []string{"page-container", "breadcrumb", "page-header", "description-list", "timeline", "alert-dialog", "badge", "button"},
			Assets:     []string{"ui-component-assets"},
			Template: `{{define "page-detail"}}
<div class="ui-page" data-width="standard">
  {{if .Breadcrumbs}}{{template "breadcrumb" (dict "Items" .Breadcrumbs)}}{{end}}
  {{template "page-header" (dict "Title" (or .Title "Record") "Badge" .Badge "Meta" .Meta "Actions" .Actions "Tabs" .Tabs)}}
  {{if .Metadata}}{{template "description-list" (dict "Columns" 2 "Items" .Metadata)}}{{end}}
  {{if .Activity}}{{template "timeline" (dict "Marker" true "Items" .Activity)}}{{end}}
  {{template "alert-dialog" (dict
    "ID" "delete-record-dialog"
    "Title" (or .DeleteTitle "Delete record?")
    "Description" (or .DeleteDescription "This action cannot be undone.")
    "ConfirmLabel" "Delete"
    "FormAction" .DeleteAction
  )}}
</div>
{{end}}`,
		},
		{
			Name:       "dashboard-scorecard",
			Title:      "KPI Scorecard Dashboard",
			Summary:    "Wide dashboard with optional announcement banner, stat-card KPI grid, and recent activity table.",
			Components: []string{"page-container", "banner", "page-header", "grid", "stat-card", "table"},
			Assets:     []string{"ui-component-assets"},
			Template: `{{define "page-dashboard-scorecard"}}
<div class="ui-page" data-width="wide">
  {{if .Banner}}{{template "banner" .Banner}}{{end}}
  {{template "page-header" (dict "Title" (or .Title "Overview") "Meta" .Meta "Actions" .Actions)}}
  <div class="ui-grid">
    {{range .Stats}}{{template "stat-card" .}}{{end}}
  </div>
  {{template "table" (dict "ID" "recent-activity" "Caption" (or .TableCaption "Recent Activity") "Columns" .Columns "Rows" .Rows)}}
</div>
{{end}}`,
		},
		{
			Name:       "login-card",
			Title:      "Centered Sign-In Card",
			Summary:    "Narrow auth page with card, email input, password-input, and full-width submit button.",
			Components: []string{"page-container", "card", "field", "input", "password-input", "button", "alert"},
			Assets:     []string{"ui-component-assets"},
			Template: `{{define "page-login-card"}}
<div class="ui-page" data-width="narrow">
  <article class="ui-card">
    <h1>{{or .Title "Sign in"}}</h1>
    {{if .Error}}{{template "alert" (dict "Tone" "error" "Urgent" true "Content" .Error)}}{{end}}
    <form method="post" action="{{or .Action "/login"}}" class="ui-stack">
      {{template "field" (dict "ID" "email-field" "For" "email" "Label" "Email" "Required" true "Body" .EmailInput)}}
      {{if not .EmailInput}}{{template "input" (dict "ID" "email" "Name" "email" "Type" "email" "Required" true "Placeholder" "you@example.com")}}{{end}}
      {{template "password-input" (dict "ID" "password" "Name" "password" "Label" "Password" "Required" true)}}
      {{template "button" (dict "Type" "submit" "Variant" "default" "Label" (or .SubmitLabel "Sign in"))}}
    </form>
  </article>
</div>
{{end}}`,
		},
		{
			Name:       "form-wizard",
			Title:      "Multi-Step Form Wizard",
			Summary:    "Narrow wizard flow combining stepper, selectable-card-group, form-grid, and sticky action-bar.",
			Components: []string{"page-container", "page-header", "stepper", "selectable-card-group", "form-grid", "action-bar"},
			Assets:     []string{"ui-component-assets"},
			Template: `{{define "page-form-wizard"}}
<div class="ui-page" data-width="narrow">
  {{template "page-header" (dict "Title" (or .Title "Setup Wizard") "Meta" .Meta)}}
  {{template "stepper" (dict "Steps" .Steps)}}
  <form method="post" action="{{or .Action "/wizard"}}" class="ui-stack">
    {{if .PlanOptions}}{{template "selectable-card-group" (dict "Name" "plan" "AriaLabel" "Select plan" "Columns" 2 "Options" .PlanOptions)}}{{end}}
    {{template "form-grid" (dict "Columns" 2 "Layout" "stacked" "Body" .StepFields)}}
    {{template "action-bar" (dict "Summary" .StepSummary "Actions" .StepActions)}}
  </form>
</div>
{{end}}`,
		},
		{
			Name:       "ai-chat",
			Title:      "AI Assistant / Messenger Shell",
			Summary:    "Communication family messenger shell (.ely-messenger-shell, .ely-chat-toolbar, .ely-chat-compose-dock) with spinner and status-dot.",
			Components: []string{"spinner", "status-dot", "button"},
			Assets:     []string{"ui-component-assets", "ui-advanced-family-assets:communication"},
			Template: `{{define "page-ai-chat"}}
<section data-ely-family="communication">
  <div class="ely-messenger-shell" data-layout="{{or .Layout "member"}}">
    {{if ne .Layout "guest"}}<aside class="ely-messenger-sidebar" aria-label="Conversations">{{.Sidebar}}</aside>{{end}}
    <div class="ely-messenger-main">
      <header class="ely-chat-toolbar">
        <div class="ui-stack ui-stack--row">
          <strong>{{or .ChannelTitle "Assistant"}}</strong>
          {{template "status-dot" (dict "Status" "online" "Label" "Ready")}}
        </div>
        {{.ToolbarActions}}
      </header>
      <div class="ely-chat-transcript" id="chat-messages">{{.Messages}}</div>
      <div class="ely-chat-compose-dock">
        <div class="ely-chat-typing">{{template "spinner" (dict "Class" "htmx-indicator" "Size" "sm" "Label" "Generating response...")}}</div>
        {{.Composer}}
      </div>
    </div>
  </div>
</section>
{{end}}`,
		},
		{
			Name:       "incident-console",
			Title:      "Incident & Proposal Review Console",
			Summary:    "Operations console with urgent banner, compact stat-cards, filter-bar, ghost-diff table, and bottom drawer.",
			Components: []string{"page-container", "banner", "page-header", "stat-card", "filter-bar", "table", "drawer", "status-dot"},
			Assets:     []string{"ui-component-assets"},
			Template: `{{define "page-incident-console"}}
<div class="ui-page" data-width="wide">
  {{if .IncidentBanner}}{{template "banner" .IncidentBanner}}{{end}}
  {{template "page-header" (dict "Title" (or .Title "Incident Console") "Badge" .Badge "Actions" .Actions)}}
  <div class="ui-stack ui-stack--row">
    {{range .Metrics}}{{template "stat-card" .}}{{end}}
  </div>
  {{template "filter-bar" (dict "ID" "incident-filters" "AriaLabel" "Filter incidents" "Body" .FilterControls "Actions" .FilterActions)}}
  {{template "table" (dict "ID" "incident-table" "Compact" true "GhostHighlight" .GhostHighlight "Columns" .Columns "Rows" .Rows)}}
  {{template "drawer" (dict "ID" "incident-sheet" "Title" "Runbook Inspector" "Side" "bottom" "Body" .SheetBody)}}
</div>
{{end}}`,
		},
	}
}

// LookupPageRecipe finds a curated page recipe by name.
func LookupPageRecipe(name string) (PageRecipe, bool) {
	want := strings.TrimSpace(name)
	for _, r := range PageRecipes() {
		if r.Name == want {
			return r, true
		}
	}
	return PageRecipe{}, false
}
