package ui

import "html/template"

// CommonProps are shared across typed Go component builders.
type CommonProps struct {
	ID        string
	Class     string
	TitleAttr string
	Hidden    bool
	Attrs     map[string]string
	Locale    string
	I18n      map[string]string
}

// ButtonArgs configures the "button" template with compile-time type safety.
type ButtonArgs struct {
	ID, Class, Label, Href, Target, Rel, Download string
	Body                                          template.HTML
	Variant, Size, Type                           string
	Title                                         string
	Hidden, Disabled, AriaDisabled                bool
	Pressed                                       *bool
	PressedMixed                                  bool
	AriaLabel, AriaLabelledby, AriaDescribedby    string
	AriaExpanded                                  *bool
	AriaHaspopup, AriaControls                    string
	Name, Value, Form, FormAction                 string
	FormEnctype, FormMethod, FormTarget           string
	FormNoValidate                                bool
	PopoverTarget, PopoverTargetAction            string
	Role, TabIndex                                string
	Attrs                                         map[string]string
}

// BadgeArgs configures the "badge" template.
type BadgeArgs struct {
	ID, Class, Text, Variant, Tag, Href, Target, Rel, Type string
	Dot, Hidden                                            bool
	Body                                                   template.HTML
	AriaLabel, AriaLabelledby                              string
	Attrs                                                  map[string]string
}

// CardArgs configures the "card" template.
type CardArgs struct {
	ID, Class, Tag, Href, Title, TitleTag, Description, Content string
	HeadingLevel                                                int
	Body                                                        template.HTML
	Attrs                                                       map[string]string
}

// DialogArgs configures the "dialog" template.
type DialogArgs struct {
	ID, Class, Label, Title, Placement, Size, CloseLabel, Content string
	Body, Footer                                                  template.HTML
	HideClose                                                     bool
	Attrs                                                         map[string]string
	Locale                                                        string
	I18n                                                          map[string]string
}

// DrawerArgs configures the "drawer" template.
type DrawerArgs struct {
	ID, Class, Label, Title, Side, Mode, Variant, Width, Size, CloseLabel, Content string
	LazyURL, CloseURL                                                              string
	Body, Header, HeaderActions, Actions, Footer                                   template.HTML
	Open, Floating                                                                 bool
	Attrs                                                                          map[string]string
	Locale                                                                         string
	I18n                                                                           map[string]string
}

// ToastArgs configures the "toast" template.
type ToastArgs struct {
	ID, Class, Title, Variant, Tone, CloseLabel, Content string
	Body                                                 template.HTML
	Urgent                                               bool
	Dismissible                                          *bool
	Duration                                             int
	Attrs                                                map[string]string
	Locale                                               string
	I18n                                                 map[string]string
}

// ToastStackArgs configures the "toast-stack" template.
type ToastStackArgs struct {
	ID, Class, Position, AriaLabel, Content string
	Body                                    template.HTML
	Items                                   []ToastArgs
	Attrs                                   map[string]string
}

// TableArgs configures the "table" template.
type TableArgs struct {
	ID, Class, WrapClass, Caption, EmptyLabel string
	Compact, GhostHighlight                   bool
	Columns                                   []TableColumn
	Rows                                      []TableRow
	Attrs                                     map[string]string
	Locale                                    string
	I18n                                      map[string]string
}

// TabItem configures a single item in TabsArgs.
type TabItem struct {
	Label, Value, Href, Class string
	Count, Badge              string
	Disabled, AriaDisabled    bool
	Attrs                     map[string]string
	Content                   template.HTML
	PanelClass                string
	PanelAttrs                map[string]string
}

// TabsArgs configures the "tabs" template.
type TabsArgs struct {
	ID, Class, Label, Value, Variant, PersistKey string
	Disabled                                     bool
	Items                                        []TabItem
	Attrs                                        map[string]string
}

// PaginationItem configures an individual page button/link in PaginationArgs.
type PaginationItem struct {
	Label, Href string
	Current     bool
	Disabled    bool
	Attrs       map[string]string
}

