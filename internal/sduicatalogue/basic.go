package sduicatalogue

import "strings"

// BasicNames is the deliberately reviewed public template list in COMPONENTS.md.
// Assets, branding hooks, and private implementation helpers are not components.
func BasicNames() []string {
	return strings.Fields(`input textarea select radio-group checkbox switch slider button field-label field-description datalist badge progress separator kbd kbd-group clearable-input password-input pin-input tag-input key-value-input file-dropzone date-picker color-picker hotkey-input signature-pad combobox multi-select selectable-list dialog tabs card stack grid code-block avatar alert empty-state accordion breadcrumb timeline menu table data-table chart calendar map-view coordinate-display page-container page-header filter-bar form-grid alert-dialog banner button-group input-group segmented-control selectable-card selectable-card-group skeleton spinner avatar-group status-dot drawer nav-tree sidebar-context-header detail-subbar`)
}
func BasicFixtures() []Fixture {
	options := []map[string]any{{"Value": "alpha", "Label": "Caller Alpha", "Selected": true}, {"Value": "beta", "Label": "Caller Beta", "Disabled": true}}
	out := []Fixture{}
	for _, name := range BasicNames() {
		p := map[string]any{"Label": "Caller " + name, "Title": "Caller title", "Description": "Caller description", "Content": "Caller content <escaped>", "Text": "Caller text", "Name": "caller_value", "Value": "alpha", "Placeholder": "Caller placeholder", "AriaLabel": "Caller control", "Disabled": false, "Required": false, "Options": options}
		switch name {
		case "input":
			p["Type"] = "text"
		case "textarea":
			p["Rows"] = 3
		case "checkbox", "switch":
			p["Checked"] = true
		case "slider", "progress":
			p["Value"], p["Min"], p["Max"] = "35", 0, 100
		case "button":
			p["Variant"], p["Size"] = "outline", "sm"
		case "field-description":
			p["Error"] = false
		case "badge":
			p["Variant"] = "secondary"
		case "separator":
			p["Orientation"] = "horizontal"
		case "kbd-group":
			p["Keys"] = []string{"Ctrl", "K"}
		case "pin-input":
			p["Items"], p["Value"] = []int{1, 2, 3, 4}, "1234"
		case "tag-input":
			p["Value"] = "alpha,beta"
		case "key-value-input":
			p["Items"] = []map[string]any{{"Key": "first", "Value": "Caller first"}, {"Key": "second", "Value": "Caller second"}}
		case "file-dropzone":
			p["Accept"], p["Multiple"] = ".txt", true
		case "date-picker", "calendar":
			p["Value"], p["Min"], p["Max"] = "2026-10-14", "2026-01-01", "2026-12-31"
		case "color-picker":
			p["Value"] = "#335cff"
		case "hotkey-input":
			p["Value"] = "Ctrl+K"
		case "signature-pad":
			p["Value"] = "Caller signature"
		case "selectable-list":
			p["Size"] = 4
		case "tabs":
			p["Items"] = []map[string]any{{"Value": "alpha", "Label": "Caller first tab", "Content": "Caller first panel"}, {"Value": "beta", "Label": "Caller second tab", "Content": "Caller second panel"}}
		case "stack":
			p["Horizontal"] = true
		case "avatar":
			p["Src"] = "/assets/sample.svg"
		case "alert":
			p["Urgent"] = true
		case "accordion":
			p["Items"] = []map[string]any{{"Label": "Caller first section", "Content": "Caller first body", "Open": true}, {"Label": "Caller second section", "Content": "Caller second body"}}
		case "breadcrumb", "menu":
			p["Items"] = []map[string]any{{"Value": "first", "Label": "Caller first link", "Href": "#first"}, {"Value": "second", "Label": "Caller second link", "Href": "/second", "Disabled": true}}
		case "timeline":
			p["Items"] = []map[string]any{{"Time": "09:00", "Label": "Caller first event", "Content": "Caller first detail"}, {"Time": "10:00", "Label": "Caller second event", "Content": "Caller second detail"}}
		case "table", "data-table":
			p["Columns"] = []map[string]any{{"Label": "Name"}, {"Label": "Status"}}
			p["Rows"] = []map[string]any{{"Cells": []string{"Caller Alice", "Ready"}}, {"Cells": []string{"Caller Bob", "Pending"}}}
			p["Caption"] = "Caller table"
		case "chart":
			p["Type"] = "bar"
			p["Points"] = []map[string]any{{"X": 20, "Y": 40, "Width": 16, "Height": 60, "Label": "Caller first point"}, {"X": 60, "Y": 20, "Width": 16, "Height": 80, "Label": "Caller second point"}}
		case "map-view":
			p["Mode"] = "markers"
			p["Center"] = map[string]any{"Latitude": 37.5665, "Longitude": 126.978}
			p["Points"] = []map[string]any{{"Latitude": 37.5665, "Longitude": 126.978, "Label": "Caller Seoul", "Value": "seoul"}}
			p["Routes"] = []map[string]any{{"Name": "Caller route", "Points": []map[string]any{{"Latitude": 37.5665, "Longitude": 126.978}, {"Latitude": 35.1796, "Longitude": 129.0756}}}}
		case "coordinate-display":
			p["Latitude"], p["Longitude"], p["Format"] = 37.5, 127.0, "decimal"
		case "page-container":
			p["Width"] = "standard"
		case "page-header":
			p["Title"], p["Badge"], p["Meta"] = "Caller page title", "Beta", "Updated today"
		case "filter-bar":
			p["AriaLabel"] = "Caller filters"
		case "form-grid":
			p["Columns"], p["Layout"] = 2, "stacked"
		case "alert-dialog":
			p["Title"], p["Description"], p["ConfirmLabel"], p["CancelLabel"], p["ConfirmVariant"], p["Size"] = "Caller confirm", "Caller confirmation detail", "Confirm", "Cancel", "destructive", "sm"
		case "banner":
			p["Title"], p["Content"], p["Variant"], p["Tone"], p["Urgent"], p["Dismissible"] = "Caller banner", "Caller banner message", "info", "info", false, true
		case "button-group":
			p["Label"], p["AriaLabel"], p["Orientation"], p["Attached"] = "Caller actions", "Caller actions", "horizontal", true
		case "input-group":
			p["Prefix"], p["Suffix"], p["AriaLabel"], p["Placeholder"], p["Value"] = "https://", ".dev", "Caller input group", "app", "ely"
		case "segmented-control":
			p["Size"], p["FullWidth"] = "md", false
		case "selectable-card":
			p["Type"], p["Value"], p["Label"], p["Description"], p["Badge"], p["Checked"] = "checkbox", "alpha", "Caller card", "Caller card detail", "New", false
		case "selectable-card-group":
			p["Type"], p["Columns"], p["Value"] = "radio", 2, "alpha"
			p["Options"] = []map[string]any{
				{"Value": "alpha", "Label": "Caller Alpha", "Description": "First plan", "Badge": "Popular", "Selected": true},
				{"Value": "beta", "Label": "Caller Beta", "Description": "Second plan", "Disabled": true},
			}
		case "skeleton":
			p["Variant"], p["Lines"], p["Width"], p["Height"] = "text", 3, "100%", "1rem"
		case "spinner":
			p["Size"], p["Inline"], p["Label"], p["AriaLabel"] = "md", false, "Loading", "Loading"
		case "avatar-group":
			p["Max"], p["Overflow"], p["Size"] = 2, 0, "sm"
			p["Items"] = []map[string]any{
				{"Label": "Ada Lovelace", "Text": "AL", "Status": "online"},
				{"Label": "Grace Hopper", "Text": "GH", "Status": "away"},
				{"Label": "Alan Turing", "Text": "AT", "Status": "busy"},
			}
		case "status-dot":
			p["Status"], p["Pulse"], p["Label"], p["AriaLabel"] = "online", true, "Healthy", "Healthy"
		case "drawer":
			p["Title"], p["Label"], p["Side"], p["Mode"], p["Size"], p["Open"], p["Content"] = "Caller drawer", "Open drawer", "bottom", "overlay", "md", true, "Caller drawer body"
		case "nav-tree":
			p["AriaLabel"] = "Workspace"
			p["Items"] = []map[string]any{
				{"Label": "Inbox", "Href": "/inbox", "Count": "3", "Current": false, "Disabled": false, "Depth": 0},
			}
			p["Groups"] = []map[string]any{
				{
					"Label":     "Panels",
					"Count":     "2",
					"Open":      true,
					"Collapsed": false,
					"Actions":   "+ New folder",
					"Subgroups": []map[string]any{
						{
							"Label":     "Sales Folder",
							"Count":     "1",
							"Open":      true,
							"Collapsed": false,
							"Actions":   "Share",
							"Items": []map[string]any{
								{"Label": "Pipeline Panel", "Href": "/panels/pipeline", "Current": true},
							},
						},
						{
							"Label":     "Archive Folder",
							"Count":     "1",
							"Open":      false,
							"Collapsed": true,
							"Items": []map[string]any{
								{"Label": "Legacy Panel", "Href": "/panels/legacy"},
							},
						},
					},
					"Items": []map[string]any{
						{"Label": "Overview", "Href": "/panels/overview"},
					},
				},
				{
					"Caption": "Data",
					"Actions": "+ New",
					"Items": []map[string]any{
						{"Label": "Invoices", "Href": "/data/invoices"},
					},
				},
			}
		case "sidebar-context-header":
			p["BackHref"], p["BackLabel"], p["BackAriaLabel"] = "/workspace", "←", "Back to workspace"
			p["Title"] = "Caller documents"
			p["Actions"] = "+"
		case "detail-subbar":
			p["BackHref"], p["BackLabel"], p["BackAriaLabel"] = "/decisions", "List", "Back to list"
			p["Title"], p["Meta"] = "Caller decision #42", "Confirmed"
			p["PrevHref"], p["NextHref"] = "/decisions/41", "/decisions/43"
			p["PrevLabel"], p["NextLabel"], p["PagerLabel"] = "↑", "↓", "Item navigation"
			p["Actions"] = "Edit"
		}
		out = append(out, Fixture{Name: "basic/" + name, Template: name, Source: "basic:" + name, Props: p})
	}
	return out
}
