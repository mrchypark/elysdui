# Basic & Pattern Component Reference (`ui/gohtmx`)

Every template below is registered by `ui.NewTemplates()` and rendered with `{{template "<name>" (dict ...)}}` or a typed Go struct. All string props are HTML-escaped; pass `template.HTML` only for trusted server-rendered markup.

**Required `<head>` assets:** `/assets/app.css` and `{{template "ui-component-assets"}}`. Add `{{template "ui-map-assets"}}` for `map-view` / `coordinate-display`.

---

## 1. Core Form Controls (`shadcn-*.html`)

| Template | Key Props & Types | Behavior & Notes |
| --- | --- | --- |
| `input` | `Type` (`"text"` default, `email`, `password`, `number`, `search`, `tel`, `url`, `date`, `file`, ...), `ID`, `Name`, `Value`, `Placeholder`, `Class`, `Required`, `Disabled`, `Readonly`, `Checked`, `MinLength`/`MaxLength` (`int`), `Min`/`Max`/`Step`/`Pattern`, `InputMode`, `EnterKeyHint`, `Autocomplete`, `Autocapitalize`, `Spellcheck` (`*bool`), `Autocorrect`, `Autofocus`, `List`, `Accept`, `Multiple`, `Capture`, `Size`, `Dirname`, `Form`, `Role`, `TabIndex`, `AriaLabel`, `AriaLabelledby`, `AriaDescribedby`, `AriaInvalid`, `AriaRequired`, `Attrs` (`map[string]string`) | Native `<input>`. `Attrs` accepts validated `data-*`, `aria-*`, `hx-*`. |
| `textarea` | `ID`, `Name`, `Value`, `Placeholder`, `Class`, `Rows`/`Cols` (`int`), `MinLength`/`MaxLength` (`int`), `Required`, `Disabled`, `Readonly`, `Autofocus`, `Autocomplete`, `Autocapitalize`, `Autocorrect`, `Spellcheck` (`*bool`), `InputMode`, `EnterKeyHint`, `Dirname`, `Wrap`, `Form`, `Role`, `TabIndex`, `AriaLabel`, `AriaLabelledby`, `AriaDescribedby`, `AriaInvalid`, `AriaRequired`, `AriaErrormessage`, `Attrs` | Native `<textarea>`. |
| `select` | `ID`, `Name`, `Value`, `Placeholder`, `Options` (`[]ui.Option` or maps with `Value`, `Label`, `Selected`, `Disabled`), `Class`, `Required`, `Disabled`, `Multiple`, `Size`, `Form`, `Role`, `TabIndex`, `AriaLabel`, `AriaLabelledby`, `AriaDescribedby`, `Attrs` | Native `<select>`. `Placeholder` adds an empty-value `<option>`. Multiple selection uses each option's `Selected`. |
| `radio-group` | `ID`, `Name`, `Value`, `Class`, `Variant` (`"segmented"` \| `"card"`), `Options` (`Value`, `Label`, `Description`, `Body` (`template.HTML`), `Class`, `Disabled`), `AriaLabel`, `Required`, `Disabled`, `Attrs` | Renders `<div role="group">` with `<label><input type="radio">...</label>` items sharing `Name`. |
| `checkbox` | `ID`, `Name`, `Value`, `Class`, `Checked`, `Indeterminate`, `Required`, `Disabled`, `Readonly`, `Form`, `AriaLabel`, `AriaLabelledby`, `AriaDescribedby`, `AriaInvalid`, `Attrs` | Renders a styled `<span>` wrapping `<input type="checkbox">`. `Readonly` keeps focusability & form submission (`ui-component-assets` guards activation). |
| `switch` | `ID`, `Name`, `Value`, `Size` (`"default"` \| `"sm"`), `Checked`, `Required`, `Disabled`, `Readonly`, `Autofocus`, `Form`, `AriaLabel`, `AriaLabelledby`, `AriaDescribedby`, `Attrs` | Renders `<input type="checkbox" switch role="switch">`. |
| `slider` | `ID`, `Name`, `Value` (`*int`), `Min` (`*int`, default `0`), `Max` (`*int`, default `100`), `Step` (`string`, e.g. `"5"` or `"any"`), `Disabled`, `Required`, `Form`, `List`, `AriaLabel`, `AriaLabelledby`, `AriaDescribedby`, `AriaValuetext`, `Attrs` | **Must pass `*int`** for `Value`, `Min`, `Max` in Go. |
| `progress` | `ID`, `Class`, `Max` (default `100`), `Value` (`*int`), `AriaLabel`, `Hidden` (`bool`), `Attrs` | **Must pass `*int`** for `Value`; `nil` renders indeterminate `<progress>`. |
| `field-label` | `Label`, `For`, `Class`, `Required` (`bool`) | Renders `<label for="...">` when `For` is set, else `<span data-slot="field-label">`, with `Required` / `Optional` suffix. |
| `field-description` | `ID`, `Class`, `Text`, `Body` (`template.HTML`), `Attrs` | Helper `<p>` referenced by `AriaDescribedby`. |
| `field` | `ID`, `Class`, `For`, `Label`, `Required`, `HideOptional`, `HideBadge`, `Description`, `Error`, `Body` / `Content`, `Attrs` | Field wrapper grouping `field-label`, control slot, `field-description`, and `role="alert"` error. |
| `datalist` | `ID`, `Options` (`[]string`, `[]ui.Option`, or `[]{Value, Label}`) | Native `<datalist>` paired with `input` `List`. |