// PaginationArgs configures the "pagination" / "pager" template.
type PaginationArgs struct {
	ID, Class, Label, AriaLabel, Summary string
	PrevHref, PrevLabel                  string
	PrevDisabled                         bool
	PrevAttrs                            map[string]string
	NextHref, NextLabel                  string
	NextDisabled                         bool
	NextAttrs                            map[string]string
	Items                                []PaginationItem
	Body                                 template.HTML
	Attrs                                map[string]string
	Locale                               string
	I18n                                 map[string]string
}

// StepItem configures a step in StepperArgs.
type StepItem struct {
	ID, Class, Label, Description, Status, Href string
	Body                                        template.HTML
	Attrs                                       map[string]string
}

// StepperArgs configures the "stepper" template.
type StepperArgs struct {
	ID, Class, Label, AriaLabel, Orientation string
	Steps, Items                             []StepItem
	Attrs                                    map[string]string
	Locale                                   string
	I18n                                     map[string]string
}

// PopoverArgs configures the "popover" template.
type PopoverArgs struct {
	ID, Class, Label, PopoverMode, Placement, Size, Content string
	TriggerLabel, TriggerVariant                      string
	TriggerSize, TriggerClass              string
	TriggerBody, Body                      template.HTML
	TriggerAttrs, PanelAttrs               map[string]string
	PanelClass                             string
	Disabled                               bool
	Attrs                                  map[string]string
}

// FieldArgs configures the "field" wrapper template.
type FieldArgs struct {
	ID, Class, For, Label, Description, DescriptionID, Error, Content string
	Required, HideOptional, HideBadge, Hidden                         bool
	RequiredLabel, OptionalLabel                                      string
	Body                                                              template.HTML
	Attrs                                                             map[string]string
	Locale                                                            string
	I18n, Labels                                                      map[string]string
}

// AlertArgs configures the "alert" template.
type AlertArgs struct {
	ID, Class, Title, Variant, Tone, Content string
	Body                                     template.HTML
	Urgent                                   bool
	Attrs                                    map[string]string
}

// CodeBlockArgs configures the "code-block" template.
type CodeBlockArgs struct {
	ID, Class, Label, Content string
	Body                      template.HTML
	Attrs                     map[string]string
}

// InputArgs configures the "input" template.
type InputArgs struct {
	Type, ID, Class, Name, Value, Placeholder, Title string
	Hidden, Required, Checked, Disabled, Readonly    bool
	MinLength, MaxLength                             int
	Min, Max, Step, Pattern                          string
	InputMode, EnterKeyHint                          string
	Autocomplete, Autocapitalize, Autocorrect        string
	Spellcheck                                       *bool
	Autofocus                                        bool
	List, Accept, Capture                            string
	Multiple                                         bool
	Size, Dirname, Form, Role, TabIndex              string
	AriaLabel, AriaLabelledby, AriaDescribedby       string
	AriaInvalid, AriaRequired                        string
	Attrs                                            map[string]string
}

// SelectArgs configures the "select" template, reusing []Option.
type SelectArgs struct {
	ID, Class, Name, Value, Placeholder, Title  string
	Hidden, Required, Disabled, Multiple        bool
	Size                                        int
	Options                                     []Option
	Form, Role, TabIndex                        string
	AriaLabel, AriaLabelledby, AriaDescribedby  string
	Attrs                                       map[string]string
}

// TextareaArgs configures the "textarea" template.
type TextareaArgs struct {
	ID, Class, Name, Value, Placeholder, Title          string
	Hidden, Required, Disabled, Readonly, Autofocus     bool
	Rows, Cols, MinLength, MaxLength                    int
	Autocomplete, Autocapitalize, Autocorrect           string
	Spellcheck                                          *bool
	InputMode, EnterKeyHint, Dirname, Wrap              string
	Form, Role, TabIndex                                string
	AriaLabel, AriaLabelledby, AriaDescribedby          string
	AriaInvalid, AriaRequired, AriaErrormessage         string
	Attrs                                               map[string]string
}

