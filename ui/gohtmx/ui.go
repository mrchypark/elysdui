// Package ui provides shared Go templates, theme styles, and browser assets.
package ui

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"html/template"
	"io/fs"
	"mime"
	"net/http"
	"net/url"
	"path"
	"reflect"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"time"
	"unicode"

	"github.com/mrchypark/elysdui/internal/httpencoding"
)

// Option supplies a submitted value, a label, and optional choice icons.
type Option struct {
	Value       string
	Label       string
	Description string
	Body        template.HTML
	Class    string
	Selected bool
	Disabled bool
	Icon     string
	Glyph    string
	Note     string
	Keywords string
	Group    string
}

// TableColumn configures a table header cell.
type TableColumn struct {
	Label string
	Body  template.HTML
	Class string
	Attrs map[string]string
}

func tableColumnInfo(v any) TableColumn {
	switch col := v.(type) {
	case TableColumn:
		return col
	case *TableColumn:
		if col != nil {
			return *col
		}
		return TableColumn{}
	case string:
		return TableColumn{Label: col}
	case map[string]any:
		out := TableColumn{}
		if s, ok := col["Label"].(string); ok {
			out.Label = s
		}
		if b, ok := col["Body"].(template.HTML); ok {
			out.Body = b
		} else if s, ok := col["Body"].(string); ok && out.Label == "" {
			out.Label = s
		}
		if s, ok := col["Class"].(string); ok {
			out.Class = s
		}
		if a := mapStringAttrs(col["Attrs"]); len(a) > 0 {
			out.Attrs = a
		}
		return out
	case nil:
		return TableColumn{}
	default:
		return TableColumn{Label: fmt.Sprint(v)}
	}
}

// TableCell configures a table cell with either plain escaped Text or trusted Body HTML.
type TableCell struct {
	Text       string
	Body       template.HTML
	Colspan    int
	Class      string
	GhostState string
	Attrs      map[string]string
}

// TableSubrow configures an optional full-width detail row beneath a table row.
type TableSubrow struct {
	ID      string
	Class   string
	Hidden  bool
	Attrs   map[string]string
	Content string
	Body    template.HTML
}

// TableRow configures a table body row.
type TableRow struct {
	ID       string
	Class    string
	GhostRow string
	Attrs    map[string]string
	Cells    []any
	Subrow   *TableSubrow
}

func positiveInt(v any) int {
	switch n := v.(type) {
	case int:
		if n > 0 {
			return n
		}
	case int64:
		if n > 0 {
			return int(n)
		}
	case float64:
		if n > 0 {
			return int(n)
		}
	case string:
		if parsed, err := strconv.Atoi(strings.TrimSpace(n)); err == nil && parsed > 0 {
			return parsed
		}
	}
	return 0
}

type avatarGroupData struct {
	Items    []any
	Overflow int
}

func avatarGroupView(v any) avatarGroupData {
	var rawItems []any
	var maxItems, overflow int
	switch g := v.(type) {
	case AvatarGroupArgs:
		rawItems = make([]any, len(g.Items))
		for i := range g.Items {
			rawItems[i] = g.Items[i]
		}
		maxItems = positiveInt(g.Max)
		overflow = positiveInt(g.Overflow)
	case *AvatarGroupArgs:
		if g != nil {
			return avatarGroupView(*g)
		}
	case map[string]any:
		maxItems = positiveInt(g["Max"])
		overflow = positiveInt(g["Overflow"])
		switch items := g["Items"].(type) {
		case []AvatarArgs:
			rawItems = make([]any, len(items))
			for i := range items {
				rawItems[i] = items[i]
			}
		case []any:
			rawItems = items
		case []map[string]any:
			rawItems = make([]any, len(items))
			for i := range items {
				rawItems[i] = items[i]
			}
		}
	}
	if maxItems > 0 && len(rawItems) > maxItems {
		overflow += len(rawItems) - maxItems
		rawItems = rawItems[:maxItems]
	}
	return avatarGroupData{Items: rawItems, Overflow: overflow}
}

