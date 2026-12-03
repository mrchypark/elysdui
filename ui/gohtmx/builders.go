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
	ID, Class, Text, Variant, Tag, Href, Type string
	Body                                      template.HTML
	AriaLabel, AriaLabelledby                 string
	Attrs                                     map[string]string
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
	ID, Class, Label, Title, CloseLabel, Content string
	Body, Footer                                 template.HTML
	HideClose                                    bool
	Attrs                                        map[string]string
	Locale                                       string
	I18n                                         map[string]string
}

// DrawerArgs configures the "drawer" template.
type DrawerArgs struct {
	ID, Class, Label, Title, Side, Mode, CloseLabel, Content string
	Body, Header, Footer                                     template.HTML
	Open                                                     bool
	Attrs                                                    map[string]string
	Locale                                                   string
	I18n                                                     map[string]string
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
	Columns                                   []TableColumn
	Rows                           []TableRow
	Attrs                          map[string]string
	Locale                         string
	I18n                           map[string]string
}

// TabItem configures a single item in TabsArgs.
type TabItem struct {
	Label, Value, Href, Class string
	Disabled, AriaDisabled    bool
	Attrs                     map[string]string
	Content                   template.HTML
	PanelClass                string
	PanelAttrs                map[string]string
}

// TabsArgs configures the "tabs" template.
type TabsArgs struct {
	ID, Class, Label, Value string
	Disabled                bool
	Items                   []TabItem
	Attrs                   map[string]string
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
	ID, Class, Label, PopoverMode, Content string
	TriggerLabel, TriggerVariant           string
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
	Required, HideOptional, HideBadge                                 bool
	RequiredLabel, OptionalLabel                                      string
	Body                                                              template.HTML
	Attrs                                                             map[string]string
	Locale                                                            string
	I18n, Labels                                                      map[string]string
}

// AlertArgs configures the "alert" template.
type AlertArgs struct {
	ID, Class, Title, Content string
	Body                      template.HTML
	Urgent                    bool
	Attrs                     map[string]string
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
	Disabled, Required                                bool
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
	Required, Disabled                         bool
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
	Label, Href string
	Attrs       map[string]string
}

// BreadcrumbArgs configures the "breadcrumb" template.
type BreadcrumbArgs struct {
	ID, Class, Label string
	Items            []BreadcrumbItem
	Attrs            map[string]string
}

// TimelineItem configures a single entry in TimelineArgs.
type TimelineItem struct {
	ID, Class, Time, Label, Content string
	Body                            template.HTML
	Attrs                           map[string]string
}

// TimelineArgs configures the "timeline" template.
type TimelineArgs struct {
	ID, Class string
	Items     []TimelineItem
	Attrs     map[string]string
}

// MenuItem configures a single item in MenuArgs.
type MenuItem struct {
	Label, Href, Value string
	Disabled           bool
	Attrs              map[string]string
}

// MenuArgs configures the "menu" template.
type MenuArgs struct {
	ID, Class, Label string
	Disabled         bool
	Items            []MenuItem
	Attrs            map[string]string
}

// AppShellArgs configures the "app-shell" layout template.
type AppShellArgs struct {
	ID, MainID, Class                     string
	Header, Sidebar, Main, Inspector      template.HTML
	Footer                                template.HTML
	SidebarCollapsed, InspectorCollapsed  bool
	StickyPanes, Sticky                   bool
	SidebarLabel, InspectorLabel          string
	Attrs                                 map[string]string
}

// AppToolbarArgs configures the "app-toolbar" layout template.
type AppToolbarArgs struct {
	ID, Class                        string
	Leading, Center, Trailing, Content template.HTML
	Attrs                            map[string]string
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
	Attrs                               map[string]string
	Locale                              string
	I18n, Labels                        map[string]string
}

// DiffRowArgs configures a single row in DiffArgs.
type DiffRowArgs struct {
	ID, Class, Label, Status, Before, After     string
	BeforeBody, AfterBody                       template.HTML
	ExcludeName, ExcludeValue, ExcludeLabel     string
	ExcludeChecked                              bool
	Attrs                                       map[string]string
	Locale                                      string
	I18n, Labels                                map[string]string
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
	ID, Class, Href, Tone, Label, Value, Delta, Description string
	Urgent                                                  bool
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
	ID, Class string
	Columns   int
	Items     []DescriptionItem
	Attrs     map[string]string
}

// ActionBarArgs configures the "action-bar" / "sticky-footer" template.
type ActionBarArgs struct {
	ID, Class, Summary, Note, Content     string
	Leading, Trailing, Actions, Body      template.HTML
	Attrs                                 map[string]string
}

// NavTreeItem configures a navigation item in NavTreeArgs.
type NavTreeItem struct {
	ID, Class, Label, Href, Count string
	Current                       bool
	Trailing, Body                template.HTML
	Attrs                         map[string]string
}

// NavTreeGroup configures a collapsible group in NavTreeArgs.
type NavTreeGroup struct {
	Label, Count    string
	Open, Collapsed bool
	Items           []NavTreeItem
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
	ID, Class, Label, Name, Value, Href, RemoveAriaLabel string
	Pressed, Disabled, Dismissible                       bool
	Body                                                 template.HTML
	Attrs, RemoveAttrs                                   map[string]string
	Locale                                               string
	I18n, Labels                                         map[string]string
}

// ChipGroupArgs configures the "chip-group" / "pin-bar" template.
type ChipGroupArgs struct {
	ID, Class, Label, AriaLabel, EmptyText string
	Items                                  []ChipArgs
	Body                                   template.HTML
	Attrs                                  map[string]string
}