// CheckboxArgs configures the "checkbox" template.
type CheckboxArgs struct {
	ID, Class, Name, Value, Title                    string
	Hidden, Checked, Indeterminate                   bool
	Required, Disabled, Readonly                     bool
	Form, AriaLabel, AriaLabelledby, AriaDescribedby string
	AriaInvalid                                      string
	Attrs                                            map[string]string
}

// SwitchArgs configures the "switch" template.
type SwitchArgs struct {
	ID, Class, Name, Value, Size, Title               string
	Hidden, Checked, Required, Disabled, Readonly     bool
	Autofocus                                         bool
	Form, AriaLabel, AriaLabelledby, AriaDescribedby  string
	Attrs                                             map[string]string
}

// SliderArgs configures the "slider" template.
type SliderArgs struct {
	ID, Class, Name, Form, List                       string
	Value, Min, Max                                   *int
	Step                                              string
	Hidden, Disabled, Required                        bool
	AriaLabel, AriaLabelledby, AriaDescribedby        string
	AriaValuetext                                     string
	Attrs                                             map[string]string
}

// ProgressArgs configures the "progress" template.
type ProgressArgs struct {
	ID, Class, AriaLabel string
	Max                  int
	Value                *int
	Hidden               bool
	Attrs                map[string]string
}

// RadioGroupArgs configures the "radio-group" template.
type RadioGroupArgs struct {
	ID, Class, Variant, Name, Value, AriaLabel string
	Options                                    []Option
	Hidden, Required, Disabled                 bool
	Attrs                                      map[string]string
}

// SeparatorArgs configures the "separator" template.
type SeparatorArgs struct {
	ID, Class, Orientation string
	Decorative             *bool
	Attrs                  map[string]string
}

// KbdArgs configures the "kbd" template.
type KbdArgs struct {
	ID, Class, Text, AriaLabel, Title string
	Body                              template.HTML
	Attrs                             map[string]string
}

// KbdGroupArgs configures the "kbd-group" template.
type KbdGroupArgs struct {
	ID, Separator, AriaLabel string
	Keys                     []string
	Body                     template.HTML
	Attrs                    map[string]string
}

// FieldLabelArgs configures the "field-label" template.
type FieldLabelArgs struct {
	For, Class, Label            string
	Body                         template.HTML
	Required, HideOptional       bool
	HideBadge                    bool
	RequiredLabel, OptionalLabel string
	Attrs                        map[string]string
	Locale                       string
	I18n, Labels                 map[string]string
}

// FieldDescriptionArgs configures the "field-description" template.
type FieldDescriptionArgs struct {
	ID, Class, Text string
	Body            template.HTML
	Attrs           map[string]string
}

// DatalistArgs configures the "datalist" template.
type DatalistArgs struct {
	ID      string
	Options []Option
}

// StackArgs configures the "stack" template.
type StackArgs struct {
	ID, Class, TitleAttr, Content string
	Horizontal, Hidden            bool
	Body                          template.HTML
	Attrs                         map[string]string
}

// GridArgs configures the "grid" template.
type GridArgs struct {
	ID, Class, TitleAttr, Content string
	Hidden                        bool
	Body                          template.HTML
	Attrs                         map[string]string
}

// AvatarArgs configures the "avatar" template.
type AvatarArgs struct {
	ID, Class, Src, Label, Text string
	Attrs                       map[string]string
}

// EmptyStateArgs configures the "empty-state" template.
type EmptyStateArgs struct {
	ID, Class, Title, TitleTag, Description, Content string
	HeadingLevel                                     int
	Hidden                                           bool
	Body                                             template.HTML
	Attrs                                            map[string]string
}

// AccordionItem configures a single disclosure item in AccordionArgs.
type AccordionItem struct {
	ID, Class, Label, Content string
	Body                      template.HTML
	Open                      bool
	Attrs                     map[string]string
}