func optBadge(v any) string {
	switch opt := v.(type) {
	case Option:
		return opt.Note
	case *Option:
		if opt != nil {
			return opt.Note
		}
	case map[string]any:
		if s, ok := opt["Badge"].(string); ok && s != "" {
			return s
		}
		if s, ok := opt["Note"].(string); ok {
			return s
		}
	}
	return ""
}

func tableRowGhost(v any) string {
	switch row := v.(type) {
	case TableRow:
		return row.GhostRow
	case *TableRow:
		if row != nil {
			return row.GhostRow
		}
	case map[string]any:
		if s, ok := row["GhostRow"].(string); ok {
			return s
		}
	}
	return ""
}

func tableCellInfo(v any) TableCell {
	switch cell := v.(type) {
	case TableCell:
		return cell
	case *TableCell:
		if cell != nil {
			return *cell
		}
		return TableCell{}
	case template.HTML:
		return TableCell{Body: cell}
	case string:
		return TableCell{Text: cell}
	case map[string]any:
		out := TableCell{}
		if s, ok := cell["Text"].(string); ok {
			out.Text = s
		}
		if b, ok := cell["Body"].(template.HTML); ok {
			out.Body = b
		} else if s, ok := cell["Body"].(string); ok && out.Text == "" {
			out.Text = s
		}
		if b, ok := cell["HTML"].(template.HTML); ok && out.Body == "" {
			out.Body = b
		}
		switch n := cell["Colspan"].(type) {
		case int:
			out.Colspan = n
		case int64:
			out.Colspan = int(n)
		}
		if s, ok := cell["Class"].(string); ok {
			out.Class = s
		}
		if s, ok := cell["GhostState"].(string); ok {
			out.GhostState = s
		}
		if a := mapStringAttrs(cell["Attrs"]); len(a) > 0 {
			out.Attrs = a
		}
		return out
	case nil:
		return TableCell{}
	default:
		return TableCell{Text: fmt.Sprint(v)}
	}
}

func mapStringAttrs(v any) map[string]string {
	switch m := v.(type) {
	case map[string]string:
		return m
	case map[string]any:
		out := make(map[string]string, len(m))
		for k, val := range m {
			if val == nil {
				continue
			}
			out[k] = fmt.Sprint(val)
		}
		return out
	default:
		return nil
	}
}

func datalistOptionInfo(v any) Option {
	switch opt := v.(type) {
	case Option:
		return opt
	case *Option:
		if opt != nil {
			return *opt
		}
		return Option{}
	case string:
		return Option{Value: opt}
	case map[string]any:
		out := Option{}
		if s, ok := opt["Value"].(string); ok {
			out.Value = s
		}
		if s, ok := opt["Label"].(string); ok {
			out.Label = s
		}
		return out
	case nil:
		return Option{}
	default:
		return Option{Value: fmt.Sprint(v)}
	}
}

var extraAttributeName = regexp.MustCompile(`^(?:role|draggable|lang|(data|aria|hx)-[a-z0-9]+(-[a-z0-9]+)*)$`)

// htmxEventAttributeName matches the htmx event handler family. htmx runs the
// attribute value as JavaScript, so these names are never allowed.
var htmxEventAttributeName = regexp.MustCompile(`^hx-on(?::|-|$)`)

// htmxScriptValueAttributes are the htmx attributes whose value htmx evaluates
// as JavaScript source when it starts with "js:" or "javascript:".
var htmxScriptValueAttributes = map[string]bool{
	"hx-get":     true,
	"hx-post":    true,
	"hx-put":     true,
	"hx-patch":   true,
	"hx-delete":  true,
	"hx-query":   true,
	"hx-action":  true,
	"hx-confirm": true,
	"hx-vals":    true,
	"hx-headers": true,
}

