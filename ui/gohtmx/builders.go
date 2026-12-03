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
	ID, Class, Label, Title, Side, CloseLabel, Content string
	Body, Header, Footer                               template.HTML
	Open                                               bool
	Attrs                                              map[string]string
	Locale                                             string
	I18n                                               map[string]string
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