// AccordionArgs configures the "accordion" template.
type AccordionArgs struct {
	ID, Class string
	Items     []AccordionItem
	Attrs     map[string]string
}

// BreadcrumbItem configures a single item in BreadcrumbArgs.
type BreadcrumbItem struct {
	ID, Class, Label, Href string
	Attrs                  map[string]string
}

// BreadcrumbArgs configures the "breadcrumb" template.
type BreadcrumbArgs struct {
	ID, Class, Label string
	Items            []BreadcrumbItem
	Attrs            map[string]string
}

// TimelineItem configures a single entry in TimelineArgs.
type TimelineItem struct {
	ID, Class, Time, Label, Content, Status string
	Active                                  bool
	Body                                    template.HTML
	Attrs                                   map[string]string
}

// TimelineArgs configures the "timeline" template.
type TimelineArgs struct {
	ID, Class string
	Marker    bool
	Items     []TimelineItem
	Attrs     map[string]string
}

// MenuItem configures a single item in MenuArgs.
type MenuItem struct {
	Label, Href, Value, Variant string
	FormAction, Method          string
	Disabled                    bool
	HiddenFields                map[string]string
	FormAttrs, Attrs            map[string]string
}

// MenuArgs configures the "menu" template.
type MenuArgs struct {
	ID, Class, Label, Placement string
	Disabled                    bool
	Items                       []MenuItem
	Attrs                       map[string]string
}

// AppShellArgs configures the "app-shell" layout template.
type AppShellArgs struct {
	ID, MainID, Class                     string
	Header, MobileBrand, Sidebar          template.HTML
	Main, Inspector, Footer               template.HTML
	SidebarCollapsed, InspectorCollapsed  bool
	InspectorOverlay                      string
	StickyPanes, Sticky                   bool
	SidebarLabel, InspectorLabel          string
	Attrs                                 map[string]string
}

// AppToolbarArgs configures the "app-toolbar" layout template.
type AppToolbarArgs struct {
	ID, Class                                     string
	MobileBrand, Leading, Center, Trailing, Content template.HTML
	Modes                                         *TabsArgs
	Attrs                                         map[string]string
}

// AppSidebarArgs configures the "app-sidebar" layout template.
type AppSidebarArgs struct {
	ID, Class, Label        string
	Header, Content, Footer template.HTML
	Attrs                   map[string]string
}

// AppInspectorArgs configures the "app-inspector" layout template.
type AppInspectorArgs struct {
	ID, Class, Label, Title, CloseLabel string
	Header, Content                     template.HTML
	Tabs                                *TabsArgs
	Attrs                               map[string]string
	Locale                              string
	I18n, Labels                        map[string]string
}

// DiffRowArgs configures a single row in DiffArgs.
type DiffRowArgs struct {
	ID, Class, Label, Status, Layout, Before, After string
	BeforeClass, AfterClass                         string
	BeforeBody, AfterBody                           template.HTML
	ExcludeName, ExcludeValue, ExcludeLabel         string
	ExcludeChecked                                  bool
	Attrs                                           map[string]string
	Locale                                          string
	I18n, Labels                                    map[string]string
}

// DiffArgs configures the "diff" pattern template.
type DiffArgs struct {
	ID, Class, Title, Status, StatusVariant, Actor, Reason, Summary, Content string
	HeaderBody, Body, Footer                                                 template.HTML
	Rows                                                                     []DiffRowArgs
	Attrs                                                                    map[string]string
}

// StatCardArgs configures the "stat-card" / "kpi-card" template.
type StatCardArgs struct {
	ID, Class, Href, Tone, Variant, Label, Value, Delta, Description string
	Urgent, Compact                                                  bool
	Body                                                    template.HTML
	Attrs                                                   map[string]string
}

// DescriptionItem configures a <dt>/<dd> entry in DescriptionListArgs.
type DescriptionItem struct {
	ID, Class, Label, Term, Value, Detail string
	Code, Numeric                         bool
	Body                                  template.HTML
	Attrs                                 map[string]string
}