func attrName(name string) (template.HTMLAttr, error) {
	if !extraAttributeName.MatchString(name) {
		return "", fmt.Errorf("unsupported component attribute %q", name)
	}
	// hx-config can override request.action with executable JavaScript after
	// the individual request attributes have been validated. hx-vars evaluates
	// its value as JavaScript expressions without a js: prefix.
	if htmx := htmxAttributeName(name); htmxEventAttributeName.MatchString(htmx) || htmx == "hx-config" || htmx == "hx-vars" {
		return "", fmt.Errorf("unsupported component attribute %q", name)
	}
	// Only the validated name bypasses escaping. Attribute values remain escaped.
	return template.HTMLAttr(name), nil
}

// htmxAttributeName strips the optional "data-" prefix so the htmx prefixed
// and unprefixed spellings share one rule.
func htmxAttributeName(name string) string {
	return strings.TrimPrefix(name, "data-")
}

// attrValue rejects values htmx would execute and returns the value as plain
// text so html/template keeps escaping it.
func attrValue(name string, value any) (string, error) {
	text := attrValueText(value)
	htmx := htmxAttributeName(name)
	if htmxScriptValueAttributes[htmx] && isScriptPrefix(scriptValue(text)) {
		return "", fmt.Errorf("unsupported component attribute value for %q", name)
	}
	if htmx == "hx-trigger" && strings.Contains(text, "[") {
		return "", fmt.Errorf("unsupported component attribute value for %q", name)
	}
	return text, nil
}

// attrValueText renders a caller supplied attribute value as plain text.
// Trusted markup types are flattened to text so they stay escaped in the
// output instead of bypassing it.
func attrValueText(value any) string {
	switch v := value.(type) {
	case nil:
		return ""
	case string:
		return v
	case fmt.Stringer:
		return v.String()
	default:
		return fmt.Sprint(value)
	}
}

// scriptValue drops whitespace and control characters and lowercases the value
// so "JS:", " js:" and "java\tscript:" cannot hide a script prefix.
func scriptValue(value string) string {
	var b strings.Builder
	for _, r := range value {
		if unicode.IsSpace(r) || unicode.IsControl(r) {
			continue
		}
		b.WriteRune(unicode.ToLower(r))
	}
	return b.String()
}

func isScriptPrefix(value string) bool {
	return strings.HasPrefix(value, "js:") || strings.HasPrefix(value, "javascript:")
}

func NewTemplates() (*template.Template, error) {
	tpl := template.New("").Funcs(Funcs())
	tpl.Funcs(template.FuncMap{"component": func(value any) (template.HTML, error) {
		c, err := componentFrom(value)
		if err != nil {
			return "", err
		}
		var output bytes.Buffer
		if err := RenderComponent(tpl, &output, c); err != nil {
			return "", err
		}
		return template.HTML(output.String()), nil
	}})
	return tpl.ParseFS(Files, "templates/*.html")
}

// CompressionOptions configures encoding of explicitly public assets.
type CompressionOptions = httpencoding.Options

// DefaultCompressionOptions returns a fresh copy of the static asset defaults.
func DefaultCompressionOptions() CompressionOptions {
	options, _ := httpencoding.Normalize(nil, "static")
	return options
}

// DefaultDynamicCompressionOptions returns fast settings for explicitly public
// dynamic data. Applications must separately opt in to compressing that data.
func DefaultDynamicCompressionOptions() CompressionOptions {
	return httpencoding.DefaultDynamicCompressionOptions()
}

// Assets returns the embedded static assets filesystem rooted at "assets".
func Assets() (fs.FS, error) {
	return fs.Sub(Files, "assets")
}

// Shared immutable assets are prepared once, even when several muxes bind them.
var preparedAssets = sync.OnceValues(prepareAssets)
var preparedAssetHashes = sync.OnceValues(computeAssetHashes)

func computeAssetHashes() (map[string]string, error) {
	assets, err := fs.Sub(Files, "assets")
	if err != nil {
		return nil, err
	}
	hashes := make(map[string]string)
	err = fs.WalkDir(assets, ".", func(name string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		data, err := fs.ReadFile(assets, name)
		if err != nil {
			return err
		}
		hashes[name] = fmt.Sprintf("%x", sha256.Sum256(data))[:12]
		return nil
	})
	return hashes, err
}