### Example: Form Controls

```gotemplate
{{template "field-label" (dict "Label" "Email" "Required" true)}}
{{template "field-description" (dict "ID" "email-help" "Text" "We will never share your email.")}}
{{template "input" (dict "ID" "email" "Name" "email" "Type" "email" "Required" true "AriaDescribedby" "email-help")}}

{{template "select" (dict
  "ID" "role" "Name" "role" "Placeholder" "Choose a role" "Value" "editor"
  "Options" (list (dict "Value" "admin" "Label" "Admin") (dict "Value" "editor" "Label" "Editor")))}}
```

---

## 2. Buttons, Badges, Typography & Chrome (`shadcn-*.html`, `ui.html`)

| Template | Key Props & Types | Behavior & Notes |
| --- | --- | --- |
| `button` | `Label`, `Body` (`template.HTML`), `Href`, `Target`, `Rel`, `Variant` (`default`/`primary`, `destructive`/`danger`, `outline`, `secondary`/`subtle`, `ghost`, `link`), `Size` (`default`, `xs`, `sm`, `lg`, `icon`, `icon-xs`, `icon-sm`, `icon-lg`), `Type` (`button`\|`submit`\|`reset`), `Class`, `ID`, `Name`, `Value`, `Form`, `FormAction`, `FormEnctype`, `FormMethod`, `FormNoValidate`, `FormTarget`, `PopoverTarget`, `PopoverTargetAction`, `Disabled`, `AriaDisabled`, `Pressed` (`*bool`), `PressedMixed` (`bool`), `AriaExpanded` (`*bool`), `AriaHaspopup`, `AriaControls`, `AriaLabel`, `AriaLabelledby`, `AriaDescribedby`, `Role`, `TabIndex`, `Attrs` | With `Href`, renders `<a ...>`; when `Disabled` or `AriaDisabled` is true, `href` is omitted (`AriaDisabled` stays focusable with `tabindex="0"`). |
| `badge` | `Text`, `Body` (`template.HTML`), `Variant` (`default`\|`secondary`\|`destructive`\|`outline`\|`ghost`\|`link`\|`success`\|`warning`\|`info`), `Tag` (`span`\|`a`\|`div`\|`button`), `Href`, `Type` (`button`\|`submit`\|`reset` when `Tag: "button"`), `Class`, `ID`, `AriaLabel`, `AriaLabelledby`, `Attrs` | Pill status/label badge. |
| `separator` | `Orientation` (`horizontal`\|`vertical`), `Decorative` (`*bool`, default `true`), `ID` | Non-decorative horizontal renders `<hr>`. |
| `kbd` | `Text`, `ID`, `AriaLabel`, `Title`, `Attrs` | Single keycap `<kbd>`. |
| `kbd-group` | `Keys` (`[]string`), `Separator` (default `"+"`), `Body` (`template.HTML`), `ID`, `AriaLabel`, `Attrs` | Renders joined keycaps (`Ctrl + K`). |
| `theme-toggle` | Translation props (`ThemeToggleLabel` / `Labels` / `I18n`) | Renders `<button data-theme-toggle>` wired to `/assets/theme.js`. |
| `font-preloads` | — | Preloads `geist`, `pretendard`, `geist-mono` woff2 fonts. |

---

## 3. Composite Controls (`ely-controls.html`)

> **Important:** Every composite control requires a unique `ID`. `Attrs` apply to the root wrapper; submitted form controls use `Name`.