// DescriptionListArgs configures the "description-list" / "dl" template.
type DescriptionListArgs struct {
	ID, Class, Layout string
	Columns           int
	Compact, Dense    bool
	Items             []DescriptionItem
	Attrs             map[string]string
}

// ActionBarArgs configures the "action-bar" / "sticky-footer" template.
type ActionBarArgs struct {
	ID, Class, Summary, Note, Content            string
	Leading, SummaryBody, Trailing, Actions, Body template.HTML
	Attrs                                        map[string]string
}

// PageContainerArgs configures the "page-container" layout template.
type PageContainerArgs struct {
	ID, Class, Width, Content string
	Body                      template.HTML
	Attrs                     map[string]string
}

// PageHeaderArgs configures the "page-header" layout template.
type PageHeaderArgs struct {
	ID, Class, Title             string
	Badge, Meta, Actions, Tabs   template.HTML
	Attrs                        map[string]string
}

// FilterBarArgs configures the "filter-bar" layout template.
type FilterBarArgs struct {
	ID, Class, Action, Method, AriaLabel string
	Body, Actions                        template.HTML
	Attrs                                map[string]string
}

// FormGridArgs configures the "form-grid" layout template.
type FormGridArgs struct {
	ID, Class, Layout string
	Columns           int
	Body, Actions     template.HTML
	Attrs             map[string]string
}

// AlertDialogArgs configures the "alert-dialog" confirmation modal template.
type AlertDialogArgs struct {
	ID, Class, Label, Title, Description, Size    string
	CancelLabel, ConfirmLabel, ConfirmVariant     string
	FormAction, FormMethod, Content               string
	Body, Actions, Footer                         template.HTML
	HiddenFields, FormAttrs                       map[string]string
	ConfirmAttrs, CancelAttrs, Attrs              map[string]string
	Locale                                        string
	I18n, Labels                                  map[string]string
}

// BannerArgs configures the "banner" full-width status/announcement bar pattern.
type BannerArgs struct {
	ID, Class, Title, Variant, Tone, CloseLabel, Content string
	Body, Actions                                        template.HTML
	Urgent, Dismissible                                  bool
	Attrs                                                map[string]string
	Locale                                               string
	I18n, Labels                                         map[string]string
}

// ButtonGroupArgs configures the "button-group" horizontal or vertical action cluster.
type ButtonGroupArgs struct {
	ID, Class, Label, AriaLabel, Orientation, Content string
	Attached                                          bool
	Body                                              template.HTML
	Attrs                                             map[string]string
}

// InputGroupArgs configures the "input-group" prefix/suffix addon wrapper.
type InputGroupArgs struct {
	ID, Class, Prefix, Suffix, AriaLabel, Content string
	Leading, Body, Trailing                       template.HTML
	Attrs                                         map[string]string
}

// SegmentedControlArgs configures the "segmented-control" single-choice segmented bar.
type SegmentedControlArgs struct {
	ID, Class, Name, Value, AriaLabel, Size string
	Options                                 []Option
	Required, Disabled, FullWidth           bool
	Attrs                                   map[string]string
}

// SelectableCardArgs configures a single "selectable-card" radio or checkbox choice card.
type SelectableCardArgs struct {
	ID, Class, Name, Value, Type, Label, Description, Badge string
	Body                                                    template.HTML
	Checked, Required, Disabled                             bool
	Attrs                                                   map[string]string
}

// SelectableCardGroupArgs configures the "selectable-card-group" card selection grid.
type SelectableCardGroupArgs struct {
	ID, Class, Name, Value, Type, AriaLabel string
	Columns                                 int
	Options                                 []Option
	Required, Disabled                      bool
	Body                                    template.HTML
	Attrs                                   map[string]string
}

// SpinnerArgs configures the "spinner" inline or status loading indicator.
type SpinnerArgs struct {
	ID, Class, Size, Label, AriaLabel string
	Inline                            bool
	Attrs                             map[string]string
}