// AssetURL returns the /assets/ URL for an embedded UI asset, appending a
// content hash query parameter (?v=...) when available for cache busting.
func AssetURL(name string) string {
	clean := strings.TrimPrefix(strings.TrimPrefix(name, "/"), "assets/")
	if hashes, err := preparedAssetHashes(); err == nil {
		if hash, ok := hashes[clean]; ok && hash != "" {
			return "/assets/" + clean + "?v=" + hash
		}
	}
	return "/assets/" + clean
}

// BindAssets registers shared asset paths without taking over application assets.
// Public text assets negotiate zstd, Brotli or gzip; dynamic pages are untouched.
func BindAssets(mux *http.ServeMux) error {
	return BindAssetsWithOptions(mux, nil)
}

// BindAssetsWithOptions registers assets using a private immutable encoding cache.
// A nil options pointer uses the shared default cache.
func BindAssetsWithOptions(mux *http.ServeMux, options *CompressionOptions) error {
	if mux == nil {
		return fmt.Errorf("asset binding requires a mux")
	}
	normalized, err := httpencoding.Normalize(options, "static")
	if err != nil {
		return err
	}
	var handlers map[string]http.Handler
	if options == nil {
		handlers, err = preparedAssets()
	} else {
		handlers, err = prepareAssetsWithOptions(normalized)
	}
	if err != nil {
		return err
	}
	for name, handler := range handlers {
		mux.Handle(assetRoutePattern(name), handler)
	}
	return nil
}

func prepareAssets() (map[string]http.Handler, error) {
	return prepareAssetsWithOptions(DefaultCompressionOptions())
}

func prepareAssetsWithOptions(options CompressionOptions) (map[string]http.Handler, error) {
	assets, err := fs.Sub(Files, "assets")
	if err != nil {
		return nil, err
	}
	return prepareAssetFS(assets, options)
}

// BindAssetFS registers caller-owned public assets under /assets/ using the same
// content negotiation and conditional response behavior as the UI assets.
// The filesystem must be rooted at its asset directory; paths must not overlap
// routes already registered on mux. It does not register the UI assets itself.
func BindAssetFS(mux *http.ServeMux, assets fs.FS, options *CompressionOptions) error {
	if mux == nil {
		return fmt.Errorf("asset binding requires a mux")
	}
	if assets == nil {
		return fmt.Errorf("asset binding requires a filesystem")
	}
	normalized, err := httpencoding.Normalize(options, "static")
	if err != nil {
		return err
	}
	handlers, err := prepareAssetFS(assets, normalized)
	if err != nil {
		return err
	}
	for name, handler := range handlers {
		mux.Handle(assetRoutePattern(name), handler)
	}
	return nil
}

func assetRoutePattern(name string) string {
	// Escape filesystem names before ServeMux interprets wildcard syntax and
	// percent-encoded path segments. Directory separators remain separators.
	segments := strings.Split(name, "/")
	for i, segment := range segments {
		segments[i] = url.PathEscape(segment)
	}
	return "GET /assets/" + strings.Join(segments, "/")
}

