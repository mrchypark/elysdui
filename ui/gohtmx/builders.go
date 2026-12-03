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
	ID, Class, Tag, Href, Title, Description, Content string
	Body                                              template.HTML
	Attrs                                             map[string]string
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
	ID, Class, Caption, EmptyLabel string
	Columns                        []TableColumn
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