// AvatarGroupArgs configures the "avatar-group" stacked avatars with optional overflow count.
type AvatarGroupArgs struct {
	ID, Class, Label, AriaLabel, Size string
	Max, Overflow                     int
	Items                             []AvatarArgs
	Body                              template.HTML
	Attrs                             map[string]string
}

// StatusDotArgs configures the "status-dot" presence or health indicator dot.
type StatusDotArgs struct {
	ID, Class, Status, Label, AriaLabel string
	Pulse                               bool
	Attrs                               map[string]string
}

// NavTreeItem configures a navigation item in NavTreeArgs.
// Attrs are attached to the interactive link/label element; ItemAttrs are
// attached to the outer <li> container.
type NavTreeItem struct {
	ID, Class, Label, Href, Count string
	Depth, Indent                 int
	Current, Disabled             bool
	Trailing, Body                template.HTML
	Attrs                         map[string]string
	ItemAttrs                     map[string]string
}

// NavTreeSubgroup configures a 1-level nested collapsible folder group inside NavTreeGroup.
type NavTreeSubgroup struct {
	ID, Class, Label, Count string
	Open, Collapsed         bool
	Actions                 template.HTML
	Items                   []NavTreeItem
	Attrs                   map[string]string
}

// NavTreeGroup configures a collapsible group or section caption in NavTreeArgs.
type NavTreeGroup struct {
	ID, Class, Label, Caption, Count string
	Open, Collapsed                  bool
	Actions                          template.HTML
	Subgroups                        []NavTreeSubgroup
	Items                            []NavTreeItem
	Attrs                            map[string]string
}

// NavTreeArgs configures the "nav-tree" / "sidebar-tree" template.
type NavTreeArgs struct {
	ID, Class, Label, AriaLabel string
	Groups                      []NavTreeGroup
	Items                       []NavTreeItem
	Attrs                       map[string]string
	Locale                      string
	I18n, Labels                map[string]string
}

// ChipArgs configures the "chip" template.
type ChipArgs struct {
	ID, Class, Label, Name, Value, Href, Variant, Tone, RemoveAriaLabel string
	Pressed, Disabled, Dismissible                       bool
	Body                                                 template.HTML
	Attrs, RemoveAttrs                                   map[string]string
	Locale                                               string
	I18n, Labels                                         map[string]string
}

// ChipGroupArgs configures the "chip-group" / "pin-bar" template.
type ChipGroupArgs struct {
	ID, Class, Label, Leading, AriaLabel, EmptyText string
	Items                                           []ChipArgs
	Body                                            template.HTML
	Attrs                                           map[string]string
}

// ClearableInputArgs configures the "clearable-input" composite control.
type ClearableInputArgs struct {
	ID, Class, Name, Label, Value, Placeholder string
	Disabled, Readonly, Required               bool
	ClearLabel, ClearAriaLabel                 string
	Attrs                                      map[string]string
	Locale                                     string
	I18n, Labels                               map[string]string
}

// PasswordInputArgs configures the "password-input" composite control.
type PasswordInputArgs struct {
	ID, Class, Name, Label, Value, Placeholder string
	Disabled, Readonly, Required               bool
	ShowLabel, ShowAriaLabel                   string
	Attrs                                      map[string]string
	Locale                                     string
	I18n, Labels                               map[string]string
}

// PinInputArgs configures the "pin-input" composite control.
type PinInputArgs struct {
	ID, Class, Name, Label, Value string
	Items                         []any
	Required, Disabled            bool
	Attrs                         map[string]string
}

// TagInputArgs configures the "tag-input" composite control.
type TagInputArgs struct {
	ID, Class, Name, Label, Value, Placeholder string
	Required, Disabled                         bool
	Attrs                                      map[string]string
}

// KeyValueItem configures a row in KeyValueInputArgs.
type KeyValueItem struct {
	Key, Value string
	Disabled   bool
}