func prepareAssetFS(assets fs.FS, options CompressionOptions) (map[string]http.Handler, error) {
	encoders := httpencoding.NewEncoderSet(options)
	defer encoders.Close()
	handlers := make(map[string]http.Handler)
	err := fs.WalkDir(assets, ".", func(name string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			return nil
		}
		data, err := fs.ReadFile(assets, name)
		if err != nil {
			return err
		}
		rawHash := fmt.Sprintf("%x", sha256.Sum256(data))[:12]
		contentType := mime.TypeByExtension(path.Ext(name))
		if contentType == "" {
			contentType = http.DetectContentType(data)
		}
		codings := []string{"identity"}
		if !options.Disabled && (strings.HasPrefix(contentType, "text/") || strings.Contains(contentType, "javascript") || strings.Contains(contentType, "json") || strings.Contains(contentType, "svg")) {
			codings = append(append([]string{}, options.Codecs...), "identity")
		}
		type representation struct {
			body []byte
			etag string
		}
		variants := make(map[string]representation)
		bodies := make(map[string][]byte)
		for _, coding := range codings {
			body, err := encoders.Encode(data, coding)
			if err != nil {
				return fmt.Errorf("encode asset %s: %w", name, err)
			}
			variants[coding] = representation{body, fmt.Sprintf(`"%x"`, sha256.Sum256(body))}
			bodies[coding] = body
		}

		handlers[name] = http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			httpencoding.AddVary(w.Header(), "Accept-Encoding")
			coding, ok := httpencoding.Select(strings.Join(r.Header.Values("Accept-Encoding"), ","), bodies, options)
			if !ok {
				http.Error(w, "no acceptable content coding", http.StatusNotAcceptable)
				return
			}
			variant := variants[coding]
			if v := r.URL.Query().Get("v"); v != "" && v == rawHash {
				w.Header().Set("Cache-Control", "public, max-age=31536000, immutable")
			} else {
				w.Header().Set("Cache-Control", "public, no-cache")
			}
			w.Header().Set("ETag", variant.etag)
			w.Header().Set("Content-Type", contentType)
			w.Header().Del("Content-Encoding")
			if coding != "identity" {
				w.Header().Set("Content-Encoding", coding)
			}
			// Ranges are optional. Ignore them for encoded representations rather than
			// producing multipart framing that is not itself content-encoded. Identity
			// retains ServeContent's full range and If-Range handling.
			if coding != "identity" || r.Method == http.MethodHead {
				r = r.Clone(r.Context())
				r.Header.Del("Range")
				r.Header.Del("If-Range")
			}
			http.ServeContent(assetResponseWriter{w, len(variant.body)}, r, name, time.Time{}, bytes.NewReader(variant.body))
		})
		return nil
	})
	return handlers, err
}

// ServeContent cannot infer encoded length and intentionally leaves it unset.
// Add it only for successful full responses, never a 304 or failed precondition.
type assetResponseWriter struct {
	http.ResponseWriter
	length int
}

func (w assetResponseWriter) WriteHeader(status int) {
	if status == http.StatusOK {
		w.Header().Set("Content-Length", strconv.Itoa(w.length))
	}
	if status == http.StatusPreconditionFailed {
		w.Header().Del("Content-Encoding")
		w.Header().Del("Content-Length")
	}
	w.ResponseWriter.WriteHeader(status)
}

func (w assetResponseWriter) Unwrap() http.ResponseWriter { return w.ResponseWriter }

func lookupTranslatedKey(data any, key string) string {
	for _, bag := range []string{"Labels", "I18n"} {
		v, ok := lookupField(data, bag)
		if !ok || v == nil {
			continue
		}
		switch lm := v.(type) {
		case map[string]string:
			if s := lm[key]; s != "" {
				return s
			}
		case map[string]any:
			if s, ok := lm[key].(string); ok && s != "" {
				return s
			}
		}
	}
	if locale := lookupString(data, "Locale"); locale != "" {
		if bundle := localeLabelsRef(locale); bundle != nil {
			if s := bundle[key]; s != "" {
				return s
			}
		}
	}
	return ""
}

func translateLabel(data any, prop, key, fallback string) string {
	if prop != "" {
		if v := lookupString(data, prop); v != "" {
			return v
		}
	}
	if key != "" {
		if v := lookupTranslatedKey(data, key); v != "" {
			return v
		}
	}
	if m, ok := data.(map[string]string); ok && key != "" && m[key] != "" {
		return m[key]
	}
	return fallback
}