| Template | Key Props & Types | Behavior & Notes |
| --- | --- | --- |
| `clearable-input` | `ID`, `Name`, `Label`, `Value`, `Placeholder`, `Disabled`, `Readonly`, `Attrs`, plus `input` props | Input with clear `×` button (`data-ui-action="clear"`). |
| `password-input` | `ID`, `Name`, `Label`, `Value`, `Placeholder`, `Disabled`, `Attrs`, plus `input` props | Password input with show/hide toggle (`aria-pressed`). |
| `pin-input` | `ID`, `Name`, `Label`, `Value`, `Items` (`[]any`, length = slot count), `Required`, `Disabled`, `Attrs` | Renders numeric `one-time-code` slots and hidden `Name` field. |
| `tag-input` | `ID`, `Name`, `Label`, `Value` (comma-delimited), `Placeholder`, `Required`, `Disabled`, `Attrs` | Adds tags on Enter; submits comma-separated hidden `Name` field. |
| `key-value-input` | `ID`, `Name`, `Label`, `Items` (`[]{Key, Value, Disabled}`), `Placeholder`, `Disabled`, `Attrs` | Dynamic `Name[key]` / `Name[value]` pairs with Add/Remove buttons. |
| `file-dropzone` | `ID`, `Name`, `Label`, `AriaLabel`, `Accept`, `Multiple`, `Required`, `Disabled`, `DropZone` (`bool`), `Hint` (`string`), `Attrs` | Native file input; set `DropZone: true` for drag-and-drop zone + Browse button. |
| `date-picker` | `ID`, `Name`, `Label`, `Value` (`YYYY-MM-DD`), `Min`, `Max`, `Required`, `Disabled`, `Attrs` | Native `<input type="date">`. |
| `color-picker` | `ID`, `Name`, `Label`, `Value` (`#RRGGBB`), `Required`, `Disabled`, `Attrs` | Native `<input type="color">`. |
| `hotkey-input` | `ID`, `Name`, `Label`, `Value`, `Placeholder`, `Glyph` (`bool`), `Required`, `Disabled`, `Attrs` | Records focused key chord; `Glyph: true` shows `⌘` prefix. |
| `signature-pad` | `ID`, `Name`, `Label`, `Value`, `Placeholder`, `Required`, `Disabled`, `Attrs` | Canvas stroke pad with typed `<details>` fallback; submits PNG data URL or text. |
| `combobox` | `ID`, `Name`, `Label`, `Value`, `Placeholder`, `Options` (`Value`, `Label`, `Note`, `Keywords`, `Disabled`), `Free` (`bool`), `Required`, `Disabled`, `Readonly`, `AriaLabel`, `Attrs` | Searchable ARIA combobox with `<noscript>` `<select>` fallback. `Free: true` allows arbitrary text. |
| `multi-select` | `ID`, `Name`, `Label`, `Value`, `Options` (`Value`, `Label`, `Selected`, `Disabled`), `Required`, `Disabled`, `Attrs` | Checkbox group submitting multiple values under `Name`. |
| `selectable-list` | `ID`, `Name`, `Label`, `Value`, `Placeholder`, `Options`, `Size`, `Required`, `Disabled`, `Attrs` | Listbox-style multi-row `<select>` with `Size`. |
| `dialog` | `ID`, `Class`, `Label`, `Title`, `CloseLabel`, `HideClose` (`bool`), `Body` / `Content` (`template.HTML` or text), `Footer` (`template.HTML`), `Attrs` | Native `<dialog closedby="any">` with optional `Title`, `Footer`, and Close button (unless `HideClose`). |
| `tabs` | `ID`, `Class`, `Label`, `Value` (active item `Value`), `Items` (`[]{Label, Value, Href, Class, Attrs, Content, PanelClass, PanelAttrs}`), `Disabled`, `Attrs` | Accessible `tablist` + `tabpanel` switching, or link/HTMX navigation tabs when `Href` is set (`aria-current="page"`). |

---

## 4. Layout & Data Patterns (`ely-patterns.html`)