// KeyValueInputArgs configures the "key-value-input" composite control.
type KeyValueInputArgs struct {
	ID, Class, Name, Label, Placeholder            string
	Items                                          []KeyValueItem
	Disabled                                       bool
	AddLabel, RemoveLabel, RemoveAriaLabel         string
	Attrs                                          map[string]string
	Locale                                         string
	I18n, Labels                                   map[string]string
}

// FileDropzoneArgs configures the "file-dropzone" composite control.
type FileDropzoneArgs struct {
	ID, Class, Name, Label, AriaLabel, Accept, Hint string
	Multiple, Required, Disabled, DropZone          bool
	BrowseLabel, DropSingleLabel, DropMultipleLabel string
	Attrs                                           map[string]string
	Locale                                          string
	I18n, Labels                                    map[string]string
}

// DatePickerArgs configures the "date-picker" composite control.
type DatePickerArgs struct {
	ID, Class, Name, Label, Value, Min, Max string
	Required, Disabled                      bool
	Attrs                                   map[string]string
}

// ColorPickerArgs configures the "color-picker" composite control.
type ColorPickerArgs struct {
	ID, Class, Name, Label, Value string
	Required, Disabled            bool
	Attrs                         map[string]string
}

// HotkeyInputArgs configures the "hotkey-input" composite control.
type HotkeyInputArgs struct {
	ID, Class, Name, Label, Value, Placeholder string
	Glyph, Required, Disabled                  bool
	Attrs                                      map[string]string
}

// SignaturePadArgs configures the "signature-pad" composite control.
type SignaturePadArgs struct {
	ID, Class, Name, Label, Value, Placeholder            string
	Required, Disabled                                    bool
	ClearLabel, ClearAriaLabel, StrokesLabel, TypeLabel   string
	Attrs                                                 map[string]string
	Locale                                                string
	I18n, Labels                                          map[string]string
}

// ComboboxArgs configures the "combobox" composite control.
type ComboboxArgs struct {
	ID, Class, Name, Label, Value, Placeholder, AriaLabel string
	Options                                               []Option
	Free, Required, Disabled, Readonly, AutoSubmit        bool
	Attrs                                                 map[string]string
}

// MultiSelectArgs configures the "multi-select" composite control.
type MultiSelectArgs struct {
	ID, Class, Name, Label, Value string
	Options                       []Option
	Required, Disabled            bool
	Attrs                         map[string]string
}

// SelectableListArgs configures the "selectable-list" composite control.
type SelectableListArgs struct {
	ID, Class, Name, Label, Value, Placeholder string
	Size                                       int
	Options                                    []Option
	Hidden, Required, Disabled                 bool
	Attrs                                      map[string]string
}

// DataTableFilterOption configures a status filter option in DataTableArgs.
type DataTableFilterOption struct {
	Value, Label string
}

// DataTableRow configures a row in DataTableArgs.
type DataTableRow struct {
	ID, Class, Initials, Trend string
	Quota                      int
	Cells                      []any
	Subrow                     *TableSubrow
	Attrs                      map[string]string
}

// SkeletonArgs configures the "skeleton" loading placeholder template.
type SkeletonArgs struct {
	ID, Class, Variant, Width, Height string
	Lines                             int
	Attrs                             map[string]string
}

// DataTableGroup configures a collapsible group in DataTableArgs.
type DataTableGroup struct {
	Label, Value string
	Rows         []DataTableRow
}

// DataTableArgs configures the "data-table" pattern template.
type DataTableArgs struct {
	ID, Class, Label, Placeholder, Caption, EmptyLabel, Empty string
	Columns                                                   []TableColumn
	Rows                                                      []DataTableRow
	Compact, Grouped                                          bool
	Groups                                                    []DataTableGroup
	FilterOptions                                             []DataTableFilterOption
	Attrs                                                     map[string]string
	Locale                                                    string
	I18n, Labels                                              map[string]string
}