func Funcs() template.FuncMap {
	return template.FuncMap{
		"qrSVG": qrSVG, "barcodeSVG": barcodeSVG, "markdownHTML": markdownHTML, "tableCell": tableCellInfo, "tableColumn": tableColumnInfo, "tableRowGhost": tableRowGhost, "datalistOption": datalistOptionInfo, "avatarGroup": avatarGroupView, "optBadge": optBadge, "posInt": positiveInt,
		"attrs": buildAttrs, "slot": renderSlot, "openTag": openContainerTag, "closeTag": closeContainerTag, "openHeading": openHeadingTag, "closeHeading": closeHeadingTag,
		"brandThemeStyle": BrandThemeStyle, "brandThemeCSS": BrandThemeCSS,
		"tabLabel": func(label, badge any) template.HTML {
			l := ""
			if label != nil {
				if s := fmt.Sprint(label); s != "<nil>" {
					l = s
				}
			}
			escLabel := template.HTMLEscapeString(l)
			if badge == nil {
				return template.HTML(escLabel)
			}
			b := strings.TrimSpace(fmt.Sprint(badge))
			if b == "" || b == "<nil>" {
				return template.HTML(escLabel)
			}
			return template.HTML(escLabel + ` <span class="ui-tab__badge">` + template.HTMLEscapeString(b) + `</span>`)
		},
		"withProps": func(source any, values ...any) (map[string]any, error) {
			if len(values)%2 != 0 {
				return nil, fmt.Errorf("withProps requires key/value pairs")
			}
			out := map[string]any{}
			switch src := source.(type) {
			case map[string]any:
				for key, value := range src {
					out[key] = value
				}
			case map[string]string:
				for key, value := range src {
					out[key] = value
				}
			default:
				rv := reflect.ValueOf(source)
				if rv.Kind() == reflect.Pointer && !rv.IsNil() {
					rv = rv.Elem()
				}
				if rv.IsValid() && rv.Kind() == reflect.Struct {
					rt := rv.Type()
					for i := 0; i < rt.NumField(); i++ {
						f := rt.Field(i)
						if f.IsExported() {
							out[f.Name] = rv.Field(i).Interface()
						}
					}
				}
			}
			for i := 0; i < len(values); i += 2 {
				key, ok := values[i].(string)
				if !ok {
					return nil, fmt.Errorf("withProps key must be string")
				}
				out[key] = values[i+1]
			}
			return out, nil
		},
		"seq": func(count int) ([]int, error) {
			if count < 0 || count > 1000 {
				return nil, fmt.Errorf("sequence length must be between 0 and 1000")
			}
			items := make([]int, count)
			for i := range items {
				items[i] = i + 1
			}
			return items, nil
		},
		"dict": func(values ...any) (map[string]any, error) {
			if len(values)%2 != 0 {
				return nil, fmt.Errorf("dict requires key/value pairs")
			}
			result := map[string]any{}
			for i := 0; i < len(values); i += 2 {
				key, ok := values[i].(string)
				if !ok {
					return nil, fmt.Errorf("dict key must be string")
				}
				result[key] = values[i+1]
			}
			return result, nil
		},
		"list":              func(v ...any) []any { return v },
		"add":               func(a, b int) int { return a + b },
		"sub":               func(a, b int) int { return a - b },
		"tr":                translateLabel,
		"join":              joinStrings,
		"menuHasItems":      menuHasItems,
		"menuContextConfig": menuContextConfig,
		"attrName":          attrName,
		"attrValue":         attrValue,
		"assetURL":          AssetURL,
		"safeMarkHTML":      safeMarkHTML,
		"safeCSSLength":     safeCSSLength,
		"contains":          strings.Contains,
		"hasPrefix":         strings.HasPrefix,
		"deref": func(v any) any {
			r := reflect.ValueOf(v)
			if r.IsValid() && r.Kind() == reflect.Pointer {
				if r.IsNil() {
					return nil
				}
				return r.Elem().Interface()
			}
			return v
		},
	}
}