| Template | Key Props & Types | Behavior & Notes |
| --- | --- | --- |
| `card` | `ID`, `Tag` (`"article"` \| `"a"` \| `"header"` \| `"section"` \| `"div"`), `Href`, `Class`, `Title`, `Description`, `Body` / `Content`, `Attrs` | Card container (defaults to `<a>` when `Href` is set, else `<article>`). |
| `stack` | `Horizontal` (`bool`), `Class`, `Content` | Flex stack (`.ui-stack` / `.ui-stack--row`). |
| `grid` | `Class`, `Content` | Responsive grid (`.ui-grid`). |
| `code-block` | `ID`, `Class`, `Label`, `Content`, `Attrs` | Focusable `<pre><code>` region. |
| `avatar` | `Src`, `Label`, `Text` | Image avatar (`Src`) or initials (`Text`). |
| `alert` | `ID`, `Class`, `Title`, `Content`, `Urgent` (`bool`), `Attrs` | `role="alert"` when `Urgent`, else `role="status"`. |
| `empty-state` | `ID`, `Class`, `Title`, `Description`, `Body` / `Content`, `Attrs` | Empty state container (omits `<p>` when `Description` is empty). |
| `accordion` | `ID`, `Items` (`[]{Label, Content, Open}`) | Native `<details>` accordion stack. |
| `breadcrumb` | `Label`, `Items` (`[]{Label, Href}`) | Items without `Href` get `aria-current="page"`. |
| `timeline` | `ID`, `Class`, `Attrs`, `Items` (`[]{ID, Class, Attrs, Time, Label, Content, Body}`) | Ordered timeline list (pass pre-formatted `Time`; `Body` renders trusted HTML outside `<p>`). |
| `menu` | `ID`, `Label`, `Disabled`, `Items` (`[]{Label, Href, Value, Disabled, Attrs}`) | Popover `role="menu"` with `menuitem` buttons/links. |
| `table` | `ID`, `Class`, `Caption`, `Columns` (`[]{Label}`), `Rows` (`[]{ID, Class, Attrs, Cells, Subrow}`), `EmptyLabel` | Simple accessible HTML table. `Cells` accept `string`, `template.HTML`, or `TableCell` (`Text`, `Body`, `Colspan`, `Class`, `Attrs`); `Subrow` renders a full-width detail row. |
| `data-table` | `ID`, `Label`, `Placeholder`, `Caption`, `Columns` (`[]{Label}`), `Rows` (`[]{Cells, Initials, Trend, Quota}`), `EmptyLabel`, `Empty`, `Compact` (`bool`), `Grouped` (`bool`), `Groups` (`[]{Label, Value, Rows}`), `FilterOptions` (`[]{Value, Label}`) | Interactive client-side filter, column visibility, sort, density, and live summary. `Compact: true` enables toolbar with status filter & export action; `Grouped: true` renders collapsible groups. |
| `chart` | `Label`, `Type` (`"line"` \| `"bar"`), `Points` (`[]{X, Y, Width, Height, Label}`) | Lightweight SVG chart with accessible list. |
| `calendar` | `ID`, `Name`, `Label`, `Value` (`YYYY-MM-DD`), `Min`, `Max`, `Required`, `Disabled` | Interactive month grid + native date input. |
| `app-shell` | `ID`, `MainID`, `Class`, `Header`, `Sidebar`, `Main`, `Inspector`, `Footer` (`template.HTML` or text), `SidebarCollapsed` (`bool`), `InspectorCollapsed` (`bool`), `StickyPanes` (`bool`), `SidebarLabel`, `InspectorLabel`, `Attrs` | Full-viewport composable CSS Grid shell (`data-sidebar-collapsed` / `data-inspector-collapsed` remove collapsed tracks so `main` stays `minmax(0, 1fr)`; `StickyPanes` keeps desktop header/sidebar/inspector sticky). On `<= 68rem`, panes become fixed overlay drawers. Toggle with `data-ely-shell-toggle="sidebar\|inspector"`. |
| `app-toolbar` | `ID`, `Class`, `Leading`, `Center`, `Trailing`, `Content` (`template.HTML` or text), `Attrs` | Flex-wrapping toolbar (`min-height: 3.5rem`) safe at intermediate widths (`721px–1280px`). |
| `app-sidebar` | `ID`, `Class`, `Label`, `Header`, `Content`, `Footer` (`template.HTML` or text), `Attrs` | Scrollable sidebar column with sticky/fixed header and footer slots. |
| `app-inspector` | `ID`, `Class`, `Label`, `Title`, `Header`, `Content` (`template.HTML` or text), `Attrs` | Right inspector rail with header and built-in `data-ely-shell-toggle="inspector"` close button. |
| `drawer` | `ID`, `Class`, `Label`, `Title`, `Side` (`"right"` default \| `"left"`), `Mode` (`"overlay"` default \| `"inline"`), `Open` (`bool`), `CloseLabel`, `Header`, `Body` / `Content` (`template.HTML` or text), `Footer`, `Attrs` | Non-modal slide-over (`overlay`) or docked split-pane (`inline`) drawer (`data-ui-drawer-open`/`toggle`/`close`). |
| `toast-stack` | `ID`, `Class`, `Position` (`"bottom-right"` \| `"top-right"` \| `"bottom-left"` \| `"top-left"`), `AriaLabel`, `Items`, `Body` / `Content`, `Attrs` | Fixed live-region container rendering `toast` items (`Title`, `Body`/`Content`, `Variant`/`Tone`, `Urgent`, `Duration`, `Dismissible`, `CloseLabel`). |
| `pagination` / `pager` | `ID`, `Class`, `Label`, `AriaLabel`, `Summary`, `PrevHref`, `PrevLabel`, `PrevDisabled`, `NextHref`, `NextLabel`, `NextDisabled`, `Items` (`[]{Label, Href, Current, Disabled, Attrs}`), `Body`, `Attrs` | Server-rendered cursor/page pagination `<nav>` with `aria-current="page"`. |
| `stepper` | `ID`, `Class`, `Orientation` (`"horizontal"` \| `"vertical"`), `AriaLabel`, `Steps` / `Items` (`[]{ID, Class, Label, Description, Status, Href, Body, Attrs}`), `Attrs` | Workflow step list with `completed`/`current`/`pending` states and `aria-current="step"`. |
| `popover` | `ID`, `Class`, `TriggerLabel`, `TriggerBody`, `TriggerVariant`, `TriggerSize`, `TriggerClass`, `PopoverMode` (`"auto"` \| `"manual"`), `Label`, `Body` / `Content`, `Attrs` | Generic non-menu native `[popover]` trigger + panel pair. |
| `chip` | `ID`, `Class`, `Label`, `Body`, `Name`, `Value`, `Pressed` (`bool`), `Disabled`, `Href`, `Dismissible` (`bool`), `RemoveAriaLabel`, `RemoveAttrs`, `Attrs` | Toggle filter chip (`aria-pressed`) or dismissible link/tag chip (`ui-chip__remove` ≥28px). |
| `chip-group` / `pin-bar` | `ID`, `Class`, `Label`, `AriaLabel`, `EmptyText`, `Items` (`[]ChipArgs`), `Body`, `Attrs` | Group of filter or dismissible chips with `EmptyText` fallback. |
| `diff` / `diff-row` | `ID`, `Class`, `Title`, `Status`, `Actor`, `Reason`, `Summary`, `Rows` (`[]{Label, Status, Before, After, BeforeBody, AfterBody, ExcludeName, ...}`), `Body`, `Footer`, `Attrs` | Before/after field diff preview with optional inline edit/exclude slots. |
| `stat-card` / `kpi-card` | `ID`, `Class`, `Href`, `Tone`, `Urgent` (`bool`), `Label`, `Value`, `Delta`, `Description`, `Body`, `Attrs` | Compact KPI card with `tabular-nums` value and optional link wrapper. |
| `description-list` / `dl` | `ID`, `Class`, `Columns`, `Items` (`[]{Label, Term, Value, Detail, Code, Numeric, Body, Attrs}`), `Attrs` | Responsive `<dl>` key-value metadata grid. |
| `action-bar` / `sticky-footer` | `ID`, `Class`, `Summary`, `Note`, `Leading`, `Trailing`, `Actions`, `Body` / `Content`, `Attrs` | Sticky translucent bottom bar for workspace forms and review flows. |
| `nav-tree` / `sidebar-tree` | `ID`, `Class`, `Label`, `AriaLabel`, `Groups` (`[]{Label, Count, Open, Items}`), `Items` (`[]{Label, Href, Current, Count, Trailing, Body, Attrs}`), `Attrs` | Collapsible sidebar tree with truncated links and trailing item actions. |

---

## 5. Maps (`ely-map.html`, requires `ui-map-assets`)

| Template | Key Props & Types | Behavior & Notes |
| --- | --- | --- |
| `map-view` | `ID`, `Label`, `Name`, `Value`, `TileProvider`, `Width`, `Height`, `Center` (`{Latitude, Longitude}`), `Zoom`, `Format`, `Hue`, `Mode` (`"markers"` default \| `"location"`), `Interactive` (`*bool`/`bool`, set `false` to disable pan/zoom), `Overlay` (`template.HTML` or text), `Points` (`[]{Latitude, Longitude, Label, Value, Key, Hue}`), `Routes` (`[]{Points}`), `GeoJSON` (`string`), `Attribution`, `Caption`, `ShowReset` (`bool`), `ShowLocate` (`bool`), `HideCoordinates` (`bool`), `PickAction`, `MarkerAction`, `ViewportAction`, `Disabled`, plus i18n label props | Interactive map with pan/zoom, markers, optional GeoJSON, overlay slot, geolocation (`ShowLocate`), and hidden `Name` coordinate field. |
| `coordinate-display` | `ID`, `Value`, `Label`, `Disabled`, plus i18n copy labels | Copyable coordinate output with live clipboard status. |