// ChartPoint configures a point/bar in ChartArgs.
type ChartPoint struct {
	X, Y, Width, Height float64
	Label               string
}

// ChartArgs configures the "chart" pattern template.
type ChartArgs struct {
	ID, Class, Label, AriaLabel, Type string
	Points                            []ChartPoint
	Attrs                             map[string]string
}

// WorkbenchArgs configures the "workbench" / "studio-layout" 3-column workspace template.
type WorkbenchArgs struct {
	ID, Class, AriaLabel   string
	List, Stage, Inspector template.HTML
	Body                   template.HTML
	Attrs                  map[string]string
}

// GraphNode configures a node in GraphArgs.
type GraphNode struct {
	ID, Label, Kind, Class string
	X, Y, Radius           float64
	Active, Dimmed         bool
	Href                   string
	Attrs                  map[string]string
}

// GraphEdge configures an edge in GraphArgs.
type GraphEdge struct {
	From, To, Label, Kind, Class string
	X1, Y1, X2, Y2               float64
	Active, Dimmed               bool
	Attrs                        map[string]string
}

// GraphArgs configures the "graph" / "node-graph" SVG pattern template.
type GraphArgs struct {
	ID, Class, Label, AriaLabel, ViewBox string
	Nodes                                []GraphNode
	Edges                                []GraphEdge
	Attrs                                map[string]string
}

// CalendarArgs configures the "calendar" pattern template.
type CalendarArgs struct {
	ID, Class, Name, Label, AriaLabel, Value, Min, Max string
	Required, Disabled                                 bool
	Attrs                                              map[string]string
	Locale                                             string
	I18n, Labels                                       map[string]string
}

// SearchPaletteItem configures an option inside SearchPaletteArgs.
type SearchPaletteItem struct {
	Group, Label, Value, Content, Meta, Kind, Shortcut, Icon, Href, Action string
	Selected, Disabled, Recent, Suggested                                  bool
}

// SearchPaletteArgs configures a navigation/SearchPalette Component.
type SearchPaletteArgs struct {
	ID, Label, Title, Name, Value, Placeholder, EmptyText string
	Icon, CloseLabel                                      string
	SearchURL, HxGet, SearchTrigger, SearchTarget         string
	RemoteSearch, Disabled, HideTrigger, Triggerless      bool
	Items                                                 []SearchPaletteItem
}

// NewSearchPaletteComponent converts typed SearchPaletteArgs into a Component for RenderComponent.
func NewSearchPaletteComponent(args SearchPaletteArgs) Component {
	items := make([]map[string]any, 0, len(args.Items))
	for _, it := range args.Items {
		items = append(items, map[string]any{
			"Group":     it.Group,
			"Label":     it.Label,
			"Value":     it.Value,
			"Content":   it.Content,
			"Meta":      it.Meta,
			"Kind":      it.Kind,
			"Shortcut":  it.Shortcut,
			"Icon":      it.Icon,
			"Href":      it.Href,
			"Action":    it.Action,
			"Selected":  it.Selected,
			"Disabled":  it.Disabled,
			"Recent":    it.Recent,
			"Suggested": it.Suggested,
		})
	}
	return Component{
		Chapter: "navigation",
		Name:    "SearchPalette",
		ID:      args.ID,
		Props: map[string]any{
			"Label":         args.Label,
			"Title":         args.Title,
			"Name":          args.Name,
			"Value":         args.Value,
			"Placeholder":   args.Placeholder,
			"EmptyText":     args.EmptyText,
			"Icon":          args.Icon,
			"CloseLabel":    args.CloseLabel,
			"SearchURL":     args.SearchURL,
			"HxGet":         args.HxGet,
			"SearchTrigger": args.SearchTrigger,
			"SearchTarget":  args.SearchTarget,
			"RemoteSearch":  args.RemoteSearch,
			"Disabled":      args.Disabled,
			"HideTrigger":   args.HideTrigger,
			"Triggerless":   args.Triggerless,
			"Items":         items,
		},
	}
}