// safeMarkHTML escapes all HTML in value and restores only balanced
// <mark>...</mark> tags for server-side search highlighting.
func safeMarkHTML(value any) template.HTML {
	escaped := template.HTMLEscapeString(attrValueText(value))
	const openEsc = "&lt;mark&gt;"
	const closeEsc = "&lt;/mark&gt;"
	var out strings.Builder
	out.Grow(len(escaped))
	pos := 0
	for pos < len(escaped) {
		start := strings.Index(escaped[pos:], openEsc)
		if start < 0 {
			out.WriteString(escaped[pos:])
			break
		}
		start += pos
		afterOpen := start + len(openEsc)
		end := strings.Index(escaped[afterOpen:], closeEsc)
		if end < 0 {
			out.WriteString(escaped[pos:])
			break
		}
		end += afterOpen
		// Avoid nesting <mark> inside <mark> if another <mark> appears before </mark>.
		if nested := strings.Index(escaped[afterOpen:end], openEsc); nested >= 0 {
			out.WriteString(escaped[pos : afterOpen+nested])
			pos = afterOpen + nested
			continue
		}
		out.WriteString(escaped[pos:start])
		out.WriteString("<mark>")
		out.WriteString(escaped[afterOpen:end])
		out.WriteString("</mark>")
		pos = end + len(closeEsc)
	}
	return template.HTML(out.String())
}

var (
	cssSimpleLengthRe    = regexp.MustCompile(`^(?:0|\d+(?:\.\d+)?(?:px|rem|em|vw|vh|dvw|dvh|svw|svh|lvw|lvh|ch|ex|cqw|cqh|cqi|cqb|%))$`)
	cssMathFuncRe        = regexp.MustCompile(`^(?:min|max|clamp|calc)\([0-9a-zA-Z.%+\-*/,\s()]+\)$`)
	cssMathIdentRe       = regexp.MustCompile(`[a-zA-Z_][a-zA-Z0-9_-]*`)
	cssMathDigitRe       = regexp.MustCompile(`\d`)
	cssMathAllowedIdents = map[string]bool{
		"min": true, "max": true, "clamp": true, "calc": true,
		"px": true, "rem": true, "em": true, "vw": true, "vh": true,
		"dvw": true, "dvh": true, "svw": true, "svh": true, "lvw": true, "lvh": true,
		"ch": true, "ex": true, "cqw": true, "cqh": true, "cqi": true, "cqb": true,
	}
)

// safeCSSLength validates a positive CSS length or safe math function
// (calc/min/max/clamp) and returns template.CSS so html/template does not
// rewrite valid expressions into ZgotmplZ or emit invalid CSS values.
func safeCSSLength(raw string) template.CSS {
	s := strings.TrimSpace(raw)
	if s == "" || len(s) > 128 {
		return ""
	}
	if cssSimpleLengthRe.MatchString(s) {
		return template.CSS(s)
	}
	if !cssMathFuncRe.MatchString(s) || strings.Contains(s, "/*") || strings.Contains(s, "*/") || !cssMathDigitRe.MatchString(s) {
		return ""
	}
	// Verify balanced parentheses and that the outer function closes only at the end.
	depth := 0
	opened := false
	for i := 0; i < len(s); i++ {
		switch s[i] {
		case '(':
			depth++
			opened = true
		case ')':
			depth--
			if depth < 0 || (depth == 0 && i != len(s)-1) {
				return ""
			}
		}
	}
	if !opened || depth != 0 {
		return ""
	}
	for _, ident := range cssMathIdentRe.FindAllString(s, -1) {
		if !cssMathAllowedIdents[ident] {
			return ""
		}
	}
	return template.CSS(s)
}

// joinStrings accepts native Go string slices and JSON-decoded string arrays.
// It deliberately rejects mixed values instead of formatting them as strings.
func joinStrings(value any, separator string) (string, error) {
	switch items := value.(type) {
	case []string:
		return strings.Join(items, separator), nil
	case []any:
		stringsOnly := make([]string, len(items))
		for i, value := range items {
			text, ok := value.(string)
			if !ok {
				return "", fmt.Errorf("join item %d must be a string", i)
			}
			stringsOnly[i] = text
		}
		return strings.Join(stringsOnly, separator), nil
	default:
		return "", fmt.Errorf("join expects an array of strings")
	}
}
